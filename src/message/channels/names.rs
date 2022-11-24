use crate::channel::Channel;
use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::io::Write;
use std::sync::MutexGuard;

#[derive(PartialEq, Eq, Debug)]
pub struct NamesMessage {
    pub command: Command,
    pub channels: Option<Vec<String>>,
    pub params: Vec<String>,
}

impl Message for NamesMessage {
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

    fn validate_params_amount(_params: Vec<String>) -> bool {
        false
    }
}

impl NamesMessage {
    pub fn get_required_names(
        cls: &Vec<String>,
        channels: MutexGuard<HashMap<String, Option<Channel>, RandomState>>,
    ) -> String {
        let mut chanmem_to_list: Vec<String> = vec![];
        chanmem_to_list.push(String::from("RPL_NAMREPLY"));
        channels.iter().for_each(|(name, channel)| {
            if let Some(channel) = channel {
                if cls.is_empty() || cls.contains(name) {
                    let mut name = name.to_string();
                    name.push(' ');
                    name.push_str(&channel.members.join(" "));
                    chanmem_to_list.push(name);
                    chanmem_to_list.push("|".to_string())
                }
            }
        });
        chanmem_to_list.join(" ")
    }

    pub fn handle_namesmsg(handler: &mut ClientHandler, data: NamesMessage) {
        let channels = handler.channels.lock().unwrap();
        let res: String;
        if let Some(cls) = &data.channels {
            res = Self::get_required_names(cls, channels);
        } else {
            res = Self::get_required_names(&vec![], channels);
        }
        let res = ClientHandler::response_from(&res);
        handler.stream.write_all(res.as_bytes()).unwrap();
        handler
            .logger
            .info_log("Logged INFO for names input".to_string());
    }
}
