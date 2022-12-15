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

/// This struct models server message in our server.  
/// `command`: a command representing the action to be performed.  
/// `from_port`: Port of server which broadcast comes from.  
/// `sender_nick`: nick of user who broacasted the message  
/// `message_command`: type of message that the user sent  
/// `message_params`: params of the sent message  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct BroadcastMessage {
    pub command: Command,
    pub from_port: String,
    pub sender_nick: String,
    pub message_command: String,
    pub message_params: String,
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
        data: BroadcastMessage,
    ) -> Result<(), Error> {
        Self::validate_is_root(is_root)?;
        Self::send_signal_to_server(server_sender, port, data)?;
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
        _port: &str,
        msg_to_broadcast: BroadcastMessage,
    ) -> Result<(), Error> {
        if let Ok(sender) = sender.lock() {
            let server_msg = Self::get_message_to_broadcast(msg_to_broadcast);
            let signal = Signal::ServerBroadcast(server_msg);
            Self::send_signal(sender, signal)?;
            return Ok(());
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

    /// Builds message to be broacasted
    fn get_message_to_broadcast(data: BroadcastMessage) -> String {
        println!("DATA GET MESSAGE TO BROADCAST: {:?}", data);
        // FIXME: remove BROADCAST flag
        let msg = format!(
            "{} BROADCAST {} {} {}",
            data.message_command, data.sender_nick, data.from_port, data.message_params
        );
        println!("MESSAGE TO BROADCAST AT ROOT: {}", msg);
        msg
    }
}

#[cfg(test)]
mod server_msg_tests {
    use super::BroadcastMessage;
    use crate::parser::command::Command::BroadcastCommand;

    #[test]
    fn test_get_msg_to_broadcast() {
        let broadcast_msg = BroadcastMessage {
            params: vec![],
            sender_nick: "".to_string(),
            command: BroadcastCommand,
            message_command: "NOTICE".to_string(),
            from_port: "8081".to_string(),
            message_params: "test_user Hello World!".to_string(),
        };

        // FIXME: remove BROADCAST flag
        let expected_msg = format!(
            "{} BROADCAST {} {} {}",
            broadcast_msg.message_command,
            broadcast_msg.sender_nick,
            broadcast_msg.from_port,
            broadcast_msg.message_params
        );
        assert_eq!(
            expected_msg,
            BroadcastMessage::get_message_to_broadcast(broadcast_msg)
        );
    }
}
