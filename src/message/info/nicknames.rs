use crate::client::Client;
use crate::client::{handler::ClientHandler, ClientMap};
use crate::logger::Logger;
use crate::utils::constants::{RPL_NICKNAMES, RPL_NO_NICK};
use crate::{
    message::Message,
    parser::{self, command::Command},
};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

/// This struct models nicknames message in our server.  
/// `command`: a command representing the action to be performed.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct NicknamesMessage {
    pub command: Command,
    pub params: Vec<String>,
}

/// This is the common trait for Nicknames Message.  
impl Message for NicknamesMessage {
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

impl NicknamesMessage {
    /// This function is in charge of processing the nicknames message returning a response.  
    pub fn handle_nicknamesmsg(
        clients: &ClientMap,
        logger: &mut Logger,
        stream: &mut TcpStream,
        nick: &Option<String>,
    ) {
        let res = Self::display_nicknames(clients);
        stream.write_all(res.as_bytes()).unwrap();
        if nick.is_none() {
            logger.info_log("NICKNAMES", RPL_NO_NICK, "NICKNAMES_OK");
        } else {
            logger.info_log("NICKNAMES", nick.as_ref().unwrap(), "NICKNAMES_OK");
        }
    }

    /// This function is in charge of displaying the nicknames.  
    fn display_nicknames(clients: &Arc<Mutex<HashMap<String, Client>>>) -> String {
        let mut nicknames_list: Vec<String> = vec![];
        nicknames_list.push(String::from(RPL_NICKNAMES));
        clients.lock().unwrap().iter().for_each(|(nickname, _)| {
            nicknames_list.push(nickname.to_string());
        });
        let res = nicknames_list.join(" ");
        ClientHandler::response_from(&res)
    }
}

#[cfg(test)]
mod nicknames_tests {

    use super::NicknamesMessage;
    use crate::mocks::{registered_clients_mock::ClientMock, ClientMapMock};

    #[test]
    fn test_display_nicknames() {
        let mut map = ClientMapMock::new();
        let client = ClientMock::mock_client();
        map.insert("mickey_mouse".to_string(), client);
        let nicknames = NicknamesMessage::display_nicknames(&map.clients);

        assert_eq!(nicknames, "RPL_NICKNAMES mickey_mouse\r\n")
    }
}
