use crate::{
    errors::{InternalServerError, MessageError, ServerError},
    message::Message,
    parser::{self, command::Command},
    threads::signals::Signal,
};
use std::{
    io::Write,
    sync::{mpsc::Sender, Arc, Mutex, MutexGuard},
};

/// This struct models nicknames message in our server.  
/// `command`: a command representing the action to be performed.  
/// `params`: the params of the given message.  
/// `server_port`: port of server  
/// `comment`: comment used to notify other servers of quiting reason  
#[derive(PartialEq, Eq, Debug)]
pub struct ServerQuitMessage {
    pub command: Command,
    pub server_port: String,
    pub comment: String,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for Nicknames Message.  
impl Message for ServerQuitMessage {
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
        !params.is_empty()
    }
}

impl ServerQuitMessage {
    /// Handles quit message
    pub fn execute_squit(
        data: &ServerQuitMessage,
        server: &Arc<Mutex<Sender<Signal>>>,
        is_oper: Option<bool>,
        is_root: bool,
    ) -> Result<(), InternalServerError> {
        Self::validate_operator_or_root(is_oper, is_root).unwrap();
        let sender = server.lock().unwrap();
        Self::send_quit_signal(sender, &data.server_port, &data.comment).unwrap();
        Ok(())
    }

    /// Returns Ok if client is operator or if server is root
    fn validate_operator_or_root(
        oper: Option<bool>,
        is_root: bool,
    ) -> Result<(), InternalServerError> {
        if let Some(is_oper) = oper {
            if is_oper || is_root {
                return Ok(());
            }
            Err(InternalServerError::MessageError(
                MessageError::ErrNooperhost,
            ))
        } else {
            Err(InternalServerError::MessageError(
                MessageError::ErrNooperhost,
            ))
        }
    }

    /// Sends server quit signal to connected server
    fn send_quit_signal(
        sender: MutexGuard<Sender<Signal>>,
        port: &str,
        comment: &str,
    ) -> Result<(), InternalServerError> {
        let msg = format!("SQUIT {} {}", port, comment);
        if sender.send(Signal::ServerQuitSignal(msg)).is_err() {
            return Err(InternalServerError::ServerError(
                ServerError::ErrServermsgfailed,
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod server_quit_tests {
    use crate::errors::{InternalServerError, MessageError};

    use super::ServerQuitMessage;

    #[test]
    fn test_validate_operator_or_root() {
        let oper = Some(false);
        let is_root = false;
        let is_valid = ServerQuitMessage::validate_operator_or_root(oper, is_root);

        assert_eq!(
            is_valid,
            Err(InternalServerError::MessageError(
                MessageError::ErrNooperhost,
            ))
        )
    }
}
