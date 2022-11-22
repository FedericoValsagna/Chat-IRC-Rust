use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use std::io::Write;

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
    pub fn handle_kickmsg(handler: &mut ClientHandler, data: KickMessage, clients: &ClientMap) -> bool {
        let handler_channels = handler.channels.lock().unwrap();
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
        let clients = clients.lock().unwrap();
        for (_key, _val) in clients.iter() {
            // necesito un metodo que diga: handler.is_oper(user)
            // ERR_CHANOPRIVSNEEDED
        }
        for (_key, val) in handler_channels.iter() {
            // println!("key: {:?} val: {:?}", key, val.as_ref().unwrap());
            let channel = val.as_ref().unwrap();
            if channel.members.contains(&data.user) {
                let index = channel.members.iter().position(|u| u.to_string() == data.user).unwrap();
                channel.members.remove(index);
                return true;
            } else {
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
