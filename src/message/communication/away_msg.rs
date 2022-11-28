use crate::client_handler::handler_client::{ClientHandler, ClientMessageStatus};
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct AwayMessage {
    pub command: Command,
    pub message: Option<String>,
    pub params: Vec<String>,
}

impl Message for AwayMessage {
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

impl AwayMessage {
    pub fn handle_awaymsg(
        handler: &mut ClientHandler,
        data: AwayMessage,
        clients_data: &ClientMessageStatus,
    ) -> bool {
        if let Some(msg) = data.message {
            clients_data.lock().unwrap().insert(
                handler
                    .client_connection
                    .nickname
                    .as_ref()
                    .unwrap()
                    .to_string(),
                Some(msg),
            );
            handler.client_connection.is_away = Some(true);
        } else {
            clients_data.lock().unwrap().insert(
                handler
                    .client_connection
                    .nickname
                    .as_ref()
                    .unwrap()
                    .to_string(),
                None,
            );
            handler.client_connection.is_away = Some(true);
            handler.client_connection.is_away = Some(false);
        }
        return true;
    }
}
