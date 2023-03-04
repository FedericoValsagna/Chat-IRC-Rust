use crate::channel::ChannelMap;
use crate::client::handler::ClientHandler;
use crate::errors::error_res::{
    ERR_BADCHANNELKEY, ERR_INVITEONLYCHAN, ERR_NEEDMOREPARAMS, ERR_NOSUCHCHANNEL,
};
use crate::parser;
use crate::parser::command::Command;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::utils::constants::RPL_NOTOPIC;
use crate::{channel::Channel, message::Message};
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};

/// This struct models a Join operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `channels`: the channels to be joined.  
/// `params`: the params of the given message  
#[derive(PartialEq, Eq, Debug)]
pub struct JoinMessage {
    pub command: Command,
    pub channels: HashMap<String, Option<String>>,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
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
    pub fn execute_joinmsg(
        channels: &mut ChannelMap,
        client_nick: &Option<String>,
        data: &JoinMessage,
        server: &Arc<Mutex<Server>>,
    ) -> Option<String> {
        if JoinMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            return Some(error);
        }
        let mut handler_channels = channels.lock().unwrap();
        let mut response = Some(String::new());
        let nick = if data.is_broadcast {
            &data.broadcast_sender
        } else {
            client_nick
        };
        data.channels.iter().for_each(|(key, value)| {
            if handler_channels.get(key.as_str()).is_none() {
                response = Self::create_channel_from_scratch(
                    nick.as_ref(),
                    &mut handler_channels,
                    key.to_string(),
                    value,
                );
                Self::broadcast_message(data, server, nick.as_ref());
            } else if let (Some(Some(channel)), Some(nickname)) =
                (handler_channels.get_mut(key), nick)
            {
                if channel.is_invite_only && !channel.pending_invited_members.contains(nickname) {
                    response = Some(ClientHandler::response_from(ERR_INVITEONLYCHAN));
                    return;
                }
                match &channel.key {
                    Some(k) => {
                        // if channel has a key, check if the passed key is correct
                        // if its correct, add the client to the channel, otherwise send error
                        if let Some(received_value) = value {
                            if k == received_value {
                                response = Self::add_client_to_channel(nick, channel);
                                Self::broadcast_message(data, server, nick.as_ref());
                            } else {
                                response = Some(ClientHandler::response_from(ERR_BADCHANNELKEY));
                            }
                        } else {
                            // If no key was provided, we'll send bad channel key error as well
                            response = Some(ClientHandler::response_from(ERR_BADCHANNELKEY));
                        }
                    }
                    None => {
                        // Channel has no key
                        response = Self::add_client_to_channel(nick, channel);
                        Self::broadcast_message(data, server, nick.as_ref());
                    }
                }
            } else {
                response = Some(ClientHandler::response_from(ERR_NOSUCHCHANNEL));
            }
        });
        print!("response: {:?}", response);
        response
    }

    fn broadcast_message(
        data: &JoinMessage,
        server: &Arc<Mutex<Server>>,
        client_nick: Option<&String>,
    ) {
        if let Ok(server) = server.lock() {
            if !Self::should_broadcast(data, &server) {
                return;
            }
            let nickname =
                Self::get_correct_client_nick(client_nick, data.broadcast_sender.as_ref());
            let msg = Self::build_msg_to_broadcast(data, &nickname);
            Self::send_signal_to_server(msg, &server.sender, &nickname);
        }
    }

    fn get_correct_client_nick(
        client_nick: Option<&String>,
        broadcast_sender: Option<&String>,
    ) -> String {
        let mut nickname = String::new();
        if let Some(nick) = client_nick {
            nickname = nick.to_owned();
        } else if let Some(nick) = broadcast_sender {
            nickname = nick.to_string();
        };
        nickname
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

    fn should_broadcast(data: &JoinMessage, server: &MutexGuard<Server>) -> bool {
        !data.is_broadcast || server.is_root
    }

    fn build_msg_to_broadcast(data: &JoinMessage, client_nick: &str) -> String {
        format!(
            ":{} {} {}",
            client_nick,
            data.command,
            data.params.join(" ")
        )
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
        channel_name: String,
        channel_key: &Option<String>,
    ) -> Option<String> {
        if let Some(client_nick) = client_nick {
            handler_channels.insert(
                channel_name.to_owned(),
                Some(Channel::new(channel_key.clone(), client_nick, channel_name)),
            );
            println!("New channel created");
            Some(ClientHandler::response_from(RPL_NOTOPIC))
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

    use crate::channel::Channel;

    use super::JoinMessage;

    #[test]
    fn test_add_client_to_channel() {
        let mut foo = Channel::new(
            None,
            &"mickey_mouse".to_string(),
            "#test_channel".to_string(),
        );

        let response =
            JoinMessage::add_client_to_channel(&Some("donald_duck".to_string()), &mut foo);

        let has_response = response.is_some();

        assert!(has_response);
        assert_eq!(response.unwrap(), "RPL_TOPIC \r\n")
    }

    #[test]
    fn test_create_channel_from_scratch() {
        let mut bar = Channel::new(
            None,
            &"mickey_mouse".to_string(),
            "#test_channel".to_string(),
        );
        bar.topic = "this is a topic".to_string();

        let handler_channels = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));

        let response = JoinMessage::create_channel_from_scratch(
            Some(&"donald_duck".to_string()),
            &mut handler_channels.lock().unwrap(),
            "bar".to_string(),
            &None,
        );

        assert_eq!(response.unwrap(), "RPL_NOTOPIC\r\n")
    }
}
