use crate::channel::{Channel, ChannelMap};
use crate::client_handler::handler_client::ClientHandler;
use crate::db::dbmanager::DatabaseManager;
use crate::errors::error::Error;
use crate::errors::error_res::{ERR_CHANOPRIVSNEEDED, ERR_NOSUCHCHANNEL, ERR_NOTONCHANNEL};
use crate::logger::Logger;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::threads::signals::Signal;
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::mpsc::Sender;
use std::sync::{mpsc, MutexGuard};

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
        nick: &String,
        channels: ChannelMap,
        stream: &mut TcpStream,
        db: &DatabaseManager,
    ) -> bool {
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
        let db_sender = db.sender.lock().unwrap();
        if let Err(error) =
            Self::handle_not_on_channel(data, logger, &mut handler_channels, db_sender)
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
        nick: &String,
    ) -> Result<(), Error> {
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
    }

    fn handle_not_on_channel(
        data: KickMessage,
        logger: &mut Logger,
        handler_channels: &mut MutexGuard<HashMap<String, Option<Channel>, RandomState>>,
        db_sender: MutexGuard<Sender<Signal>>,
    ) -> Result<(), Error> {
        let (sender, receiver) = mpsc::channel();
        let mut v = Vec::new();
        let u = data.user;
        v.push(u);
        if let Err(err) = db_sender.send(Signal::GetClientData((v, sender))) {
            println!("Error when requesting data from database {:?}", err);
        }
        if let Ok(result) = receiver.recv() {
            if result.is_empty() {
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
            let nick = result[0].nickname.as_ref().unwrap();
            let is_removed = Self::remove_member_from_channel(handler_channels, data.channel, nick);
            if is_removed {
                return Ok(());
            } else {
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
        Ok(())
    }

    fn remove_member_from_channel(
        handler_channels: &mut MutexGuard<HashMap<String, Option<Channel>>>,
        channel: String,
        nick: &String,
    ) -> bool {
        let chl = handler_channels.get_mut(&channel).unwrap();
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
            "#bar".to_string(),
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
            "#bar".to_string(),
            &"donald_duck".to_string(),
        );

        assert!(!is_removed);
    }
}
