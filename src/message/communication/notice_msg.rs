use crate::client::{Client, ClientMap};
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::threads::signals::Signal;
use crate::utils::constants::CRLF;
use std::collections::HashMap;
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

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
        clients: &HashMap<String, Client>,
    ) {
        println!("Clients HashMap {:?}", clients.keys());
        println!("send_message({:?}, {:?}, {})", sender, recievers, text);
        let recievers: Vec<&Client> = recievers
            .iter()
            .filter_map(|nick| clients.get(nick))
            .collect();
        recievers.iter().for_each(move |client| {
            if let (Some(sender), Some(mut receiver_socket)) = (sender, client.socket.as_ref()) {
                let res = Self::create_response(sender, text);
                if let Err(err) = receiver_socket.write_all(res.as_bytes()) {
                    println!("ERROR SENDING NOTICE: {:?}", err);
                }
                println!("sending notice message...");
            } else {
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
        data: &NoticeMessage,
        sender: &Arc<Mutex<Sender<Signal>>>,
    ) {
        println!("ENTRO A BROADCAST MESSAGE IN NOTICE");
        if let Ok(server_sender) = sender.lock() {
            if let Some(nick) = nickname {
                let msg = Self::message_to_string(data, nick);
                if let Err(err) =
                    server_sender.send(Signal::ServerBroadcast((nick.to_owned(), msg)))
                {
                    println!("Error sending message to server: {:?}", err);
                }
            }
        }
    }

    fn message_to_string(message: &NoticeMessage, sender_nick: &str) -> String {
        let params = message.params.join(" ");
        format!(":{} {} {}", sender_nick, message.command, params)
    }

    pub fn handle_noticemsg(
        clients: &ClientMap,
        data: NoticeMessage,
        nickname: Option<String>,
        server_sender: &Arc<Mutex<Sender<Signal>>>,
        is_root: &bool,
    ) {
        let clients = clients.lock().unwrap();
        let nick = if data.broadcast_sender.is_some() {
            &data.broadcast_sender
        } else {
            &nickname
        };
        NoticeMessage::send_message(nick, &data.recievers, &data.text, &clients);
        if !data.is_broadcast || *is_root {
            NoticeMessage::broadcast_to_servers(nick, &data, server_sender);
        }
    }
}
