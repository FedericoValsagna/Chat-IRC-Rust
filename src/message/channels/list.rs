use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct ListMessage {
    pub command: Command,
    pub channels: Option<Vec<String>>,
    // pub server: Option<i32>, TODO: add when we have multiple servers
    pub params: Vec<String>,
}

impl Message for ListMessage {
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

impl ListMessage {
    pub fn handle_listmsg(handler: &mut ClientHandler, data: ListMessage) -> bool {
        if ListMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            handler
                .logger
                .error_log(&error, "Logged ERROR for list input".to_string());
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }

        let channels = handler.channels.lock().unwrap();
        if let Some(cls) = &data.channels {
            // TODO: improve parsing data so I can check by None in Option<>
            if cls.len() == 1 && cls.contains(&"".to_string()) {
                let c = channels.keys().cloned().collect::<Vec<String>>();
                let res_msg = format!("RPL_LIST {:?}", c);
                let res = ClientHandler::response_from(&res_msg);
                handler.stream.write_all(res.as_bytes()).unwrap();
                handler
                    .logger
                    .info_log("Logged INFO for list input".to_string());
                return false;
            }
            let mut channels_to_list = Vec::<String>::new();
            channels.iter().for_each(|(key, _)| {
                if cls.contains(key) {
                    channels_to_list.push(key.to_string())
                }
            });
            let res_msg = format!("RPL_LISTEND {:?}", channels_to_list);
            let res = ClientHandler::response_from(&res_msg);
            handler.stream.write_all(res.as_bytes()).unwrap();
            handler
                .logger
                .info_log("Logged INFO for list input".to_string());
            return false;
        }
        true
    }
}
