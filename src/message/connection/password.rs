use crate::client_handler::handler_client::ClientHandler;
use crate::{
    message::Message,
    parser::{self, command::Command},
};
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct PasswordMessage {
    pub command: Command,
    pub password: String,
    pub params: Vec<String>,
}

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
    //pub fn process_password(
    //    data: &mut Vec<String>,
    //    stream: &mut dyn Write,
    //    client: &mut Client,
    //    message: &PasswordMessage,
    //) {
    //    if data.len() != 1 {
    //        println!("ERR_NEEDMOREPARAMS");
    //        return;
    //    };
    //
    //    let pass = data.pop().unwrap();
    //    client.password = Some(pass);
    //
    //    if message.write_to(stream).is_ok() {
    //        println!("ALL OK!");
    //    }
    //}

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
