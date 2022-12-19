use crate::client_handler::handler_client::ClientHandler;
use crate::errors::error::{already_registred, need_more_params, Error};
use crate::errors::error_res::{ERR_ALREADYREGISTRED, ERR_NEEDMOREPARAMS};
use crate::logger::Logger;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::{
    message::Message,
    parser::{self, command::Command},
};
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

/// This struct models a password message in our server.  
/// `command`: a command representing the action to be performed.  
/// `password`: the password to be registred.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct PasswordMessage {
    pub command: Command,
    pub password: String,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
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
    pub fn handle_passmsg(
        logger: &mut Logger,
        data: &PasswordMessage,
        is_registered: Option<bool>,
        server: &Arc<Mutex<Server>>,
    ) -> Result<String, Error> {
        if !Self::valid_params(&data) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            Self::log_need_more_params(logger, &error);
            need_more_params();
        }

        if !Self::valid_registration(is_registered) {
            let error = ClientHandler::response_from(ERR_ALREADYREGISTRED);
            Self::log_already_registred(logger, &error);
            already_registred();
        }

        // Self::broadcast_password(data, server);
        Ok(data.password.to_owned())
    }

    fn broadcast_password(data: &PasswordMessage, server: &Arc<Mutex<Server>>) {
        if let Ok(server) = server.lock() {
            if !data.is_broadcast || server.is_root {
                let msg = Self::build_msg_to_broadcast(data, &server.port);
                Self::send_signal_to_broadcast(&server.sender, msg);
            }
        }
    }

    fn send_signal_to_broadcast(sender: &Arc<Mutex<Sender<Signal>>>, msg: (String, String)) {
        if let Ok(sender) = sender.lock() {
            if sender.send(Signal::ServerBroadcast(msg)).is_err() {
                println!("Error while sending signal to broadcast at NICK message");
            }
        }
    }

    fn build_msg_to_broadcast(data: &PasswordMessage, port: &str) -> (String, String) {
        let msg = format!(":{} {} {}", "", data.command, data.params.join(" "));
        (port.to_owned(), msg)
    }

    fn valid_params(data: &PasswordMessage) -> bool {
        !PasswordMessage::validate_params_amount(data.params.to_owned())
    }

    fn valid_registration(is_registred: Option<bool>) -> bool {
        !matches!(is_registred, Some(true))
    }

    fn log_already_registred(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} in pasword input", ERR_ALREADYREGISTRED),
        );
    }

    fn log_need_more_params(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} in pasword input", ERR_NEEDMOREPARAMS),
        );
    }
}

#[cfg(test)]
mod password_tests {
    use crate::parser::command;

    use super::PasswordMessage;

    #[test]
    fn test_valid_amount_of_params() {
        let password_data: PasswordMessage = PasswordMessage {
            command: command::Command::Pass,
            password: "secret_password".to_string(),
            params: vec!["secret_password".to_string()],
            is_broadcast: false,
            broadcast_sender: None,
        };

        let are_params_valid = PasswordMessage::valid_params(&password_data);

        assert!(are_params_valid)
    }

    #[test]
    fn test_invalid_amount_of_params() {
        let password_data: PasswordMessage = PasswordMessage {
            command: command::Command::Pass,
            password: "secret_password and_something_else".to_string(),
            params: vec![
                "secret_password".to_string(),
                "and_something_else".to_string(),
            ],
            is_broadcast: false,
            broadcast_sender: None,
        };

        let are_params_valid = PasswordMessage::valid_params(&password_data);

        assert!(!are_params_valid)
    }

    #[test]
    fn test_valid_registration() {
        let is_registred_user = Some(true);

        let are_params_valid = PasswordMessage::valid_registration(is_registred_user);

        assert!(!are_params_valid)
    }
}
