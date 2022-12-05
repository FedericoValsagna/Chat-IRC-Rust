use crate::{
    message::Message,
    parser::{self, command::Command}, threads::signals::Signal, errors::error::Error, utils::constants::{ERR_NOOPERHOST, ERR_SERVERMSGFAILED},
};
use std::{io::Write, sync::{Arc, Mutex, mpsc::Sender, MutexGuard}};

/// This struct models nicknames message in our server.  
/// `command`: a command representing the action to be performed.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct ServerQuitMessage {
    pub command: Command,
    pub server_port: String,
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
    pub fn handle_squit(data: ServerQuitMessage, server: &Arc<Mutex<Sender<Signal>>>, is_oper: Option<bool>) -> Result<(), Error> {
        Self::validate_operator(is_oper)?;
        let sender = server.lock().unwrap();
        Self::send_signal_to_server(sender, &data.server_port)?;
        Ok(())
    }
    
    fn validate_operator(oper: Option<bool>) -> Result<(), Error> {
        if let Some(is_oper) = oper {
            if is_oper {
                return Ok(());
            }
            Err(Error {
                name: ERR_NOOPERHOST.to_owned(),
                message: "Client is not operator".to_string()
            })
        } else {
            Err(Error {
                name: ERR_NOOPERHOST.to_owned(),
                message: "Client is not operator".to_string()
            })
        }
    }

    fn send_signal_to_server(sender: MutexGuard<Sender<Signal>>, port: &str) -> Result<(), Error> {
        let msg = format!("SQUIT {}", port);
        if let Err(error) = sender.send(Signal::DataToWrite(msg)) {
            let message = format!("Failed to send data to root server channel: {}", error);
            return Err(Error {
                name: ERR_SERVERMSGFAILED.to_string(),
                message
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod server_quit_tests {
}
