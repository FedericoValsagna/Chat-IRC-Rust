use crate::channel::ChannelMap;
use crate::client_handler::handler_client::ClientHandler;
use crate::parser;
use crate::parser::command::Command;
use crate::utils::constants::{
    ERR_BADCHANNELKEY, ERR_INVITEONLYCHAN, ERR_NEEDMOREPARAMS, ERR_NOSUCHCHANNEL,
};
use crate::{channel::Channel, message::Message};
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::io::Write;
use std::sync::MutexGuard;

/// This struct models a Join operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `channels`: the channels to be joined.  
/// `params`: the params of the given message  
#[derive(PartialEq, Eq, Debug)]
pub struct JoinMessage {
    pub command: Command,
    pub channels: HashMap<String, Option<String>>,
    pub params: Vec<String>,
}

/// This is the common trait for Join Message.  
impl Message for JoinMessage {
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
        let params_needed = 1;
        params.len() < params_needed
    }
}

impl JoinMessage {
    /// This function is in charge of processing the join message.  
    pub fn handle_joinmsg(
        channels: &mut ChannelMap,
        client_nick: &Option<String>,
        data: JoinMessage,
    ) -> Option<String> {
        if JoinMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            return Some(error);
        }

        let mut handler_channels = channels.lock().unwrap();
        if handler_channels.get(data.params[0].as_str()).is_none() {
            Self::create_channel_from_scratch(client_nick.as_ref(), &mut handler_channels, data)
        } else {
            let mut response = Some(String::new());
            data.channels.iter().for_each(|(key, value)| {
                if let Some(Some(channel)) = handler_channels.get_mut(key) {
                    if channel.is_invite_only {
                        response = Some(ClientHandler::response_from(ERR_INVITEONLYCHAN));
                        return;
                    }
                    match &channel.key {
                        Some(k) => {
                            // if channel has a key, check if the passed key is correct
                            // if its correct, add the client to the channel, otherwise send error
                            if let Some(received_value) = value {
                                if k == received_value {
                                    response = Self::add_client_to_channel(client_nick, channel);
                                } else {
                                    response =
                                        Some(ClientHandler::response_from(ERR_BADCHANNELKEY));
                                }
                            } else {
                                // If no key was provided, we'll send bad channel key error as well
                                response = Some(ClientHandler::response_from(ERR_BADCHANNELKEY));
                            }
                        }
                        None => {
                            // Channel has no key
                            response = Self::add_client_to_channel(client_nick, channel);
                        }
                    }
                } else {
                    response = Some(ClientHandler::response_from(ERR_NOSUCHCHANNEL));
                }
            });
            response
        }
    }

    /// This ifunction is in charge of adding a client to a specific channel.  
    fn add_client_to_channel(nick: &Option<String>, channel: &mut Channel) -> Option<String> {
        if let Some(nick) = nick {
            if channel.members.contains(nick) {
                return None;
            }
            channel.add(nick);
            let res_msg = format!("RPL_TOPIC {}", channel.topic);
            let res = ClientHandler::response_from(&res_msg);
            return Some(res);
        }
        None
    }

    /// This function is in charge of creating a channel.  
    fn create_channel_from_scratch(
        client_nick: Option<&String>,
        handler_channels: &mut MutexGuard<HashMap<String, Option<Channel>, RandomState>>,
        data: JoinMessage,
    ) -> Option<String> {
        if let Some(client_nick) = client_nick {
            handler_channels.insert(
                data.params[0].to_string(),
                Some(Channel::new(None, client_nick)),
            );
            println!("New channel created");
            Some(ClientHandler::response_from("RPL_TOPIC"))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod join_tests {

    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };

    use crate::{channel::Channel, parser::command};

    use super::JoinMessage;

    #[test]
    fn test_add_client_to_channel() {
        let mut foo = Channel::new(None, &"mickey_mouse".to_string());

        let response =
            JoinMessage::add_client_to_channel(&Some("donald_duck".to_string()), &mut foo);

        let has_response = response.is_some();

        assert!(has_response);
        assert_eq!(response.unwrap(), "RPL_TOPIC \r\n")
    }

    #[test]
    fn test_create_channel_from_scratch() {
        let mut bar = Channel::new(None, &"mickey_mouse".to_string());
        bar.topic = "this is a topic".to_string();

        let handler_channels = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));

        let channels = Arc::new(Mutex::new(HashMap::from([(
            "#bar".to_string(),
            Some("#bar".to_string()),
        )])));

        let join_data = JoinMessage {
            command: command::Command::Join,
            channels: channels.lock().unwrap().to_owned(),
            params: vec!["bar".to_string()],
        };

        let response = JoinMessage::create_channel_from_scratch(
            Some(&"donald_duck".to_string()),
            &mut handler_channels.lock().unwrap(),
            join_data,
        );

        assert_eq!(response.unwrap(), "RPL_TOPIC\r\n")
    }
}
