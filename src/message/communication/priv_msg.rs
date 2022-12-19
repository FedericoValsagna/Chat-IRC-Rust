use crate::channel::{Channel, ChannelMap};
use crate::client_handler::client::ClientMap;
use crate::client_handler::handler_client::ClientMessageStatus;
use crate::client_handler::registered_client::RegisteredClient;
use crate::errors::error::{self, Error};
use crate::errors::error_res::ERR_NOSUCHNICK;
use crate::parser;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::utils::constants::CRLF;
use crate::{message::Message, parser::command::Command};
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};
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
    pub fn handle_privmsg(
        clients: &ClientMap,
        data: PrivateMessage,
        clients_data: &ClientMessageStatus,
        nickname: Option<String>,
        stream: TcpStream,
        channels: ChannelMap,
        server: &Arc<Mutex<Server>>,
    ) -> Result<(), Error> {
        if let (Ok(clients), Ok(channels), Ok(server)) =
            (clients.lock(), channels.lock(), server.lock())
        {
            if let Some(sender_nick) = nickname {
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
        server: &MutexGuard<Server>,
        params: &[String],
        command: &Command,
        sender_nick: &str,
        is_away: bool
    ) -> Result<(), Error> {
        if !Self::should_broadcast(is_broadcast, server.is_root, is_away) {
            println!("ENTRA EN SHOULDBROAD");
            return Ok(());
        }
        println!("TODO OK");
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
        clients: &HashMap<String, TcpStream>,
        channels: &HashMap<String, Option<Channel>>,
        clients_data: &ClientMessageStatus,
        server: &MutexGuard<Server>,
    ) -> Result<(), Error> {
        let mut text = data.text.to_owned();
        println!("CLIENTS MAP: {:?}", clients);
        Self::validate_msg_to_send(&text, sender.1)?;
        let receivers = Self::get_receivers(&data.recievers, clients, sender.1, server)?;
        if let Ok(registered_clients) = server.registered_clients.lock() {
            Self::send_message_to_clients(
                receivers,
                &mut text,
                sender,
                clients_data,
                data.is_broadcast,
                &registered_clients,
                &server,
            )?;
            Self::send_message_to_channels(
                channels,
                &data.channel_receivers,
                clients,
                &mut text,
                sender,
                data.is_broadcast,
            )?;
        }

        Ok(())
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
        receivers: Vec<(String, Option<&TcpStream>)>,
        msg: &mut String,
        sender: (&String, &TcpStream),
        client_data: &ClientMessageStatus,
        is_broadcast: bool,
        registered_clients: &MutexGuard<HashMap<String, RegisteredClient>>,
        server: &MutexGuard<Server>,  
    ) -> Result<(), Error> {
        for client in receivers.iter() {
            let (name, stream) = client;
            match stream {
                Some(receiver) => {
                    println!(
                        "CLIENT TO SEND PRIVMSG: {:?}, is_broadcast = {}",
                        client, is_broadcast
                    );
                    let client = registered_clients.get(name);
                    println!("SENDING MESSAGE...");
                    let mut msg = format!("PRIVMSG {} {}", sender.0, msg);
                    Self::send_response(&mut msg, *receiver)?;

                    let away_data = client_data.lock().unwrap();
                    println!("AWAY STATUS A LA HORA DE MANDAR UN PRIVMSG DE {:?} IS {:?}", name, away_data.get(name));
                    if let Some(msg) = away_data.get(name) {
                        match msg {
                            Some(away_msg) => {
                                println!("Estamos en el awaymsg");
                                if is_broadcast {
                                    println!("Estamos en el isbroadcast");
                                    let msg_params = format!("{} {}", sender.0, away_msg);
                                    let msg_params: Vec<&str> = msg_params.split(' ').collect();
                                    let params: Vec<String> = msg_params.iter().map(|param| param.to_string()).collect();
                                    Self::broadcast_message(
                                        is_broadcast,
                                        server,
                                        &params,
                                        &Command::Privmsg,
                                        name,
                                        true,
                                    )?;
                                } else {
                                    println!("NO ES ISBROADCAST");
                                    let mut msg = format!("PRIVMSG {} {}", name, away_msg);
                                    Self::send_response(&mut msg, sender.1)?;
                                    println!("Setting away status");
                                }
                            }
                            None => println!("Unsetting away status"),
                        }
                    }
                }
                _ => {
                    println!("ESTA ENTRANDO ACA!");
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

    fn should_send_message(
        registered_client: Option<&RegisteredClient>,
        server_port: &String,
    ) -> bool {
        if let Some(client) = registered_client {
            if &client.server == server_port {
                return true;
            }
        }
        false
    }

    /// Sends the message to all of the members of the channel
    /// passed in the message params
    fn send_message_to_channels(
        channels: &HashMap<String, Option<Channel>>,
        channel_receivers: &[String],
        clients: &HashMap<String, TcpStream>,
        msg: &mut String,
        sender: (&String, &TcpStream),
        is_broadcast: bool,
    ) -> Result<(), Error> {
        let (sender_nick, sender_stream) = sender;
        for channel_name in channel_receivers.iter() {
            if let Some(channel) = channels.get(channel_name) {
                if let Some(channel) = channel {
                    for client in channel.members.iter() {
                        if let Some(receiver_stream) = clients.get(client) {
                            let mut msg =
                                format!("PRIVMSG {} {} {}", channel_name, sender_nick, msg);
                            Self::send_response(&mut msg, receiver_stream)?;
                        } else if !is_broadcast {
                            let mut msg = format!("ERR_NORECIPIENT {} {}", channel_name, client);
                            Self::send_response(&mut msg, sender_stream)?;
                        }
                    }
                }
            } else if !is_broadcast {
                let mut msg = format!("ERR_CANNOTSENDTOCHAN {}", channel_name);
                Self::send_response(&mut msg, sender_stream)?;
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
        clients: &'a HashMap<String, TcpStream>,
        sender: &TcpStream,
        server: &MutexGuard<Server>,
    ) -> Result<Vec<(String, Option<&'a TcpStream>)>, Error> {
        let mut map = vec![];
        for nick in receivers.iter() {
            match clients.get(nick) {
                Some(client) => {
                    map.push((nick.to_owned(), Some(client)));
                }
                None => {
                    if !server.registered_clients.lock().unwrap().contains_key(nick) {
                        let mut error_msg = format!("{} {}", ERR_NOSUCHNICK, nick);
                        Self::send_response(&mut error_msg, sender)?;
                        map.push((nick.to_owned(), None));
                    }
                }
            }
        }
        Ok(map.to_owned())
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
