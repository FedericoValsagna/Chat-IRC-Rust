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
        db: &DatabaseManager
    ) -> Result<Option<String>, InternalServerError> {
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
            if let Ok(sender) = db.sender.try_lock() {
                println!("Entre al lock");
                if Self::valid_nick_input(&data.nickname.clone(), &server.registered_clients) && Self::is_registered_user(data.nickname.clone(), password.unwrap(), &sender) {
                    logger.info_log("Logged INFO for nick input");
                    Ok(Some(data.nickname.to_owned()))
                } else {
                    logger.error_log(ERR_NICKCOLLISION);
                    Err(InternalServerError::MessageError(
                        MessageError::ErrNickcollision,
                    ))
                }
            } else {
                println!("Error locking db");
                Err(InternalServerError::SystemError(SystemError::ErrLock))
            }
        } else {
            println!("Error locking server");
            Err(InternalServerError::SystemError(SystemError::ErrLock))
        }
    }

    fn is_registered_user(nick: String, pass: String, db_sender: &MutexGuard<Sender<Signal>>) -> bool {
        let (sender, receiver) = mpsc::channel();
        if let Err(err) = db_sender.send(Signal::IsRegisteredUser(nick, pass, sender)) {
            println!("Error sending signal: {}", err)
        }
        if let Ok(is_registered) = receiver.recv() {
            return is_registered;
        }
        false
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
