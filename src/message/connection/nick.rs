use crate::{
    errors::{
        error_res::{ERR_NICK_IN_USE, ERR_NONICKNAMEGIVEN, ERR_PASSNEEDEDFIRST},
        InternalServerError, MessageError, SystemError,
    },
    logger::Logger,
    message::Message,
    parser::{self, command::Command},
    server::Server,
    utils::constants::{RPL_LOGIN_OK, RPL_NICKOK},
};
use std::{
    io::Write,
    sync::{Arc, Mutex},
};

/// This struct models a nick message in our server.  
/// `command`: a command representing the action to be performed.  
/// `nickname`: the nickname to be registred.  
/// `hopcount`: number to indicate how far away a nick is from it's home server.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct NickMessage {
    pub command: Command,
    pub nickname: String,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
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
    pub fn execute_nickmsg(
        server: &Arc<Mutex<Server>>,
        logger: &mut Logger,
        data: &NickMessage,
        password: Option<String>,
    ) -> Result<(Option<String>, String), InternalServerError> {
        if !Self::valid_params(data) {
            logger.error_log(ERR_NONICKNAMEGIVEN);
            return Err(InternalServerError::MessageError(
                MessageError::ErrNonicknamegiven,
            ));
        }
        if password.is_none() && !data.is_broadcast {
            logger.error_log(ERR_PASSNEEDEDFIRST);
            return Err(InternalServerError::MessageError(
                MessageError::ErrPassneededfirst,
            ));
        }

        if let Ok(server) = server.try_lock() {
            if Self::is_nick_and_pass_valid(&server, &data.nickname, &password) {
                logger.info_log("User successfully logged in");
                return Ok((Some(data.nickname.to_owned()), RPL_LOGIN_OK.to_owned()));
            }
            if Self::is_nick_but_pass_invalid(&server, &data.nickname, &password) {
                logger.info_log("Nickname already in use");
                logger.error_log(ERR_NICK_IN_USE);
                Err(InternalServerError::MessageError(
                    MessageError::ErrNickAlreadyInUse,
                ))
            } else {
                Ok((Some(data.nickname.to_owned()), RPL_NICKOK.to_owned()))
            }
        } else {
            println!("Error locking server");
            Err(InternalServerError::SystemError(SystemError::ErrLock))
        }
    }

    fn valid_params(data: &NickMessage) -> bool {
        !NickMessage::validate_params_amount(data.params.to_owned())
    }

    fn is_nick_and_pass_valid(server: &Server, nick: &str, password: &Option<String>) -> bool {
        let registered_clients = server.registered_clients.lock().unwrap();
        let client = registered_clients.get(nick);

        password_matches_db(client, password)
    }

    fn is_nick_but_pass_invalid(server: &Server, nick: &str, password: &Option<String>) -> bool {
        let registered_clients = server.registered_clients.lock().unwrap();
        let client = registered_clients.get(nick);

        password_does_not_match_db(client, password)
    }
}

fn password_matches_db(client: Option<&crate::client::Client>, password: &Option<String>) -> bool {
    if let Some(c) = client {
        if let Some(input_pass) = password {
            if let Some(saved_pass) = c.password.clone() {
                return saved_pass == *input_pass;
            }
        }
    }
    false
}

fn password_does_not_match_db(
    client: Option<&crate::client::Client>,
    password: &Option<String>,
) -> bool {
    if let Some(c) = client {
        if let Some(input_pass) = password {
            if let Some(saved_pass) = c.password.clone() {
                return saved_pass != *input_pass;
            }
        }
    }
    false
}
#[cfg(test)]
mod nick_tests {
    use super::NickMessage;
    use crate::parser::command;

    #[test]
    fn test_valid_amount_of_params() {
        let nick_data: NickMessage = NickMessage {
            command: command::Command::Nick,
            nickname: "mickey_mouse".to_string(),
            hopcount: 0,
            is_broadcast: false,
            broadcast_sender: None,
            params: vec!["mickey_mouse".to_string(), 0.to_string()],
        };

        let are_params_valid = NickMessage::valid_params(&nick_data);

        assert!(are_params_valid)
    }

    #[test]
    fn test_invalid_amount_of_params() {
        let nick_data: NickMessage = NickMessage {
            command: command::Command::Nick,
            nickname: "mickey_mouse and something else".to_string(),
            hopcount: 0,
            params: vec![
                "mickey_mouse".to_string(),
                "and something else".to_string(),
                0.to_string(),
            ],
            is_broadcast: false,
            broadcast_sender: None,
        };

        let are_params_valid = NickMessage::valid_params(&nick_data);

        assert!(!are_params_valid)
    }
}
