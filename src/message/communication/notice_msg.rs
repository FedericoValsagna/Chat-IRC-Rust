use crate::client_handler::client::ClientMap;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::threads::signals::Signal;
use crate::utils::constants::CRLF;
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::{collections::HashMap, net::TcpStream};

#[derive(PartialEq, Eq, Debug)]
pub struct NoticeMessage {
    pub command: Command,
    pub recievers: Vec<String>,
    pub text: String,
    pub params: Vec<String>,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
}

impl Message for NoticeMessage {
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

impl NoticeMessage {
    // Notice Message's difference with Private message server side relies on not sending the automatic responses errors to the client.
    pub fn send_message(
        sender: &Option<String>,
        recievers: &Vec<String>,
        text: &String,
        clients: &HashMap<String, TcpStream>,
    ) {
        println!("HashMap {:?}", clients);
        println!("send_message({:?}, {:?}, {})", sender, recievers, text);
        let recievers: Vec<Option<&TcpStream>> =
            recievers.iter().map(|nick| clients.get(nick)).collect();
        recievers.iter().for_each(move |client| match client {
            Some(receiver) => {
                let mut receiver = receiver.try_clone().unwrap();
                if let Some(sender) = sender {
                    let res = Self::create_response(sender, text);
                    receiver.write_all(res.as_bytes()).unwrap();
                    println!("sending notice message...");
                } else {
                    println!("error sending notice message");
                }
            }
            _ => {
                println!("error sending notice message");
            }
        })
    }

    fn create_response(sender: &str, text: &str) -> String {
        let mut res = format!("NOTICE {} {}", sender, text);
        res.push_str(CRLF);
        res
    }

    fn broadcast_to_servers(
        nickname: &Option<String>,
        data: NoticeMessage,
        sender: &Arc<Mutex<Sender<Signal>>>,
        server_port: &str,
    ) {
        println!("ENTRO A BROADCAST MESSAGE IN NOTICE");
        if let Ok(server_sender) = sender.lock() {
            if let Some(nick) = nickname {
                let msg = Self::message_to_string(data, nick, server_port);
                println!("MSG NOTICE: {}", msg);
                if let Err(err) = server_sender.send(Signal::ServerBroadcast(msg)) {
                    println!("Error sending message to server: {:?}", err);
                }
            }
        }
    }

    fn message_to_string(message: NoticeMessage, sender_nick: &str, server_port: &str) -> String {
        let params = message.params.join(" ");
        // FIXME: remove BROADCAST flag
        format!(
            "{} BROADCAST {} {} {}",
            message.command, sender_nick, server_port, params
        )
    }

    pub fn handle_noticemsg(
        clients: &ClientMap,
        data: NoticeMessage,
        nickname: Option<String>,
        server_sender: &Arc<Mutex<Sender<Signal>>>,
        server_port: &str,
    ) {
        let clients = clients.lock().unwrap();
        let nick = if data.broadcast_sender.is_some() {
            &data.broadcast_sender
        } else {
            &nickname
        };
        NoticeMessage::send_message(nick, &data.recievers, &data.text, &clients);
        if !data.is_broadcast {
            NoticeMessage::broadcast_to_servers(&nickname, data, server_sender, server_port);
        }
    }
}
