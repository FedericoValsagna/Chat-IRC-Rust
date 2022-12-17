use crate::client_handler::client::ClientMap;
use crate::client_handler::handler_client::ClientHandler;
use crate::logger::Logger;
use crate::utils::constants::{RPL_ENDOFWHO, RPL_WHOREPLY};
use crate::{
    message::Message,
    parser::{self, command::Command},
};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

/// This struct models who query message in our server.  
/// `command`: a command representing the action to be performed.
/// `query`: query which returns a list of information.
/// `oper_flag`: a flag to know if the user has oper priviligies.
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct WhoQueryMessage {
    pub command: Command,
    pub query: String,
    pub oper_flag: bool,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for Who Message.  
impl Message for WhoQueryMessage {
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

impl WhoQueryMessage {
    /// This function is in charge of retrieving users from given query.  
    pub fn get_users_from_query<R: Write>(
        query: &str,
        clients: &Arc<Mutex<HashMap<String, R>>>,
    ) -> Vec<Option<String>> {
        let clients = clients.lock().unwrap();
        clients
            .iter()
            .map(|(nick, _)| {
                if !nick.contains(query) {
                    return None;
                }
                Some(nick.to_string())
            })
            .collect()
    }

    /// This function is in charge of building the response to be returned.  
    pub fn build_response(users: Vec<Option<String>>) -> String {
        let mut res = vec![];
        res.push(RPL_WHOREPLY);
        users.iter().for_each(|nick| {
            if let Some(nick) = nick {
                res.push(nick);
            }
        });
        let mut res = res.join(" ");
        res += " ";
        res += RPL_ENDOFWHO;
        res
    }

    /// This function is in charge of processing the who message.  
    pub fn handle_whomsg(
        clients: &ClientMap,
        data: WhoQueryMessage,
        logger: &mut Logger,
        stream: &mut TcpStream,
    ) -> bool {
        let users = WhoQueryMessage::get_users_from_query(&data.query, clients);
        let res = WhoQueryMessage::build_response(users);
        let res = ClientHandler::response_from(&res);
        if let Err(e) = stream.write_all(res.as_bytes()) {
            Self::log_error_in_stream(logger, e);
            return false;
        }
        true
    }

    fn log_error_in_stream(logger: &mut Logger, e: std::io::Error) {
        logger.error_log(&e.to_string(), "Logged ERROR for who input".to_string());
    }
}

#[cfg(test)]
mod who_tests {

    use crate::mocks::{ClientMapMock, MockTcpStream};

    use super::WhoQueryMessage;

    #[test]
    fn test_get_users_from_query() {
        let mut map = ClientMapMock::new();
        let stream = MockTcpStream::new();

        map.insert("mickey_mouse".to_string(), stream);

        let users = WhoQueryMessage::get_users_from_query("mickey_mouse", &map.clients);

        assert_eq!(users[0].as_ref().unwrap(), "mickey_mouse")
    }

    #[test]
    fn test_build_response() {
        let mut map = ClientMapMock::new();
        let stream = MockTcpStream::new();

        map.insert("mickey_mouse".to_string(), stream);

        let users = WhoQueryMessage::get_users_from_query("mickey_mouse", &map.clients);

        let response = WhoQueryMessage::build_response(users);

        assert_eq!(response, "RPL_WHOREPLY mickey_mouse RPL_ENDOFWHO")
    }
}
