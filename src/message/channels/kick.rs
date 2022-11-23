use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::threads::signals::Signal;
use std::io::Write;
use std::sync::mpsc;

#[derive(PartialEq, Eq, Debug)]
pub struct KickMessage {
    pub command: Command,
    pub channel: String,
    pub user: String,
    // pub user comment: String?
    pub params: Vec<String>,
}

impl Message for KickMessage {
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
        params.len() < params_needed
    }
}

impl KickMessage {
    pub fn handle_kickmsg(handler: &mut ClientHandler, data: KickMessage) -> bool {
        let mut handler_channels = handler.channels.lock().unwrap();
        if KickMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            handler
                .logger
                .error_log(&error, "Logged ERROR for kick input".to_string());
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        if !handler_channels.contains_key(&data.channel) {
            let error = ClientHandler::response_from("ERR_NOSUCHCHANNEL");
            handler
                .logger
                .error_log(&error, "Logged ERROR for kick input".to_string());
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        let (sender, receiver) = mpsc::channel();
        let db_sender = handler.db.sender.lock().unwrap();
        let mut v = Vec::new();
        let u = data.user.clone();
        v.push(u);
        if let Err(err) = db_sender.send(Signal::GetClientData((v, sender))) {
            println!("Error when requesting data from database {:?}", err);
        }
        if let Ok(result) = receiver.recv() {
            if result.is_empty() {
                println!("No client info");
                return false;
            }
            let is_oper = result[0].is_operator.unwrap();
            if !is_oper {
                let error = ClientHandler::response_from("ERR_CHANOPRIVSNEEDED");
                handler
                    .logger
                    .error_log(&error, "Logged ERROR for kick input".to_string());
                handler.stream.write_all(error.as_bytes()).unwrap();
                return false;
            }
        }

        for (_key, val) in handler_channels.iter_mut() {
            // TODO: Refactor this whole function
            let channel = val.as_mut().unwrap();
            if channel.members.contains(&data.user) {
                channel.remove(&data.user);
                return true;
            }
            else {
                let error = ClientHandler::response_from("ERR_NOSUCHCHANNEL");
                handler
                    .logger
                    .error_log(&error, "Logged ERROR for kick input".to_string());
                handler.stream.write_all(error.as_bytes()).unwrap();
                return false;
            }
        }
        true
    }
}
