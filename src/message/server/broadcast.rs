use crate::{
    errors::error::{self, Error},
    message::Message,
    parser::{self, command::Command},
    threads::signals::Signal,
};
use std::{
    io::Write,
    sync::{mpsc::Sender, MutexGuard, Arc, Mutex},
};

/// This struct models server message in our server.  
/// `command`: a command representing the action to be performed.  
/// `params`: the params of the given message.  
/// `server_port`: port of server  
/// `hop_count`: how far away server is from root  
/// `name`: name of server  
#[derive(PartialEq, Eq, Debug)]
pub struct BroadcastMessage {
    pub command: Command,
    pub from_port: String,
    pub message: String,
    pub sender_nick: String,
    pub params: Vec<String>,
}

/// This is the common trait for Nicknames Message.  
impl Message for BroadcastMessage {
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

impl BroadcastMessage {
    /// Handles an incoming server message
    pub fn handle_server(
        port: &str,
        is_root: bool,
        server_sender: &Arc<Mutex<Sender<Signal>>>,
        msg_to_broadcast: &str,
    ) -> Result<(), Error> {
        Self::validate_is_root(is_root)?;
        Self::send_signal_to_server(server_sender, port, msg_to_broadcast)?;
        Ok(())
    }

    /// Returns Ok if client is operator or if server is root
    fn validate_is_root(is_root: bool) -> Result<(), Error> {
        if is_root {
            return Ok(());
        }
        Err(error::not_root())
    }

    /// Creates signal to be sent to server
    fn send_signal_to_server(
        sender: &Arc<Mutex<Sender<Signal>>>,
        port: &str,
        msg_to_broadcast: &str,
    ) -> Result<(), Error> {
        if let Ok(sender) = sender.lock() {
            let server_msg = format!("BROADCAST {} {}", port, msg_to_broadcast);
            let signal = Signal::ServerBroadcast(server_msg);
            Self::send_signal(sender, signal)?;
            return Ok(())
        }
        Err(error::lock_error())
    }

    /// Sends signal to receiver of connected server
    fn send_signal(sender: MutexGuard<Sender<Signal>>, signal: Signal) -> Result<(), Error> {
        if sender.send(signal).is_err() {
            return Err(error::server_msg_failed());
        }
        Ok(())
    }
}

#[cfg(test)]
mod server_msg_tests {}
