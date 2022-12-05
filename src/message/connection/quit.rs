use crate::client_handler::client::ClientMap;
use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::utils::constants::CRLF;
use std::io::Write;
use std::{collections::HashMap, net::TcpStream};

/// This struct models a quit operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `quit`: the message to end a client session.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct QuitMessage {
    pub command: Command,
    pub quit: Option<String>,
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
        clients: &HashMap<String, TcpStream>,
    ) {
        clients.iter().for_each(|(_nick, mut stream)| {
            if let Some(sender) = sender {
                let res = Self::create_response(sender, &quit);
                stream.write_all(res.as_bytes()).unwrap();
            } else {
                println!("error sending quit message");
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
        clients: &ClientMap,
        handler: &mut ClientHandler,
        data: QuitMessage,
    ) -> bool {
        let mut clients = clients.lock().unwrap();
        if let Some(quit_msg) = data.quit {
            println!("OK");
            Self::send_message(&handler.client_connection.nickname, quit_msg, &clients);
        } else {
            Self::send_message(
                &handler.client_connection.nickname,
                "user disconnected".to_string(),
                &clients,
            );
        }
        handler.client_connection.socket = None;
        if let Some(nick) = &handler.client_connection.nickname {
            clients.remove(nick);
        }
        handler
            .logger
            .info_log("Logged INFO for quit input".to_string());
        handler.db.stop();
        handler.logger.stop();
        true
    }
}
