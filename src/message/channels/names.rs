use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser::command::Command;
use crate::parser::parser_file;
use std::io::Write;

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
        let message = parser_file::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(_params: Vec<String>) -> bool {
        false
    }
}

impl NamesMessage {
    pub fn handle_namesmsg(handler: &mut ClientHandler, data: NamesMessage) {
        let channels = handler.channels.lock().unwrap();
        if let Some(cls) = &data.channels {
            let mut chanmem_to_list: Vec<String> = vec![];
            chanmem_to_list.push(String::from("RPL_NAMREPLY"));
            channels.iter().for_each(|(name, channel)| {
                if let Some(channel) = channel {
                    if cls.contains(name) {
                        let mut name = name.to_string();
                        name.push(' ');
                        name.push_str(&channel.members.join(" "));
                        chanmem_to_list.push(name);
                        chanmem_to_list.push("|".to_string())
                    }
                }
            });
            let res = chanmem_to_list.join(" ");
            let res = ClientHandler::response_from(&res);
            handler.stream.write_all(res.as_bytes()).unwrap();
        } else {
            let mut chan_members: Vec<String> = vec![];
            chan_members.push(String::from("RPL_NAMREPLY "));
            channels.iter().for_each(|(name, channel)| {
                if let Some(channel) = channel {
                    let mut name = name.to_string();
                    name.push(' ');
                    name.push_str(&channel.members.join(" "));
                    chan_members.push(name);
                    chan_members.push("|".to_string());
                }
            });
            let res = chan_members.join(" ");
            let res = ClientHandler::response_from(&res);
            handler.stream.write_all(res.as_bytes()).unwrap();
        }
    }
}
