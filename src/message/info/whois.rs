use crate::client_handler::handler_client::ClientHandler;
use crate::client_handler::registered_client::RegisteredClient;
use crate::errors::error_res::{ERR_NONICKNAMEGIVEN, ERR_NOSUCHNICK};
use crate::logger::Logger;
use crate::{
    message::Message,
    parser::{self, command::Command},
};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

/// This struct models whois query message in our server.  
/// `command`: a command representing the action to be performed.
/// `server`: the server from which the information will be extracted.
/// `nickmasks`: the representation of the masks of the nickname.
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct WhoIsQueryMessage {
    pub command: Command,
    pub server: Option<String>,
    pub nickmasks: Option<Vec<String>>,
    pub params: Vec<String>,
}

/// This is the common trait for WhoIs Message.  
impl Message for WhoIsQueryMessage {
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

impl WhoIsQueryMessage {
    /// This function is in charge of retrieving user information from the db.  
    pub fn get_info_from(
        nicks: Vec<String>,
        registered_clients: Arc<Mutex<HashMap<String, RegisteredClient>>>,
    ) -> Option<Vec<RegisteredClient>> {
        // let (sender, receiver) = mpsc::channel();
        // if let Err(err) = db_sender.send(Signal::GetClientData((nicks, sender))) {
        //     println!("Error when requesting data from database {:?}", err);
        // }
        // if let Ok(result) = receiver.recv() {
        //     if result.is_empty() {
        //         return None;
        //     }
        //     Some(result)
        // } else {
        //     None
        // }
        let registered_clients = registered_clients.lock().unwrap();
        let mut clients: Vec<RegisteredClient> = vec![];
        for nick in nicks {
            if let Some(client) = registered_clients.get(&nick) {
                clients.push(client.to_owned());
            }
        }
        if clients.is_empty() {
            return None;
        }
        Some(clients)
    }

    /// This function is in charge of building the response to be returned.  
    pub fn build_client_response_from(data: Vec<RegisteredClient>) -> String {
        let reply = "RPL_WHOISUSER";

        let users_info: Vec<String> = data
            .iter()
            .map(RegisteredClient::client_data_as_str)
            .collect();
        let whois_info = users_info.join(";");
        format!("{reply} {whois_info}")
    }

    /// This function is in charge of processing the whois message.  
    pub fn handle_whoismsg(
        data: WhoIsQueryMessage,
        logger: &mut Logger,
        stream: &mut TcpStream,
        registered_clients: Arc<Mutex<HashMap<String, RegisteredClient>>>,
    ) -> bool {
        if WhoIsQueryMessage::validate_params_amount(data.params) {
            let res = ClientHandler::response_from(ERR_NONICKNAMEGIVEN);
            if let Err(e) = stream.write_all(res.as_bytes()) {
                Self::log_no_nickname_given(logger, e);
                return false;
            }
        }
        // TODO: add ERR_NOSUCHSERVER
        if let Some(nicks) = data.nickmasks {
            if let Some(res) = WhoIsQueryMessage::get_info_from(nicks, registered_clients) {
                let client_data = WhoIsQueryMessage::build_client_response_from(res);
                let res = ClientHandler::response_from(&client_data);
                if let Err(e) = stream.write_all(res.as_bytes()) {
                    Self::log_error_in_stream(logger, e);
                    return false;
                }
            } else {
                let res = ClientHandler::response_from(ERR_NOSUCHNICK);
                if let Err(e) = stream.write_all(res.as_bytes()) {
                    Self::log_no_such_nick(logger, e);
                    return false;
                }
            };
        }
        true
    }

    fn log_no_such_nick(logger: &mut Logger, e: std::io::Error) {
        logger.error_log(
            &e.to_string(),
            format!("Logged {} for whois input", ERR_NOSUCHNICK),
        );
    }

    fn log_error_in_stream(logger: &mut Logger, e: std::io::Error) {
        logger.error_log(&e.to_string(), "Logged ERROR for whois input".to_string());
    }

    fn log_no_nickname_given(logger: &mut Logger, e: std::io::Error) {
        logger.error_log(
            &e.to_string(),
            format!("Logged {} for whois input", ERR_NONICKNAMEGIVEN),
        );
    }
}

#[cfg(test)]
mod who_is_tests {

    use crate::{client_handler::registered_client::RegisteredClient, message::Message};

    use super::WhoIsQueryMessage;

    #[test]
    fn test_valid_amount_of_params() {
        let is_valid = WhoIsQueryMessage::validate_params_amount(vec!["".to_string()]);

        assert!(!is_valid)
    }

    #[test]
    fn test_client_response() {
        let c = RegisteredClient {
            nickname: "mickey".to_string(),
            hostname: "127.0.01".to_string(),
            username: "mickey_mouse".to_string(),
            realname: "john_doe".to_string(),
            server: "server01".to_string(),
            password: "secret_pass".to_string(),
            is_registered: true,
            is_operator: true,
        };

        let r = WhoIsQueryMessage::build_client_response_from(vec![c]);

        assert_eq!(r, "RPL_WHOISUSER NICK: mickey,REALNAME: john_doe")
    }
}
