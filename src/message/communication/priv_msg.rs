use crate::channel::{Channel, ChannelMap};
use crate::client::handler::ClientMessageStatus;
use crate::client::Client;
use crate::errors::error::{self, Error};
use crate::errors::error_res::ERR_NOSUCHNICK;
use crate::parser;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::utils::constants::CRLF;
use crate::{message::Message, parser::command::Command};
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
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
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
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
    pub fn send_privmsg(
        data: PrivateMessage,
        clients_data: &ClientMessageStatus,
        nickname: Option<String>,
        stream: TcpStream,
        channels: ChannelMap,
        server: &Arc<Mutex<Server>>,
    ) -> Result<(), Error> {
        if let (Ok(channels), Ok(server)) = (channels.lock(), server.lock()) {
            if let (Some(sender_nick), Ok(clients)) = (nickname, server.registered_clients.lock()) {
                let sender = (&sender_nick, &stream);
                Self::send_message(sender, &data, &clients, &channels, clients_data, &server)?;
                Self::broadcast_message(
                    data.is_broadcast,
                    &server,
                    &data.params,
                    &data.command,
                    &sender_nick,
                    false,
                )?;
            }
        }
        Ok(())
    }

    fn broadcast_message(
        is_broadcast: bool,
        server: &Server,
        params: &[String],
        command: &Command,
        sender_nick: &str,
        is_away: bool,
    ) -> Result<(), Error> {
        if !Self::should_broadcast(is_broadcast, server.is_root, is_away) {
            return Ok(());
        }
        let msg = Self::format_message_to_broadcast(sender_nick, command, params);
        Self::send_signal(&server.sender, msg, sender_nick)?;
        Ok(())
    }

    fn format_message_to_broadcast(
        sender_nick: &str,
        command: &Command,
        params: &[String],
    ) -> String {
        let params = params.join(" ");
        format!(":{} {} {}", sender_nick, command, params)
    }

    fn should_broadcast(is_broadcast: bool, is_root: bool, is_away: bool) -> bool {
        is_root || !is_broadcast || is_away
    }

    fn send_signal(
        sender: &Arc<Mutex<Sender<Signal>>>,
        msg: String,
        sender_nick: &str,
    ) -> Result<(), Error> {
        match sender.lock() {
            Ok(sender) => {
                let sender_nick = sender_nick.to_string();
                if sender
                    .send(Signal::ServerBroadcast((sender_nick, msg)))
                    .is_err()
                {
                    return Err(error::send_signal_err());
                }
                Ok(())
            }
            Err(_) => Err(error::lock_error()),
        }
    }

    /// Method in charge of sending `text` to all clients or channels
    fn send_message(
        sender: (&String, &TcpStream),
        data: &PrivateMessage,
        clients: &HashMap<String, Client>,
        channels: &HashMap<String, Option<Channel>>,
        clients_data: &ClientMessageStatus,
        server: &Server,
    ) -> Result<(), Error> {
        let mut text = data.text.to_owned();
        Self::validate_msg_to_send(&text, sender.1)?;
        let receivers = Self::get_receivers(&data.recievers, clients, sender.1, server)?;
        Self::send_message_to_clients(
            receivers,
            &mut text,
            sender,
            clients_data,
            data.is_broadcast,
            server,
        )?;
        Self::validate_receiving_channels(&data.channel_receivers, channels, sender);
        let receiving_channels = Self::get_receiving_channels(channels, &data.channel_receivers);
        Self::send_message_to_channels(
            receiving_channels,
            clients,
            &mut text,
            sender,
            data.is_broadcast,
            &server.port,
        )?;

        Ok(())
    }

    /// This function will send the ERR_CANNOTSENDTOCHAN message to client if channel
    /// does not exist.
    fn validate_receiving_channels<'a>(
        receiving_channels: &'a [String],
        channels: &'a HashMap<String, Option<Channel>>,
        sender: (&String, &TcpStream),
    ) {
        receiving_channels.iter().for_each(|name| {
            if !channels.contains_key(name) {
                let mut msg = format!("ERR_CANNOTSENDTOCHAN {}", name);
                Self::send_response(&mut msg, sender.1).unwrap();
            }
        });
    }

    /// Gets the receiving channles from the channel map
    fn get_receiving_channels<'a>(
        channels: &'a HashMap<String, Option<Channel>>,
        receiving_channels: &'a [String],
    ) -> Vec<&Channel> {
        channels
            .iter()
            .filter(|(name, channel)| channel.is_some() && receiving_channels.contains(name))
            .map(|(_, channel)| channel.as_ref().unwrap())
            .collect()
    }

    /// Receives a message and checks if its empty. If its empty it
    /// will send the ERR_NOTEXTTOSEND error to sending client
    fn validate_msg_to_send(msg: &String, sender: &TcpStream) -> Result<(), Error> {
        if !msg.is_empty() {
            return Ok(());
        }
        let mut err_msg = String::from("ERR_NOTEXTTOSEND");
        Self::send_response(&mut err_msg, sender)?;
        Err(Error {
            name: "ERR_NOTEXTTOSEND".to_string(),
            message: "No message was sent in private message".to_string(),
        })
    }

    /// Receives a list of clients and sends the message to each of them
    fn send_message_to_clients(
        receivers: Vec<Option<&Client>>,
        msg: &mut String,
        sender: (&String, &TcpStream),
        client_data: &ClientMessageStatus,
        is_broadcast: bool,
        server: &Server,
    ) -> Result<(), Error> {
        let receivers: Vec<&Client> = receivers
            .iter()
            .filter(|client| {
                if let Some(client_info) = client {
                    if let Some(client_server) = &client_info.server {
                        client_server == &server.port
                    } else {
                        false
                    }
                } else {
                    false
                }
            })
            .map(|client| client.unwrap())
            .collect();
        for client in receivers.iter() {
            let name = client.nickname.as_ref().unwrap();
            match &client.socket {
                Some(receiver) => {
                    let mut msg = format!("PRIVMSG {} {}", sender.0, msg);
                    Self::send_response(&mut msg, receiver)?;
                    let away_data = client_data.lock().unwrap();
                    if let Some(msg) = away_data.get(name) {
                        match msg {
                            Some(away_msg) => {
                                if is_broadcast {
                                    let msg_params = format!("{} {}", sender.0, away_msg);
                                    let msg_params: Vec<&str> = msg_params.split(' ').collect();
                                    let params: Vec<String> =
                                        msg_params.iter().map(|param| param.to_string()).collect();
                                    Self::broadcast_message(
                                        is_broadcast,
                                        server,
                                        &params,
                                        &Command::Privmsg,
                                        name,
                                        true,
                                    )?;
                                } else {
                                    let mut msg = format!("PRIVMSG {} {}", name, away_msg);
                                    Self::send_response(&mut msg, sender.1)?;
                                }
                            }
                            None => println!("Unsetting away status"),
                        }
                    }
                }
                _ => {
                    if is_broadcast {
                        return Ok(());
                    }
                    let mut msg = format!("ERR_NORECIPIENT {}", name);
                    Self::send_response(&mut msg, sender.1)?;
                }
            }
        }
        Ok(())
    }

    /// Sends the message to all of the members of the channel
    /// passed in the message params
    fn send_message_to_channels(
        channels: Vec<&Channel>,
        clients: &HashMap<String, Client>,
        msg: &mut String,
        sender: (&String, &TcpStream),
        is_broadcast: bool,
        server_name: &str,
    ) -> Result<(), Error> {
        let (sender_nick, sender_stream) = sender;
        for channel in channels.iter() {
            for nick in channel.members.iter() {
                if let Some(client) = clients.get(nick) {
                    if let Some(client_server) = &client.server {
                        if client_server == server_name {
                            // TODO: change channel.topic to channel.name once we have that
                            // attribute
                            let mut msg =
                                format!("PRIVMSG {} {} {}", channel.topic, sender_nick, msg);
                            Self::send_response(&mut msg, client.socket.as_ref().unwrap())?;
                        }
                    }
                } else if !is_broadcast {
                    // TODO: change channel.topic to channel.name once we have that attribute
                    let mut msg = format!("ERR_NORECIPIENT {} {}", channel.topic, nick);
                    Self::send_response(&mut msg, sender_stream)?;
                }
            }
        }
        Ok(())
    }

    /// Receives a message and stream. Appends the CRLF char at the
    /// end of the message and attempts to send the message to the given stream.
    fn send_response<R: Write>(text: &mut String, mut receiver: R) -> Result<(), Error> {
        text.push_str(CRLF);
        if let Err(err) = receiver.write_all(text.as_bytes()) {
            return Err(Error {
                name: "SEND_RES_ERR".to_string(),
                message: err.to_string(),
            });
        }
        println!("Sending response...");
        Ok(())
    }

    /// Gets a list of client streams and nicknames from a vector of client nicknames.  
    /// If a given nickname doesn't exist, the ERR_NOSUCHNICK error will
    /// be sent to the sending client.
    fn get_receivers<'a>(
        receivers: &'a [String],
        clients: &'a HashMap<String, Client>,
        sender: &TcpStream,
        server: &Server,
    ) -> Result<Vec<Option<&'a Client>>, Error> {
        let mut map = vec![];
        for nick in receivers.iter() {
            match clients.get(nick) {
                Some(client) => {
                    map.push(Some(client));
                }
                None => {
                    if !server.registered_clients.lock().unwrap().contains_key(nick) {
                        let mut error_msg = format!("{} {}", ERR_NOSUCHNICK, nick);
                        Self::send_response(&mut error_msg, sender)?;
                        map.push(None);
                    }
                }
            }
        }
        Ok(map)
    }
}

#[cfg(test)]
mod privmsg_tests {
    use super::*;
    use crate::mocks::MockTcpStream;

    #[test]
    fn send_response_is_ok() {
        let mut msg = String::from("PRIVMSG erne hola!");
        let mock = MockTcpStream::new();
        let res = PrivateMessage::send_response(&mut msg, mock);
        assert!(res.is_ok());
    }
}
