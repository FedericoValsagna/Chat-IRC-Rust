use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::parser::parser_file;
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
        let message = parser_file::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}

impl PrivateMessage {
    // IDEA: instead of sending the message, return vec of
    // clients to write to and let the client handler send
    // the message to all of the clients
    pub fn send_message(
        sender: &Option<String>,
        recievers: Vec<String>,
        text: String,
        clients: &HashMap<String, TcpStream>,
    ) {
        println!("HashMap {:?}", clients);
        let recievers: Vec<Option<&TcpStream>> = recievers
            .iter()
            .map(|nick| match clients.get(nick) {
                Some(client) => Some(client),
                None => {
                    println!("entre al none en el primer match");
                    None
                }
            })
            .collect();
        println!("recievers {:?}", recievers);
        recievers.iter().for_each(move |client| match client {
            Some(receiver) => {
                let mut receiver = receiver.try_clone().unwrap();
                if let Some(sender) = sender {
                    let res = Self::create_response(sender, &text);
                    receiver.write_all(res.as_bytes()).unwrap();
                    println!("sending private message...");
                } else {
                    println!("error sending priv message");
                }
            }
            _ => {
                println!("error sending priv message");
            }
        })
    }

    fn create_response(sender: &str, text: &str) -> String {
        let mut res = format!("PRIVMSG {} {}", sender, text);
        res.push('\0');
        res
    }

    pub fn handle_privmsg(clients: &ClientMap, handler: &ClientHandler, data: PrivateMessage) {
        let clients = clients.lock().unwrap();
        PrivateMessage::send_message(
            &handler.client_connection.nickname,
            data.recievers,
            data.text,
            &clients,
        );
    }
}
