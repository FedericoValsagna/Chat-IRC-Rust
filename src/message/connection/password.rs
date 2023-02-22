use crate::errors::error_res::{ERR_ALREADYREGISTRED, ERR_NEEDMOREPARAMS};
use crate::errors::{InternalServerError, MessageError};
use crate::logger::Logger;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::utils::constants::RPL_NO_NICK;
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
            logger.error_log("PASS", "No nick available yet", ERR_NEEDMOREPARAMS);
            return Err(InternalServerError::MessageError(
                MessageError::ErrNeedmoreparams,
            ));
        }

        if !Self::valid_registration(is_registered) {
            logger.error_log("PASS", RPL_NO_NICK, ERR_ALREADYREGISTRED);
            return Err(InternalServerError::MessageError(
                MessageError::ErrAlreadyregistred,
            ));
        }
        if server.is_root && data.is_broadcast {
            write_password_in_db(data, server);
        } else if data.is_broadcast {
            update_client_password(server, data);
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
            if let Err(err) = sender.send(Signal::WritePassword(
                nick.to_string(),
                data.password.clone(),
            )) {
                eprintln!("Error sending password to write to dbmanager: {err:?}");
            } else {
                broadcast_pass(nick, data, server);
            }
        }
    }
}

fn update_client_password(server: &MutexGuard<Server>, data: &PasswordMessage) {
    if let Ok(mut clients) = server.registered_clients.lock() {
        if let Some(broadcast_sender) = &data.broadcast_sender {
            if let Some(client) = clients.get_mut(broadcast_sender) {
                if let Some(client_password) = &client.password {
                    if client_password.is_empty() {
                        client.password = Some(data.password.to_owned());
                    }
                }
            }
        }
    }
}

fn broadcast_pass(sender_nick: &str, data: &PasswordMessage, server: &MutexGuard<Server>) {
    if !(data.is_broadcast || server.is_root) {
        return;
    }
    if let Ok(server_sender) = server.sender.lock() {
        let pass_msg = format!(":{} PASS {}", sender_nick, &data.password);
        let data_to_broadcast = (sender_nick.to_owned(), pass_msg);
        if server_sender
            .send(Signal::ServerBroadcast(data_to_broadcast))
            .is_err()
        {
            println!("Error sending pass broadcast signal from root");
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
