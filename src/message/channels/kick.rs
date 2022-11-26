use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct KickMessage {
    pub command: Command,
    pub channel: String,
    pub user: String,
    // pub user comment: String?
    pub params: Vec<String>,
}

impl Message for KickMessage {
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
        params.len() < params_needed
    }
}

impl KickMessage {
    pub fn handle_kickmsg(handler: &mut ClientHandler, data: KickMessage) -> bool {
        let mut handler_channels = handler.channels.lock().unwrap();
        println!("Canales pre: {:?}", handler_channels);
        if KickMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            handler
                .logger
                .error_log(&error, "Logged ERROR for kick input".to_string());
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        if !handler_channels.contains_key(&data.channel) {
            let error = ClientHandler::response_from("ERR_NOSUCHCHANNEL");
            handler
                .logger
                .error_log(&error, "Logged ERROR for kick input".to_string());
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        let is_oper = handler.client_connection.is_operator.unwrap();
        if !is_oper {
            let error = ClientHandler::response_from("ERR_CHANOPRIVSNEEDED");
            handler
                .logger
                .error_log(&error, "Logged ERROR for kick input".to_string());
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }

        for (_key, val) in handler_channels.iter_mut() {
            // TODO: Refactor this whole function
            let channel = val.as_mut().unwrap();
            if channel.members.contains(&data.user) {
                channel.remove(&data.user);
                println!("Canales post: {:?}", handler_channels);
                return true;
            } else {
                let error = ClientHandler::response_from("ERR_NOSUCHCHANNEL");
                handler
                    .logger
                    .error_log(&error, "Logged ERROR for kick input".to_string());
                handler.stream.write_all(error.as_bytes()).unwrap();
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod kick_tests {
    use std::{
        collections::HashMap,
        net::{TcpListener, TcpStream},
        sync::{Arc, Mutex},
    };

    use crate::{
        client_handler::handler_client::{self, Client, ClientHandler},
        db::dbmanager::DatabaseManager,
        logger::Logger,
        message::ServerMessage,
        parser::command,
    };

    use super::KickMessage;

    #[test]
    fn test01() {
        let mut v = Vec::<String>::new();
        v.push("#foo".to_string());
        v.push("nazarena".to_string());
        v.push("extra".to_string());

        let listener = TcpListener::bind("127.0.0.1:8080".clone()).unwrap();

        let connection = listener.accept().unwrap();
        let client_stream: TcpStream = connection.0;

        let k = KickMessage {
            command: command::Command::Kick,
            channel: "#foo".to_string(),
            user: "nazarena".to_string(),
            params: v,
        };

        let client = Client {
            nickname: Some("naza".to_string()),
            hostname: Some("127.0.0.0".to_string()),
            username: Some("naza_rueda".to_string()),
            realname: Some("nazarena rueda".to_string()),
            server: Some("server_00".to_string()),
            password: Some("my_secret_pass".to_string()),
            socket: Some(client_stream),
            is_registered: Some(true),
            is_operator: Some(true),
        };

        let connection2 = listener.accept().unwrap();
        let client_stream2: TcpStream = connection2.0;

        println!("stream content: {:?}", &client_stream2);

        let mut client_handler = ClientHandler {
            db: DatabaseManager::new(),
            logger: Logger::new(),
            stream: client_stream2,
            client_connection: client,
            channels: Arc::new(Mutex::new(HashMap::new())),
        };

        let is_valid = KickMessage::handle_kickmsg(&mut client_handler, k);

        assert_eq!(is_valid, false);
    }
}
