use crate::channel::{Channel, ChannelMap};
use crate::client_handler::handler_client::ClientHandler;
use crate::errors::error::Error;
use crate::errors::error_res::ERR_NONICKNAMEGIVEN;
use crate::logger::Logger;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::utils::constants::RPL_NAMREPLY;
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::MutexGuard;

/// This struct models a Names operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `channels`: the channels to be named.  
/// `params`: the params of the given message  
#[derive(PartialEq, Eq, Debug)]
pub struct NamesMessage {
    pub command: Command,
    pub channels: Option<Vec<String>>,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for Names Message.  
impl Message for NamesMessage {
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

    fn validate_params_amount(_params: Vec<String>) -> bool {
        false
    }
}

impl NamesMessage {
    /// This function is in charge of retrieving the required names.  
    pub fn get_required_names(
        cls: &Vec<String>,
        channels: MutexGuard<HashMap<String, Option<Channel>, RandomState>>,
        nickname: String,
    ) -> String {
        let mut chanmem_to_list: Vec<String> = vec![];
        chanmem_to_list.push(String::from(RPL_NAMREPLY));
        channels.iter().for_each(|(name, channel)| {
            if let Some(channel) = channel {
                if (channel.is_private || channel.is_secret)
                    && (!channel.members.contains(&nickname)
                        && !channel.pending_invited_members.contains(&nickname))
                {
                    return;
                }
                if cls.is_empty() || cls.contains(name) {
                    let mut name = name.to_string();
                    name.push(' ');
                    name.push_str(&channel.members.join(" "));
                    chanmem_to_list.push(name);
                    chanmem_to_list.push("|".to_string())
                }
            }
        });
        chanmem_to_list.join(" ")
    }

    /// This function is in charge of processing the names message.  
    pub fn handle_namesmsg(
        data: NamesMessage,
        channels: ChannelMap,
        nickname: Option<&String>,
        stream: &mut TcpStream,
        logger: &mut Logger,
    ) -> Result<(), Error> {
        let channels = channels.lock().unwrap();
        let res: String;
        if let (Some(cls), Some(nickname)) = (&data.channels, nickname) {
            res = Self::get_required_names(cls, channels, nickname.to_string());
        } else if let Some(nickname) = nickname {
            res = Self::get_required_names(&vec![], channels, nickname.to_string());
        } else {
            return Err(Error {
                name: ERR_NONICKNAMEGIVEN.to_string(),
                message: "Connection doesn't know the nickname".to_string(),
            });
        }
        let res = ClientHandler::response_from(&res);
        stream.write_all(res.as_bytes()).unwrap();
        Self::log_info_operation(logger);
        Ok(())
    }

    fn log_info_operation(logger: &mut Logger) {
        logger.info_log("Logged INFO for names input".to_string());
    }
}

#[cfg(test)]
mod names_tests {

    use std::{
        collections::{HashMap, HashSet},
        sync::{Arc, Mutex},
    };

    use crate::channel::Channel;

    use super::NamesMessage;

    #[test]
    fn test_get_required_names() {
        let channel_01 = Channel {
            members: vec!["mickey_mouse".to_string(), "donald_duck".to_string()],
            key: Some("first_channel".to_string()),
            topic: "some_topic".to_string(),
            is_invite_only: true,
            is_private: false,
            is_secret: false,
            is_topic_settable_only_for_opers: false,
            is_moderated: true,
            user_limit: 0,
            banned_clients: vec![],
            operators: HashSet::<String>::new(),
            moderated_speak_permission_clients: HashSet::<String>::new(),
            pending_invited_members: HashSet::<String>::new(),
        };

        let channels = Arc::new(Mutex::new(HashMap::new()));
        channels
            .lock()
            .unwrap()
            .insert("first_channel".to_string(), Some(channel_01));

        let response = NamesMessage::get_required_names(
            &vec!["first_channel".to_string()],
            channels.lock().unwrap(),
            "mickey_mouse".to_string(),
        );

        assert_eq!(
            response,
            "RPL_NAMREPLY first_channel mickey_mouse donald_duck |"
        )
    }
}
