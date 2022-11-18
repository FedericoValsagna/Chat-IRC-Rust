use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser::command::Command;
use crate::parser::parser_file;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct PartMessage {
    pub command: Command,
    pub channels: Vec<String>,
    pub params: Vec<String>,
}

impl Message for PartMessage {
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
        let params_needed = 1;
        params.len() < params_needed
    }
}

impl PartMessage {
    pub fn handle_partmsg(handler: &mut ClientHandler, data: PartMessage) {
        let mut handler_channels = handler.channels.lock().unwrap();
        if PartMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            handler.stream.write_all(error.as_bytes()).unwrap();
            return;
        }
        data.channels.iter().for_each(|name| {
            if let Some(c) = &mut handler_channels.get_mut(name) {
                if let Some(channel) = c {
                    if let Some(nick) = &handler.client_connection.nickname {
                        if channel.members.contains(nick) {
                            channel.remove(nick);
                            return;
                        }
                        let error = ClientHandler::response_from("ERR_NOTONCHANNEL");
                        handler.stream.write_all(error.as_bytes()).unwrap();
                    }
                }
            } else {
                let error = ClientHandler::response_from("ERR_NOSUCHCHANNEL");
                handler.stream.write_all(error.as_bytes()).unwrap();
            }
        });
    }
}
