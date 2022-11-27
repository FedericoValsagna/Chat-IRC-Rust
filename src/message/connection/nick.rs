use crate::{
    message::Message,
    parser::{self, command::Command},
};
use std::io::Write;

use crate::client_handler::handler_client::{ClientHandler, ClientMap};

/// This struct models a nick message in our server.  
/// `command`: a command representing the action to be performed.  
/// `nickname`: the nickname to be registred.  
/// `hopcount`: number to indicate how far away a nick is from it's home server.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct NickMessage {
    pub command: Command,
    pub nickname: String,
    pub hopcount: i32,
    pub params: Vec<String>,
}

/// This is the common trait for Nick Message.  
impl Message for NickMessage {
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

impl NickMessage {
    /// This function is in charge of processing the nick message with returning a response.  
    pub fn handle_nickmsg(
        clients: &ClientMap,
        handler: &mut ClientHandler,
        data: NickMessage,
    ) -> bool {
        if NickMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NONICKNAMEGIVEN");
            handler
                .logger
                .error_log(&error, "Logged ERROR in nick input".to_string());
            handler.send_response(error);
            return false;
        };

        if let Some(_pass) = &handler.client_connection.password {
            let nick = data.nickname;
            handler.client_connection.nickname = Some(nick);
            let handle_nick = handler.client_connection.nickname.to_owned();
            if let Some(nick) = handle_nick {
                let socket = handler.stream.try_clone().unwrap();
                let mut clients = clients.lock().unwrap();
                clients.insert(nick, socket);
                handler
                    .logger
                    .info_log("Logged INFO for nick input".to_string());
            }
            true
        } else {
            let error = ClientHandler::response_from("ERR_PASSNEEDEDFIRST");
            handler
                .logger
                .error_log(&error, "Logged ERROR for nick input".to_string());
            handler.send_response(error);
            false
        }
    }
}
