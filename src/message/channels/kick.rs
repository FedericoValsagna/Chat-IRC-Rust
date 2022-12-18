use crate::channel::{Channel, ChannelMap};
use crate::client_handler::handler_client::ClientHandler;
use crate::errors::error::Error;
use crate::errors::error_res::{
    ERR_CHANOPRIVSNEEDED, ERR_NONICKNAMEGIVEN, ERR_NOSUCHCHANNEL, ERR_NOTONCHANNEL,
};
use crate::logger::Logger;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::server::Server;
use crate::threads::signals::Signal;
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

        if let Err(error) = Self::handle_params(&data, logger) {
            stream.write_all(error.name.as_bytes()).unwrap();
            return false;
        };
        if let Err(error) = Self::handle_no_such_channel(&data, logger, &handler_channels) {
            stream.write_all(error.name.as_bytes()).unwrap();
            return false;
        };
        if let Err(error) =
            Self::handle_oper_priviligies_needed(logger, &mut handler_channels, &data.channel, nick)
        {
            stream.write_all(error.name.as_bytes()).unwrap();
            return false;
        };
        if let Err(error) =
            Self::handle_not_on_channel(&data, logger, &mut handler_channels, server, nick)
        {
            stream.write_all(error.name.as_bytes()).unwrap();
        } else {
            Self::log_kick_operation(logger);
        }
        true
    }

    fn handle_params(data: &KickMessage, logger: &mut Logger) -> Result<(), Error> {
        if KickMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            logger.error_log(&error, "Logged ERROR for kick input".to_string());
            return Err(Error {
                name: error,
                message: "".to_string(),
            });
        }
        Ok(())
    }

    fn handle_no_such_channel(
        data: &KickMessage,
        logger: &mut Logger,
        handler_channels: &MutexGuard<HashMap<String, Option<Channel>, RandomState>>,
    ) -> Result<(), Error> {
        if !handler_channels.contains_key(&data.channel) {
            let error = ClientHandler::response_from(ERR_NOSUCHCHANNEL);
            logger.error_log(
                &error,
                format!("Logged {} for kick input", ERR_NOSUCHCHANNEL),
            );
            return Err(Error {
                name: error,
                message: "".to_string(),
            });
        }
        Ok(())
    }

    fn handle_oper_priviligies_needed(
        logger: &mut Logger,
        handler_channels: &mut MutexGuard<HashMap<String, Option<Channel>, RandomState>>,
        channel: &String,
        nick: &Option<String>,
    ) -> Result<(), Error> {
        if let Some(nick) = nick {
            let chl = handler_channels.get_mut(channel).unwrap();
            if let Some(channel) = chl {
                let oper_users = &channel.operators;
                if !oper_users.contains(nick) {
                    let error = ClientHandler::response_from(ERR_CHANOPRIVSNEEDED);
                    logger.error_log(
                        &error,
                        format!("Logged {} for kick input", ERR_CHANOPRIVSNEEDED),
                    );
                    return Err(Error {
                        name: error,
                        message: "".to_string(),
                    });
                }
            }
            Ok(())
        } else {
            let error = ClientHandler::response_from(ERR_NONICKNAMEGIVEN);
            Err(Error {
                name: error,
                message: "".to_string(),
            })
        }
    }

    fn handle_not_on_channel(
        data: &KickMessage,
        logger: &mut Logger,
        handler_channels: &mut MutexGuard<HashMap<String, Option<Channel>, RandomState>>,
        server: &Arc<Mutex<Server>>,
        nick: &Option<String>,
    ) -> Result<(), Error> {
        if let Some(Some(channel)) = handler_channels.get(&data.channel) {
            if !channel.members.contains(&data.user) {
                let error = ClientHandler::response_from(ERR_NOTONCHANNEL);
                logger.error_log(
                    &error,
                    format!("Logged {} for kick input", ERR_NOTONCHANNEL),
                );
                return Err(Error {
                    name: error,
                    message: "".to_string(),
                });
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
            let error = ClientHandler::response_from(ERR_NOTONCHANNEL);
            logger.error_log(
                &error,
                format!("Logged {} for kick input", ERR_NOTONCHANNEL),
            );
            Err(Error {
                name: error,
                message: "".to_string(),
            })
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

    fn log_kick_operation(logger: &mut Logger) {
        logger.info_log("Logged INFO for kick input".to_string());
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
