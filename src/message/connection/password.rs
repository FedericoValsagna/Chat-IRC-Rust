use crate::client_handler::handler_client::ClientHandler;
use crate::{
    message::Message,
    parser::{self, command::Command},
};
use std::io::Write;

/// This struct models a password message in our server.  
/// `command`: a command representing the action to be performed.  
/// `password`: the password to be registred.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct PasswordMessage {
    pub command: Command,
    pub password: String,
    pub params: Vec<String>,
}

/// This is the common trait for Password Message.  
impl Message for PasswordMessage {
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
        let params_needed = 1;
        params.len() != params_needed
    }
}

impl PasswordMessage {
    /// This function is in charge of processing the password message with returning a response.  
    pub fn handle_passmsg(handler: &mut ClientHandler, data: PasswordMessage) -> Option<String> {
        if PasswordMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            handler
                .logger
                .error_log(&error, "Logged ERROR in pasword input".to_string());
            handler.send_response(error);
            return None;
        };

        if let Some(true) = handler.client_connection.is_registered {
            let error = ClientHandler::response_from("ERR_ALREADYREGISTRED");
            handler
                .logger
                .error_log(&error, "Logged ERROR in pasword input".to_string());
            handler.send_response(error);
            return None;
        };

        Some(data.password)
    }
}
