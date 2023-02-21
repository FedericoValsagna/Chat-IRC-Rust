use crate::{
    client::ClientMap,
    errors::{
        error_res::{ERR_NICKCOLLISION, ERR_NONICKNAMEGIVEN, ERR_PASSNEEDEDFIRST},
        InternalServerError, MessageError, SystemError,
    },
    logger::Logger,
    message::Message,
    parser::{self, command::Command},
    server::Server, threads::signals::Signal, db::dbmanager::DatabaseManager,
};
use std::{
    io::Write,
    sync::{Arc, Mutex, MutexGuard, mpsc::{Sender, self}},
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

        let p = password.unwrap().clone();

        if let Ok(server) = server.try_lock() {
                if Self::is_nick_and_pass_valid(&server, &data.nickname, &p) {
                    logger.info_log("User successfully logged in");
                    return Ok((Some(data.nickname.to_owned()), "RPL_LOGIN_OK".to_owned()));
                } 
                if Self::is_nick_but_pass_invalid(&server, &data.nickname, &p) {
                    logger.info_log("Nickname already in use");
                    logger.error_log(ERR_NICKCOLLISION);
                    // NicK ALREADY IN USE
                    Err(InternalServerError::MessageError(
                        MessageError::ErrNickcollision,
                    ))
                }
                else {
                    return Ok((Some(data.nickname.to_owned()), "RPL_NICKOK".to_owned()));
                }
            
        } else {
            println!("Error locking server");
            Err(InternalServerError::SystemError(SystemError::ErrLock))
        }
    }

    fn valid_params(data: &NickMessage) -> bool {
        !NickMessage::validate_params_amount(data.params.to_owned())
    }

    fn valid_nick_input(nick: &String, clients: &ClientMap) -> bool {
        if let Ok(mut clients) = clients.lock() {
            if clients.contains_key(nick) {
                clients.remove(nick);
                return false;
            }
        } else {
            return false;
        }
        true
    }

    fn is_nick_and_pass_valid(server: &Server, nick: &str, pass: &str) -> bool {
        let registered_clients = server.registered_clients.lock().unwrap();
        let client = registered_clients.get(nick);
        if client.is_none() {
            false
        } else {
            client.unwrap().password.as_ref().unwrap().to_owned() == pass
        }
    }

    fn is_nick_but_pass_invalid(server: &Server, nick: &str, pass: &str) -> bool {
        let registered_clients = server.registered_clients.lock().unwrap();
        let client = registered_clients.get(nick);
        if client.is_none() {
            false
        } else {
            client.unwrap().password.as_ref().unwrap().to_owned() != pass
        }
    }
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
