use crate::errors::error_res::{ERR_ALREADYREGISTRED, ERR_NEEDMOREPARAMS};
use crate::errors::{InternalServerError, MessageError};
use crate::logger::Logger;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::{
    message::Message,
    parser::{self, command::Command},
};
use std::io::Write;
use std::sync::MutexGuard;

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
    pub fn execute_passmsg(
        logger: &mut Logger,
        data: &PasswordMessage,
        is_registered: Option<bool>,
        server: &MutexGuard<Server>,
    ) -> Result<String, InternalServerError> {
        if !Self::valid_params(data) && !data.is_broadcast {
            logger.error_log(ERR_NEEDMOREPARAMS);
            return Err(InternalServerError::MessageError(
                MessageError::ErrNeedmoreparams,
            ));
        }

        if !Self::valid_registration(is_registered) {
            logger.error_log(ERR_ALREADYREGISTRED);
            return Err(InternalServerError::MessageError(
                MessageError::ErrAlreadyregistred,
            ));
        }
        if server.is_root && data.is_broadcast {
            write_password_in_db(data, server);
        }

        if data.is_broadcast {
            println!("Entre al broadcaste de PASS");
            println!("BROADCAST SENDER ES: {:?}", data.broadcast_sender);
            let mut clients = server.registered_clients.lock().unwrap();
            let client = clients.get_mut(data.broadcast_sender.as_ref().unwrap()).unwrap();
            client.password = Some(data.password.to_owned());
            println!("CLIENT POST UPDATE IS: {:?}", client)
        }

        Ok(data.password.to_owned())
    }

    fn valid_params(data: &PasswordMessage) -> bool {
        !PasswordMessage::validate_params_amount(data.params.to_owned())
    }

    fn valid_registration(is_registred: Option<bool>) -> bool {
        !matches!(is_registred, Some(true))
    }
}

fn write_password_in_db(data: &PasswordMessage, server: &MutexGuard<Server>) {
    let nick = data.broadcast_sender.as_ref().unwrap();
    if let Some(db) = &server.database {
        if let Ok(sender) = db.sender.lock() {
            println!("DATA TO WRITE AT ROOT: {:?}", data.password.clone());
            if let Err(err) = sender.send(Signal::WritePassword(
                nick.to_string(),
                data.password.clone(),
                server.connected_servers.clone()
            )) {
                eprintln!("Error sending data to dbmanager: {err:?}");
            }
        }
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
