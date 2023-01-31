use crate::client::ClientMap;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::server::Server;
use crate::threads::signals::Signal;
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

/// This struct models an away operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `message`: the automatic reply message shown to the sender.  
/// `params`: the params of the given message  
#[derive(PartialEq, Eq, Debug)]
pub struct AwayMessage {
    pub command: Command,
    pub message: Option<String>,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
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
        data: &AwayMessage,
        nickname: Option<String>,
        server: &Arc<Mutex<Server>>,
    ) -> Option<bool> {
        let nick = if data.is_broadcast {
            &data.broadcast_sender
        } else {
            &nickname
        };
        if let Ok(server) = server.lock() {
            if Self::valid_away_status(
                data,
                &server.registered_clients,
                nick.as_ref().unwrap().to_string(),
            ) {
                if let Some(nick) = nick {
                    Self::broadcast_message(data, &server, nick);
                }
                Some(true)
            } else {
                Some(false)
            }
        } else {
            Some(false)
        }
    }

    fn valid_away_status(data: &AwayMessage, clients: &ClientMap, nick_receiver: String) -> bool {
        let mut clients = clients.lock().unwrap();
        let client = clients.get_mut(&nick_receiver);
        if let Some(msg) = &data.message {
            if let Some(client) = client {
                client.is_away = true;
                client.away_msg = Some(msg.to_string());
                true
            } else {
                println!("Error obtaining client!");
                false
            }
        } else if let Some(client) = client {
            client.is_away = false;
            client.away_msg = None;
            false
        } else {
            println!("Error obtaining client!");
            false
        }
    }

    fn broadcast_message(data: &AwayMessage, server: &Server, client_nick: &str) {
        if !Self::should_broadcast(data, server) {
            return;
        }
        let msg = Self::build_msg_to_broadcast(data, client_nick);
        Self::send_signal_to_server(msg, &server.sender, client_nick);
    }

    fn should_broadcast(data: &AwayMessage, server: &Server) -> bool {
        !data.is_broadcast || server.is_root
    }

    fn build_msg_to_broadcast(data: &AwayMessage, client_nick: &str) -> String {
        format!(
            ":{} {} {}",
            client_nick,
            data.command,
            data.params.join(" ")
        )
    }

    fn send_signal_to_server(msg: String, sender: &Arc<Mutex<Sender<Signal>>>, nick: &str) {
        if let Ok(server_sender) = sender.lock() {
            if server_sender
                .send(Signal::ServerBroadcast((nick.to_owned(), msg)))
                .is_err()
            {
                println!("Error sending signal to server at join");
            }
        }
    }
}

#[cfg(test)]
mod away_tests {

    use crate::{
        mocks::{registered_clients_mock::ClientMock, ClientMapMock},
        parser::command,
    };

    use super::AwayMessage;

    #[test]
    fn test_flagged_away_status() {
        let status_data: AwayMessage = AwayMessage {
            command: command::Command::Away,
            message: Some("vacaciones!".to_string()),
            is_broadcast: false,
            broadcast_sender: None,
            params: vec!["vacaciones!".to_string()],
        };

        let mut clients_data = ClientMapMock::new();
        let client = ClientMock::mock_client();
        clients_data.insert("mickey_mouse".to_string(), client.clone());

        AwayMessage::valid_away_status(
            &status_data,
            &clients_data.clients,
            "mickey_mouse".to_string(),
        );

        let mut client_lock = clients_data.clients.lock().unwrap();
        let client = client_lock.get_mut(&"mickey_mouse".to_string());

        assert!(client.as_ref().unwrap().is_away);
        assert_eq!(client.unwrap().away_msg.as_ref().unwrap(), "vacaciones!");
    }

    #[test]
    fn test_unflagged_away_status() {
        let status_data: AwayMessage = AwayMessage {
            command: command::Command::Away,
            message: None,
            is_broadcast: false,
            broadcast_sender: None,
            params: vec![],
        };

        let mut clients_data = ClientMapMock::new();
        let client = ClientMock::mock_client();
        clients_data.insert("mickey_mouse".to_string(), client.clone());

        AwayMessage::valid_away_status(
            &status_data,
            &clients_data.clients,
            "mickey_mouse".to_string(),
        );

        let mut client_lock = clients_data.clients.lock().unwrap();
        let client = client_lock.get_mut(&"mickey_mouse".to_string());

        assert!(!client.as_ref().unwrap().is_away);
        assert!(client.unwrap().away_msg.is_none());
    }
}
