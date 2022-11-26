use crate::channel::Channel;
use crate::client_handler::handler_client::{ClientHandler, self};
use crate::errors::error::Error;
use crate::logger::Logger;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::threads::signals::Signal;
use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{mpsc, MutexGuard};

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
        if let Err(error) = Self::handle_params(&data, &mut handler.logger) {
            handler.stream.write_all(error.message.as_bytes()).unwrap();
        };
        if let Err(error) = Self::handle_no_such_channel(&data, &mut handler.logger, &handler_channels) {
            handler.stream.write_all(error.message.as_bytes()).unwrap();
        };
        let is_oper = handler.client_connection.is_operator.unwrap();
        if let Err(error) = Self::handle_oper_priviligies_needed(&mut handler.logger, is_oper) {
            handler.stream.write_all(error.message.as_bytes()).unwrap();
        };
        let db_sender = handler.db.sender.lock().unwrap();
        if let Err(error) = Self::handle_not_on_channel(data, &mut handler.logger, &mut handler_channels, db_sender) {
            handler.stream.write_all(error.message.as_bytes()).unwrap();
        };
        true
    }

    fn handle_params(data: &KickMessage, logger: &mut Logger) -> Result<(), Error> {
        if KickMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            logger.error_log(&error, "Logged ERROR for kick input".to_string());
            return Err(Error {
                name: error,
                message: "".to_string(),
            });
        }
        Ok(())
    }

    fn handle_no_such_channel(data: &KickMessage, logger: &mut Logger, handler_channels: &MutexGuard<HashMap<String, Option<Channel>, RandomState>>) -> Result<(), Error> {
        if !handler_channels.contains_key(&data.channel) {
            let error = ClientHandler::response_from("ERR_NOSUCHCHANNEL");
            logger.error_log(&error, "Logged ERROR for kick input".to_string());
            return Err(Error {
                name: error,
                message: "".to_string(),
            });
        }
        Ok(())
    }

    fn handle_oper_priviligies_needed(logger: &mut Logger, is_oper: bool) -> Result<(), Error> {
        if !is_oper {
            let error = ClientHandler::response_from("ERR_CHANOPRIVSNEEDED");
            logger.error_log(&error, "Logged ERROR for kick input".to_string());
            return Err(Error {
                name: error,
                message: "".to_string(),
            });
        }
        Ok(())
    }

    fn handle_not_on_channel(data: KickMessage, logger: &mut Logger, handler_channels: &mut MutexGuard<HashMap<String, Option<Channel>, RandomState>>, db_sender: MutexGuard<Sender<Signal>>) -> Result<(), Error> {
        let (sender, receiver) = mpsc::channel();
        let mut v = Vec::new();
        let u = data.user.clone();
        v.push(u);
        if let Err(err) = db_sender.send(Signal::GetClientData((v, sender))) {
            println!("Error when requesting data from database {:?}", err);
        }
        if let Ok(result) = receiver.recv() {
            if result.is_empty() {
                let error = ClientHandler::response_from("ERR_NOTONCHANNEL");
                logger.error_log(&error, "Logged ERROR for kick input".to_string());
                return Err(Error {
                    name: error,
                    message: "".to_string(),
                });
            }
            let nick = result[0].nickname.as_ref().unwrap();
            let mut is_nick_found = false;
            for (_key, val) in handler_channels.iter_mut() {
                let channel = val.as_mut().unwrap();
                if channel.members.contains(nick) {
                    channel.remove(nick);
                    println!("Canales post: {:?}", handler_channels);
                    is_nick_found = true;
                    return Ok(())
                }
            }
            if !is_nick_found {
                let error = ClientHandler::response_from("ERR_NOTONCHANNEL");
                logger.error_log(&error, "Logged ERROR for kick input".to_string());
                return Err(Error {
                    name: error,
                    message: "".to_string(),
                });
            }
        }
        Ok(())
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
