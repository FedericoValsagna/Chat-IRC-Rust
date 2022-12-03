use crate::{
    message::Message,
    parser::{self, command::Command}, utils::constants::{ERR_NONICKNAMEGIVEN, ERR_PASSNEEDEDFIRST},
};
use std::{
    collections::HashMap,
    io::Write,
    sync::{Arc, Mutex},
};

use crate::client_handler::handler_client::{ClientHandler, ClientMap};

/// This struct models a nick message in our server.  
/// `command`: a command representing the action to be performed.  
/// `nickname`: the nickname to be registred.  
/// `hopcount`: number to indicate how far away a nick is from it's home server.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct NickMessage {
    pub command: Command,
    pub nickname: String,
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
        handler: &mut ClientHandler,
        data: NickMessage,
    ) -> bool {
        if !Self::valid_params(&data) {
            let error = ClientHandler::response_from(ERR_NONICKNAMEGIVEN);
            handler
                .logger
                .error_log(&error, format!("Logged {} in pasword input", ERR_NONICKNAMEGIVEN));
            handler.send_response(error);
            return false;
        }
        if Self::valid_nick_input(
            &data.nickname,
            handler.client_connection.password.to_owned(),
            clients,
            handler.stream.try_clone().unwrap(),
        ) {
            handler.client_connection.nickname = Some(data.nickname);
            handler
                .logger
                .info_log("Logged INFO for nick input".to_string());
            return true;
        } else {
            let error = ClientHandler::response_from(ERR_PASSNEEDEDFIRST);
            handler
                .logger
                .error_log(&error, format!("Logged {} in pasword input", ERR_PASSNEEDEDFIRST));
            handler.send_response(error);
            return false;
        }
    }

    fn valid_params(data: &NickMessage) -> bool {
        if NickMessage::validate_params_amount(data.params.to_owned()) {
            return false;
        };
        return true;
    }

    fn valid_nick_input<R: Write>(
        nick: &String,
        password: Option<String>,
        clients: &Arc<Mutex<HashMap<String, R>>>,
        stream: R,
    ) -> bool {
        if let Some(_pass) = password {
            let mut clients = clients.lock().unwrap();
            clients.insert(nick.to_string(), stream);
            return true;
        }
        false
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
        };

        let are_params_valid = NickMessage::valid_params(&nick_data);

        assert!(!are_params_valid)
    }

    #[test]
    fn test_password_input_needed_first() {
        let map = ClientMapMock::new();
        let stream = MockTcpStream::new();

        let is_valid_nick =
            NickMessage::valid_nick_input(&"mickey_mouse".to_string(), None, &map.clients, stream);

        assert!(!is_valid_nick)
    }

    #[test]
    fn test_nick_processed() {
        let map = ClientMapMock::new();
        let stream = MockTcpStream::new();

        let is_valid_nick = NickMessage::valid_nick_input(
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
