use crate::client_handler::handler_client::ClientHandler;
use crate::parser;
use crate::parser::command::Command;
use crate::{channel::Channel, message::Message};
use std::collections::HashMap;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct JoinMessage {
    pub command: Command,
    pub channels: HashMap<String, Option<String>>,
    pub params: Vec<String>,
}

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
    //repeated code that I can't figure out how to pull due to the error:
    //closure requires unique access to `*handler` but it is already borrowed
    //
    //pub fn structure_res_msg(handler: &mut ClientHandler, channel: &mut Channel) {
    //    if let Some(nick) = &handler.client_connection.nickname {
    //        if channel.members.contains(nick) {
    //            return;
    //        }
    //        channel.add(nick);
    //        let res_msg = format!("RPL_TOPIC {}", channel.topic);
    //        let res = ClientHandler::response_from(&res_msg);
    //        handler.stream.write_all(res.as_bytes()).unwrap();
    //    }
    //}

    pub fn handle_joinmsg(handler: &mut ClientHandler, data: JoinMessage) -> bool {
        // For testing: creates a new channel called #foo
        // to test this, send two JOIN messages, in the second
        // one, the channel should exist
        let mut handler_channels = handler.channels.lock().unwrap();
        if handler_channels.get("#foo").is_none() {
            handler_channels.insert(
                "#foo".to_string(),
                Some(Channel::new(None, "#foo".to_string(), false)),
            );
            println!("cree nuevo cannal #foo");
        }
        if handler_channels.get("#bar").is_none() {
            handler_channels.insert(
                "#bar".to_string(),
                Some(Channel::new(
                    Some("test".to_owned()),
                    "#foo".to_string(),
                    true,
                )),
            );
            println!("cree nuevo cannal #bar");
        }
        if JoinMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            println!("{}", error);
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        // TODO: fix can't use send_message
        data.channels.iter().for_each(|(key, value)| {
            if let Some(Some(channel)) = handler_channels.get_mut(key) {
                if channel.is_invite_only {
                    let error = ClientHandler::response_from("ERR_INVITEONLYCHAN");
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return;
                }
                match &channel.key {
                    Some(k) => {
                        // if channel has a key, check if the passed key is correct
                        // if its correct, add the client to the channel, otherwise send error
                        if let Some(received_value) = value {
                            if k == received_value {
                                if let Some(nick) = &handler.client_connection.nickname {
                                    if channel.members.contains(nick) {
                                        return;
                                    }
                                    channel.add(nick);
                                    let res_msg = format!("RPL_TOPIC {}", channel.topic);
                                    let res = ClientHandler::response_from(&res_msg);
                                    handler.stream.write_all(res.as_bytes()).unwrap();
                                }
                            } else {
                                let error = ClientHandler::response_from("ERR_BADCHANNELKEY");
                                handler.stream.write_all(error.as_bytes()).unwrap();
                            }
                        } else {
                            // If no key was provided, we'll send bad channel key error as well
                            let error = ClientHandler::response_from("ERR_BADCHANNELKEY");
                            handler.stream.write_all(error.as_bytes()).unwrap();
                        }
                        println!("channel members: {:?}", channel.members);
                    }
                    None => {
                        // Channel has no key
                        if let Some(nick) = &handler.client_connection.nickname {
                            if channel.members.contains(nick) {
                                return;
                            }
                            channel.add(nick);
                            let res_msg = format!("RPL_TOPIC {}", channel.topic);
                            let res = ClientHandler::response_from(&res_msg);
                            handler.stream.write_all(res.as_bytes()).unwrap();
                        }
                    }
                }
            } else {
                let error = ClientHandler::response_from("ERR_NOSUCHCHANNEL");
                handler.stream.write_all(error.as_bytes()).unwrap();
            }
        });
        true
    }
}
