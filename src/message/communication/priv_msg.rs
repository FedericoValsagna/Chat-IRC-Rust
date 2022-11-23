use crate::channel::{ChannelMap, Channel};
use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::errors::error::Error;
use crate::logger::Logger;
use crate::parser;
use crate::utils::constants::CRLF;
use crate::{message::Message, parser::command::Command};
use std::io::Write;
use std::{collections::HashMap, net::TcpStream};

/// This struct models a Private Message inside our server.
/// Params:  
/// `command`: message type
/// `receivers`: list of nicknames who will receive the message
/// `channel_receivers`: list of channels who will receive the message
/// `text`: message sent
/// `params`: list of all of the params sent in the message
#[derive(PartialEq, Eq, Debug)]
pub struct PrivateMessage {
    pub command: Command,
    pub recievers: Vec<String>,
    pub channel_receivers: Vec<String>,
    pub text: String,
    pub params: Vec<String>,
}

impl Message for PrivateMessage {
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
        params.len() != params_needed
    }
}

impl PrivateMessage {
    /// Handles the private message and calls send_message method
    pub fn handle_privmsg(clients: &ClientMap, handler: &mut ClientHandler, data: PrivateMessage) -> Result<(), Error> {
        if let (Ok(clients), Ok(channels)) = (clients.lock(), handler.channels.lock()) {
            Self::send_message(
                &handler.client_connection.nickname,
                data.recievers,
                data.text,
                &clients,
                &channels,
                &mut handler.logger,
            )?;
        }
        Ok(())
    }

    /// Method in charge of sending `text` to all clients or channels
    fn send_message(
        sender: &Option<String>,
        receivers: Vec<String>,
        text: String,
        clients: &HashMap<String, TcpStream>,
        channels: &HashMap<String, Option<Channel>>,
        logger: &mut Logger,
    ) -> Result<(), Error> {
        let receivers = Self::get_receivers(receivers, clients, sender);
        if let Some(sender) = sender {
            let mut msg = format!("PRIVMSG {} {}", sender, text);
            Self::send_message_to_clients(receivers, &mut msg, logger)?;
            Self::send_message_to_channels(channels, clients, &mut msg);
            Ok(())
        } else {
            Err(Error {
                name: "PRIVMSGERR".to_string(),
                message: "Error while attempting to send private message".to_string()
            })
        }
    }

    fn send_message_to_clients(receivers: Vec<Option<&TcpStream>>, msg: &mut String, logger: &mut Logger) -> Result<(), Error> {
        receivers.iter().for_each(move |&client| -> Result<(), Error> {
            match client {
                Some(receiver) => {
                    Self::send_response(msg, receiver)?;
                }
                _ => {
                    Err(Error {
                        name: "SEND_PRIVMSG_CLIENTS".to_string(),
                        message: "Client nickname was None".to_string()
                    })
                }
            }
            Ok(())
        });
        Ok(())
    }

    /// Sends the message to all of the members of the channel
    /// passed in the message params
    fn send_message_to_channels(
        channels: &HashMap<String, Option<Channel>>,
        clients: &HashMap<String, TcpStream>,
        msg: &mut String
    ) {
        channels.iter().for_each(|(_, channel)| {
            if let Some(channel) = channel {
                channel.members.iter().for_each(|client| {
                    if let Some(stream) = clients.get(client) {
                        Self::send_response(msg, stream);
                    }
                })
            }
        });
    }

    /// Receives a message and stream. Appends the CRLF char at the
    /// end of the message and attempts to send the message to the given stream.
    fn send_response(text: &mut String, receiver: &TcpStream) -> Result<(), Error> {
        text.push_str(CRLF);
        if let Ok(mut stream) = receiver.try_clone() {
            if let Err(err) = stream.write_all(text.as_bytes()) {
                println!("Error writing to stream: {:?}", err);
                return Err(Error {
                    name: "SEND_RES_ERR".to_string(),
                    message: err.to_string()
                });
            }
            println!("Sending response...");
            Ok(())
        } else {
            Err(Error {
                name: "SEND_RES_ERR".to_string(),
                message: "Error when attempting to clone TcpStream".to_string()
            })
        }
    }

    /// Gets a list of client streams from a vector of client nicknames.  
    /// If a given nickname doesn't exist, the ERR_NOSUCHNICK error will
    /// be sent to the sending client.
    fn get_receivers<'a>(
        receivers: Vec<String>,
        clients: &'a HashMap<String, TcpStream>,
        sender: &'a Option<String>,
    ) -> Vec<Option<&'a TcpStream>> {
        receivers
            .iter()
            .map(|nick| match clients.get(nick) {
                Some(client) => Some(client),
                None => {
                    if let Some(client_nick) = sender {
                        if let Some(stream) = clients.get(client_nick) {
                            let mut error_msg = format!("ERR_NOSUCHNICK: {}", nick);
                            Self::send_response(&mut error_msg, stream);
                        }
                    }
                    None
                }
            })
            .collect()
    }
}
