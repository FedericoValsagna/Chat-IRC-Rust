use crate::channel::{Channel, ChannelMap};
use crate::errors::error_res::{
    ERR_CHANOPRIVSNEEDED, ERR_NEEDMOREPARAMS, ERR_NOSUCHCHANNEL, ERR_NOTONCHANNEL,
};
use crate::errors::{InternalServerError, MessageError};
use crate::logger::Logger;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::utils::constants::RPL_NO_NICK;
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};

/// This struct models a kick operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `channel`: the channel in which the user wants to be removed.  
/// `user`: the user to be removed from the channel.  
/// `params`: the params of the given message  
#[derive(PartialEq, Eq, Debug)]
pub struct KickMessage {
    pub command: Command,
    pub channel: String,
    pub user: String,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for Kick Message.  
impl Message for KickMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &[String],
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() < params_needed
    }
}

impl KickMessage {
    /// This function is in char of processing the Kick Message.
    pub fn handle_kickmsg(
        data: KickMessage,
        logger: &mut Logger,
        nick: &Option<String>,
        channels: ChannelMap,
        stream: &mut TcpStream,
        server: &Arc<Mutex<Server>>,
    ) -> bool {
        let nick = if data.is_broadcast {
            &data.broadcast_sender
        } else {
            nick
        };
        let mut handler_channels = channels.lock().unwrap();
        let mut nickname = RPL_NO_NICK;
        if nick.is_some() {
            nickname = nick.as_ref().unwrap();
        }
        if let Err(error) = Self::handle_params(&data, logger, nickname) {
            stream.write_all(error.to_string().as_bytes()).unwrap();
            return false;
        };
        if let Err(error) = Self::handle_no_such_channel(&data, logger, &handler_channels, nickname)
        {
            stream.write_all(error.to_string().as_bytes()).unwrap();
            return false;
        };
        if let Err(error) =
            Self::handle_oper_priviligies_needed(logger, &mut handler_channels, &data.channel, nick)
        {
            stream.write_all(error.to_string().as_bytes()).unwrap();
            return false;
        };
        if let Err(error) =
            Self::handle_not_on_channel(&data, logger, &mut handler_channels, server, nick)
        {
            stream.write_all(error.to_string().as_bytes()).unwrap();
        } else {
            logger.info_log("KICK", nickname, "KICK_OK");
        }
        true
    }

    fn handle_params(
        data: &KickMessage,
        logger: &mut Logger,
        nick: &str,
    ) -> Result<(), InternalServerError> {
        if KickMessage::validate_params_amount(data.params.to_owned()) {
            logger.error_log("KICK", nick, ERR_NEEDMOREPARAMS);
            return Err(InternalServerError::MessageError(
                MessageError::ErrNeedmoreparams,
            ));
        }
        Ok(())
    }

    fn handle_no_such_channel(
        data: &KickMessage,
        logger: &mut Logger,
        handler_channels: &MutexGuard<HashMap<String, Option<Channel>, RandomState>>,
        nick: &str,
    ) -> Result<(), InternalServerError> {
        if !handler_channels.contains_key(&data.channel) {
            logger.error_log("KICK", nick, ERR_NOSUCHCHANNEL);
            return Err(InternalServerError::MessageError(
                MessageError::ErrNotonchannel,
            ));
        }
        Ok(())
    }

    fn handle_oper_priviligies_needed(
        logger: &mut Logger,
        handler_channels: &mut MutexGuard<HashMap<String, Option<Channel>, RandomState>>,
        channel: &String,
        nick: &Option<String>,
    ) -> Result<(), InternalServerError> {
        if let Some(nick) = nick {
            let chl = handler_channels.get_mut(channel).unwrap();
            if let Some(channel) = chl {
                let oper_users = &channel.operators;
                if !oper_users.contains(nick) {
                    logger.error_log("KICK", nick, ERR_CHANOPRIVSNEEDED);
                    return Err(InternalServerError::MessageError(
                        MessageError::ErrChanoprivsneeded,
                    ));
                }
            }
            Ok(())
        } else {
            Err(InternalServerError::MessageError(
                MessageError::ErrNonicknamegiven,
            ))
        }
    }

