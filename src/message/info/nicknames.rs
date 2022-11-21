use crate::client_handler::handler_client::ClientHandler;
use crate::{
    client_handler::handler_client::ClientMap,
    message::Message,
    parser::{self, command::Command},
};
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct NicknamesMessage {
    pub command: Command,
    pub params: Vec<String>,
}

impl Message for NicknamesMessage {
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
        !params.is_empty()
    }
}

impl NicknamesMessage {
    pub fn handle_nicknamesmsg(clients: &ClientMap, handler: &mut ClientHandler) {
        let clients = clients.lock().unwrap();
        let mut nicknames_list: Vec<String> = vec![];
        nicknames_list.push(String::from("RPL_NICKNAMES"));
        clients.iter().for_each(|(nickname, _)| {
            nicknames_list.push(nickname.to_string());
        });
        let res = nicknames_list.join(" ");
        let res = ClientHandler::response_from(&res);
        handler.stream.write_all(res.as_bytes()).unwrap();
        handler
            .logger
            .info_log("Logged INFO for nicknames input".to_string());
    }
}
