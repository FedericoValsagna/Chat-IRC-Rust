use crate::{
    errors::error::{self, Error},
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
#[derive(PartialEq, Eq, Debug)]
pub struct ServerMsg {
    pub command: Command,
    pub server_port: String,
    pub hop_count: String,
    pub name: String,
    pub params: Vec<String>,
}

/// This is the common trait for Nicknames Message.  
impl Message for ServerMsg {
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

impl ServerMsg {
    pub fn handle_server(
        name: &str,
        port: &str,
        server: &Arc<Mutex<Sender<Signal>>>,
        is_oper: &Option<bool>,
    ) -> Result<(), Error> {
        // check if root
        Self::validate_is_oper(is_oper)?;
        if let Ok(server_sender) = server.lock() {
            Self::send_server_to_root(server_sender, port, name)?;
        }
        Ok(())
    }

    fn validate_is_oper(is_oper: &Option<bool>) -> Result<(), Error> {
        println!("ENTRE ACá");
        match is_oper {
            Some(is_oper) => {
                if *is_oper {
                    return Ok(());
                }
                println!("err 1");
                Err(error::no_oper_host())
            }
            None => {
                println!("err 2");
                Err(error::no_oper_host())
            }
        }
    }

    fn send_server_to_root(
        sender: MutexGuard<Sender<Signal>>,
        port: &str,
        name: &str,
    ) -> Result<(), Error> {
        let server_msg = format!("SERVER {} {}", port, name);
        let signal = Signal::DataToWrite(server_msg);
        if sender.send(signal).is_err() {
            return Err(error::server_msg_failed());
        }
        Ok(())
    }
}

#[cfg(test)]
mod server_msg_tests {}