    fn handle_not_on_channel(
        data: &KickMessage,
        logger: &mut Logger,
        handler_channels: &mut MutexGuard<HashMap<String, Option<Channel>, RandomState>>,
        server: &Arc<Mutex<Server>>,
        nick: &Option<String>,
    ) -> Result<(), InternalServerError> {
        if let Some(Some(channel)) = handler_channels.get(&data.channel) {
            if !channel.members.contains(&data.user) {
                if nick.is_none() {
                    logger.error_log("KICK", RPL_NO_NICK, ERR_NOTONCHANNEL);
                } else {
                    logger.error_log("KICK", nick.as_ref().unwrap(), ERR_NOTONCHANNEL);
                }
                return Err(InternalServerError::MessageError(
                    MessageError::ErrNotonchannel,
                ));
            }
        }

        let is_removed =
            Self::remove_member_from_channel(handler_channels, &data.channel, &data.user);
        if let Some(nick) = nick {
            Self::broadcast_message(data, server, nick);
        }
        if is_removed {
            Ok(())
        } else {
            if nick.is_none() {
                logger.error_log("KICK", RPL_NO_NICK, ERR_NOTONCHANNEL);
            } else {
                logger.error_log("KICK", nick.as_ref().unwrap(), ERR_NOTONCHANNEL);
            }
            Err(InternalServerError::MessageError(
                MessageError::ErrNotonchannel,
            ))
        }
    }

    fn remove_member_from_channel(
        handler_channels: &mut MutexGuard<HashMap<String, Option<Channel>>>,
        channel: &String,
        nick: &String,
    ) -> bool {
        let chl = handler_channels.get_mut(channel).unwrap();
        if let Some(channel) = chl {
            if channel.members.contains(nick) {
                channel.remove(nick);
                return true;
            }
        }
        false
    }

    fn broadcast_message(data: &KickMessage, server: &Arc<Mutex<Server>>, client_nick: &str) {
        if let Ok(server) = server.lock() {
            if !Self::should_broadcast(data, &server) {
                return;
            }
            let msg = Self::build_msg_to_broadcast(data, client_nick);
            Self::send_signal_to_server(msg, &server.sender, client_nick);
        }
    }

    fn should_broadcast(data: &KickMessage, server: &MutexGuard<Server>) -> bool {
        !data.is_broadcast || server.is_root
    }

    fn build_msg_to_broadcast(data: &KickMessage, client_nick: &str) -> String {
        format!(
            ":{} {} {}",
            client_nick,
            data.command,
            data.params.join(" ")
        )
    }

    fn send_signal_to_server(msg: String, sender: &Arc<Mutex<Sender<Signal>>>, nick: &str) {
        if let Ok(server_sender) = sender.lock() {
            if server_sender
                .send(Signal::ServerBroadcast((nick.to_owned(), msg)))
                .is_err()
            {
                println!("Error sending signal to server at join");
            }
        }
    }
}

#[cfg(test)]
mod kick_tests {
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };

    use crate::channel::Channel;

    use super::KickMessage;

    #[test]
    fn test_remove_member_from_channel() {
        let mut bar = Channel::new(None, &"mickey_mouse".to_string());
        bar.topic = "this is a topic".to_string();

        let handler_channels = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));

        let is_removed = KickMessage::remove_member_from_channel(
            &mut handler_channels.lock().unwrap(),
            &"#bar".to_string(),
            &"mickey_mouse".to_string(),
        );

        assert!(is_removed);
    }

    #[test]
    fn test_no_remove_member_from_channel() {
        let mut bar = Channel::new(None, &"mickey_mouse".to_string());
        bar.topic = "this is a topic".to_string();

        let handler_channels = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));

        let is_removed = KickMessage::remove_member_from_channel(
            &mut handler_channels.lock().unwrap(),
            &"#bar".to_string(),
            &"donald_duck".to_string(),
        );

        assert!(!is_removed);
    }
}
