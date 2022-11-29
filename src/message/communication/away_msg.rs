use crate::client_handler::handler_client::{ClientHandler, ClientMessageStatus};
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use std::io::Write;

/// This struct models an away operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `message`: the automatic reply message shown to the sender.  
/// `params`: the params of the given message  
#[derive(PartialEq, Eq, Debug)]
pub struct AwayMessage {
    pub command: Command,
    pub message: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for Away Message.  
impl Message for AwayMessage {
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

impl AwayMessage {
    /// This function is in charge of processing the away message returning a response.
    pub fn handle_awaymsg(
        handler: &mut ClientHandler,
        data: AwayMessage,
        clients_data: &ClientMessageStatus,
    ) -> bool {
        if Self::valid_away_status(
            data,
            clients_data,
            handler
                .client_connection
                .nickname
                .as_ref()
                .unwrap()
                .to_string(),
        ) {
            handler.client_connection.is_away = Some(true);
            return true;
        } else {
            handler.client_connection.is_away = Some(false);
            return false;
        }
    }

    fn valid_away_status(
        data: AwayMessage,
        clients_data: &ClientMessageStatus,
        nick_receiver: String,
    ) -> bool {
        if let Some(msg) = data.message {
            clients_data
                .lock()
                .unwrap()
                .insert(nick_receiver, Some(msg));
            return true;
        } else {
            clients_data.lock().unwrap().insert(nick_receiver, None);
            return false;
        }
    }
}

#[cfg(test)]
mod away_tests {
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };

    use crate::parser::command;

    use super::AwayMessage;

    #[test]
    fn test_flagged_away_status() {
        let status_data: AwayMessage = AwayMessage {
            command: command::Command::Away,
            message: Some("vacaciones!".to_string()),
            params: vec!["vacaciones".to_string()],
        };

        let clients_data = Arc::new(Mutex::new(HashMap::new()));

        let is_away =
            AwayMessage::valid_away_status(status_data, &clients_data, "mickey_mouse".to_string());

        let is_nick_added = clients_data.lock().unwrap().contains_key("mickey_mouse");

        assert_eq!(is_away, true);
        assert_eq!(is_nick_added, true);
    }

    #[test]
    fn test_unflagged_away_status() {
        let status_data: AwayMessage = AwayMessage {
            command: command::Command::Away,
            message: None,
            params: vec![],
        };

        let clients_data = Arc::new(Mutex::new(HashMap::new()));

        let is_away =
            AwayMessage::valid_away_status(status_data, &clients_data, "mickey_mouse".to_string());

        let is_nick_added = clients_data.lock().unwrap().contains_key("mickey_mouse");

        assert_eq!(is_away, false);
        assert_eq!(is_nick_added, true);
    }
}
