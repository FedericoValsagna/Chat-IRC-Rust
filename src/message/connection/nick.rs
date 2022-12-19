use crate::{
    client_handler::{client::ClientMap, registered_client::RegisteredClient},
    errors::error_res::{ERR_NICKCOLLISION, ERR_NONICKNAMEGIVEN, ERR_PASSNEEDEDFIRST},
    logger::Logger,
    message::Message,
    parser::{self, command::Command},
    server::Server,
    threads::signals::Signal,
};
use std::{
    collections::{hash_map::RandomState, HashMap},
    io::Write,
    net::TcpStream,
    sync::{mpsc::Sender, Arc, Mutex},
};

use crate::client_handler::handler_client::ClientHandler;

/// This struct models a nick message in our server.  
/// `command`: a command representing the action to be performed.  
/// `nickname`: the nickname to be registred.  
/// `hopcount`: number to indicate how far away a nick is from it's home server.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct NickMessage {
    pub command: Command,
    pub nickname: String,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub hopcount: i32,
    pub params: Vec<String>,
}

/// This is the common trait for Nick Message.  
impl Message for NickMessage {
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

impl NickMessage {
    /// This function is in charge of processing the nick message with returning a response.  
    pub fn handle_nickmsg(
        clients: &ClientMap,
        logger: &mut Logger,
        data: &NickMessage,
        password: Option<String>,
        stream: TcpStream,
        clients_db_info: &Arc<Mutex<HashMap<String, RegisteredClient, RandomState>>>,
        server: &Arc<Mutex<Server>>,
    ) -> Result<Option<String>, String> {
        if !Self::valid_params(&data) {
            let error = ClientHandler::response_from(ERR_NONICKNAMEGIVEN);
            Self::log_no_nickname_given(logger, &error);
            return Err(error);
        }
        if !Self::was_pass_input_first(
            &data.nickname,
            password,
            clients,
            stream.try_clone().unwrap(),
        ) && !data.is_broadcast
        {
            let error = ClientHandler::response_from(ERR_PASSNEEDEDFIRST);
            Self::log_pass_needed_first(logger, &error);
            return Err(error);
        }
        if Self::valid_nick_input(&data.nickname, clients, clients_db_info) {
            Self::log_saved_nick(logger);
            // Self::broadcast_nick(&data, server);
            Ok(Some(data.nickname.to_owned()))
        } else {
            let error = ClientHandler::response_from(ERR_NICKCOLLISION);
            Self::log_nick_collision(logger, &error);
            Err(error)
        }
    }

    fn valid_params(data: &NickMessage) -> bool {
        !NickMessage::validate_params_amount(data.params.to_owned())
    }

    fn valid_nick_input<R: Write>(
        nick: &String,
        clients: &Arc<Mutex<HashMap<String, R>>>,
        clients_db_info: &Arc<Mutex<HashMap<String, RegisteredClient, RandomState>>>,
    ) -> bool {
        if clients_db_info.lock().unwrap().contains_key(nick) {
            clients.lock().unwrap().remove(nick);
            return false;
        }
        true
    }

    fn broadcast_nick(data: &NickMessage, server: &Arc<Mutex<Server>>) {
        if let Ok(server) = server.lock() {
            if !data.is_broadcast || server.is_root {
                let msg = Self::build_msg_to_broadcast(data);
                Self::send_signal_to_broadcast(&server.sender, msg);
            }
        }
    }

    fn send_signal_to_broadcast(sender: &Arc<Mutex<Sender<Signal>>>, msg: (String, String)) {
        if let Ok(sender) = sender.lock() {
            if sender.send(Signal::ServerBroadcast(msg)).is_err() {
                println!("Error while sending signal to broadcast at NICK message");
            }
        }
    }

    fn build_msg_to_broadcast(data: &NickMessage) -> (String, String) {
        let msg = format!(
            ":{} {} {}",
            data.nickname,
            data.command,
            data.params.join(" ")
        );
        (data.nickname.to_owned(), msg)
    }

    fn was_pass_input_first<R: Write>(
        nick: &String,
        password: Option<String>,
        clients: &Arc<Mutex<HashMap<String, R>>>,
        stream: R,
    ) -> bool {
        if let Some(_pass) = password {
            let mut clients = clients.lock().unwrap();
            clients.insert(nick.to_string(), stream);
            println!("Nick invalido");
            return true;
        }
        println!("Nick invalido");
        false
    }

    fn log_nick_collision(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} in pasword input", ERR_NICKCOLLISION),
        );
    }

    fn log_saved_nick(logger: &mut Logger) {
        logger.info_log("Logged INFO for nick input".to_string());
    }

    fn log_pass_needed_first(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} in pasword input", ERR_PASSNEEDEDFIRST),
        );
    }

    fn log_no_nickname_given(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} in pasword input", ERR_NONICKNAMEGIVEN),
        );
    }
}
#[cfg(test)]
mod nick_tests {

    use crate::{
        mocks::{ClientMapMock, MockTcpStream},
        parser::command,
    };

    use super::NickMessage;

    #[test]
    fn test_valid_amount_of_params() {
        let nick_data: NickMessage = NickMessage {
            command: command::Command::Nick,
            nickname: "mickey_mouse".to_string(),
            hopcount: 0,
            is_broadcast: false,
            broadcast_sender: None,
            params: vec!["mickey_mouse".to_string(), 0.to_string()],
        };

        let are_params_valid = NickMessage::valid_params(&nick_data);

        assert!(are_params_valid)
    }

    #[test]
    fn test_invalid_amount_of_params() {
        let nick_data: NickMessage = NickMessage {
            command: command::Command::Nick,
            nickname: "mickey_mouse and something else".to_string(),
            hopcount: 0,
            params: vec![
                "mickey_mouse".to_string(),
                "and something else".to_string(),
                0.to_string(),
            ],
            is_broadcast: false,
            broadcast_sender: None,
        };

        let are_params_valid = NickMessage::valid_params(&nick_data);

        assert!(!are_params_valid)
    }

    #[test]
    fn test_password_input_needed_first() {
        let map = ClientMapMock::new();
        let stream = MockTcpStream::new();

        let is_valid_nick = NickMessage::was_pass_input_first(
            &"mickey_mouse".to_string(),
            None,
            &map.clients,
            stream,
        );

        assert!(!is_valid_nick)
    }

    #[test]
    fn test_nick_processed() {
        let map = ClientMapMock::new();
        let stream = MockTcpStream::new();

        let is_valid_nick = NickMessage::was_pass_input_first(
            &"mickey_mouse".to_string(),
            Some("secret_pass".to_string()),
            &map.clients,
            stream,
        );

        let is_nick_added = map.clients.lock().unwrap().contains_key("mickey_mouse");

        assert!(is_valid_nick);
        assert!(is_nick_added);
    }
}
