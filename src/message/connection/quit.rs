use crate::client::Client;
use crate::logger::Logger;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::utils::constants::CRLF;
use std::collections::HashMap;
use std::io::{ErrorKind, Write};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

/// This struct models a quit operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `quit`: the message to end a client session.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct QuitMessage {
    pub command: Command,
    pub quit: Option<String>,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for Quit Message.  
impl Message for QuitMessage {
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
        params.is_empty()
    }
}

impl QuitMessage {
    pub fn send_message(
        sender: &Option<String>,
        quit: String,
        clients: &HashMap<String, Client>,
        logger: &mut Logger,
    ) {
        clients.iter().for_each(|(_nick, client)| {
            if let (Some(sender), Some(mut socket)) = (sender, client.socket.as_ref()) {
                let res = Self::create_response(sender, &quit);
                match socket.write_all(res.as_bytes()) {
                    Ok(_) => (),
                    Err(e) => {
                        if e.kind() == ErrorKind::BrokenPipe {
                            logger.warn_log("QUIT", sender, &e.to_string());
                        } else {
                            logger.error_log("QUIT", sender, &e.to_string());
                            panic!("Error occurred: {}", e);
                        }
                    }
                }
            } else {
                logger.error_log(
                    "QUIT",
                    sender.as_ref().unwrap(),
                    "Error sending quit message",
                );
            }
        });
    }

    fn create_response(sender: &str, quit: &str) -> String {
        let mut res = format!("QUIT {} {}", sender, quit);
        res.push_str(CRLF);
        res
    }

    /// This function is in charge of processing the quit message with returning a response.  
    pub fn handle_quitmsg(
        data: &QuitMessage,
        logger: &mut Logger,
        nickname: Option<String>,
        server: &Arc<Mutex<Server>>,
        nick_to_log: &str,
    ) -> bool {
        let nick = if data.is_broadcast {
            &data.broadcast_sender
        } else {
            &nickname
        };
        let server = server.lock().unwrap();
        let mut clients = server.registered_clients.lock().unwrap();
        if !data.is_broadcast {
            if let Some(quit_msg) = &data.quit {
                if quit_msg.is_empty() {
                    Self::send_message(nick, "user disconnected".to_string(), &clients, logger);
                } else {
                    Self::send_message(nick, quit_msg.to_string(), &clients, logger);
                }
            } else {
                Self::send_message(nick, "user disconnected".to_string(), &clients, logger);
            }
        }
        if let Some(nick) = &nick {
            Self::broadcast_message(data, &server, nick);
            clients.remove(nick);
        }
        logger.info_log("QUIT", nick_to_log, "QUIT_OK");
        true
    }

    fn broadcast_message(data: &QuitMessage, server: &Server, client_nick: &str) {
        if !Self::should_broadcast(data, server) {
            return;
        }
        let msg = Self::build_msg_to_broadcast(data, client_nick);
        Self::send_signal_to_server(msg, &server.sender, client_nick);
    }

    fn should_broadcast(data: &QuitMessage, server: &Server) -> bool {
        !data.is_broadcast || server.is_root
    }

    fn build_msg_to_broadcast(data: &QuitMessage, client_nick: &str) -> String {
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
mod quit_tests {
    use crate::parser::command::Command;

    use super::QuitMessage;

    #[test]
    fn test_build_msg_to_broadcast() {
        let nick = "mbappe";
        let data: QuitMessage = QuitMessage {
            command: Command::Quit,
            quit: Some("I've lost the final cup".to_owned()),
            is_broadcast: true,
            broadcast_sender: Some("mbappe".to_owned()),
            params: ["I've lost the final cup".to_owned()].to_vec(),
        };

        let message = QuitMessage::build_msg_to_broadcast(&data, nick);

        assert_eq!(message, ":mbappe QUIT I've lost the final cup")
    }

    #[test]
    fn test_create_response() {
        let nick = "mbappe";
        let message = QuitMessage::create_response(nick, "I've lost the final cup");

        assert_eq!(message, "QUIT mbappe I've lost the final cup\r\n")
    }
}
