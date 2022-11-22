use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::logger::Logger;
use crate::parser;
use crate::utils::constants::CRLF;
use crate::{message::Message, parser::command::Command};
use std::io::Write;
use std::{collections::HashMap, net::TcpStream};

#[derive(PartialEq, Eq, Debug)]
pub struct PrivateMessage {
    pub command: Command,
    pub recievers: Vec<String>,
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
    pub fn handle_privmsg(clients: &ClientMap, handler: &mut ClientHandler, data: PrivateMessage) {
        let clients = clients.lock().unwrap();
        Self::send_message(
            &handler.client_connection.nickname,
            data.recievers,
            data.text,
            &clients,
            &mut handler.logger,
        );
    }

    fn send_message(
        sender: &Option<String>,
        receivers: Vec<String>,
        text: String,
        clients: &HashMap<String, TcpStream>,
        logger: &mut Logger,
    ) {
        let receivers = Self::get_receivers(receivers, clients, sender);
        receivers.iter().for_each(move |client| match client {
            Some(receiver) => {
                let mut receiver = receiver.try_clone().unwrap();
                Self::write_msg_to_stream(sender, &text, &mut receiver);
            }
            _ => {
                logger.error_log(
                    "Error sending priv message",
                    "Error sending priv message".to_string(),
                );
            }
        })
    }

    fn create_success_res(sender: &str, text: &str) -> String {
        let mut res = format!("PRIVMSG {} {}", sender, text);
        res.push_str(CRLF);
        res
    }

    fn write_msg_to_stream(sender: &Option<String>, text: &str, receiver: &mut TcpStream) {
        if let Some(sender) = sender {
            let res = Self::create_success_res(sender, text);
            receiver.write_all(res.as_bytes()).unwrap();
            println!("Sending private message...");
        } else {
            println!("Error sending priv message");
        }
    }

    fn send_err_response(
        sender: &Option<String>,
        clients: &HashMap<String, TcpStream>,
        nick: &str,
    ) {
        if let Some(sender) = sender {
            if let Some(sender_stream) = clients.get(sender).as_mut() {
                let mut res = format!("ERR_NOSUCHNICK: {}", nick);
                res.push_str(CRLF);
                sender_stream.write_all(res.as_bytes()).unwrap();
            }
        }
    }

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
                    Self::send_err_response(sender, clients, nick);
                    None
                }
            })
            .collect()
    }
}
