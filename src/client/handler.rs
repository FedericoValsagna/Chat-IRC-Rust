use super::handles::*;
use crate::channel::ChannelMap;
use crate::client::Client;
use crate::errors::SystemError;
use crate::logger::Logger;
use crate::message::ServerMessage;
use crate::server::Server;
use crate::utils::constants::CRLF;
use crate::{db::dbmanager::DatabaseManager, parser};
use std::io::Write;
use std::io::{BufReader, Error};
use std::net::Shutdown;
use std::sync::{Arc, Mutex};
use std::{collections::HashMap, net::TcpStream};

pub struct ClientHandler {
    pub db: DatabaseManager,
    pub logger: Logger,
    pub client: Client,
    pub channels: ChannelMap,
    pub server: Arc<Mutex<Server>>,
}

pub type ClientMessageStatus = Arc<Mutex<HashMap<String, Option<String>>>>;

impl ClientHandler {
    pub fn new(
        stream: TcpStream,
        channels: ChannelMap,
        server: Arc<Mutex<Server>>,
    ) -> Result<Self, Error> {
        let client = Client::new(stream);
        let db = DatabaseManager::new();
        let logger = Logger::new();

        Ok(Self {
            db,
            logger,
            client,
            channels,
            server,
        })
    }

    pub fn handle(&mut self) -> Result<bool, SystemError> {
        if let Some(socket) = &self.client.socket {
            if let Ok(socket) = socket.try_clone() {
                let mut reader = BufReader::new(socket);
                self.logger.start_logging();
                self.handle_incomming_message(&mut reader);
            } else {
                return Err(SystemError::ErrClone);
            }
        }
        Ok(true)
    }

    fn handle_incomming_message(&mut self, reader: &mut BufReader<TcpStream>) {
        loop {
            let message = parser::message_from(reader);
            match message {
                Ok(data) => match data {
                    ServerMessage::PrivMsg(data) => handle_privmsg(self, data),
                    ServerMessage::Notice(data) => handle_notice(self, data),
                    ServerMessage::Pass(data) => handle_pass_msg(self, data),
                    ServerMessage::Nick(data) => handle_nick_msg(self, data),
                    ServerMessage::User(data) => handle_usermsg(self, data),
                    ServerMessage::Operator(data) => handle_oper_msg(self, data),
                    ServerMessage::Join(data) => handle_join_msg(self, data),
                    ServerMessage::Part(data) => handle_part(self, data),
                    ServerMessage::Invite(data) => handle_invite(self, data),
                    ServerMessage::List(data) => handle_list(self, data),
                    ServerMessage::Quit(data) => {
                        handle_quit(self, data);
                        let socket = self.client.socket.as_ref().unwrap();
                        if let Err(e) = socket.shutdown(Shutdown::Both) {
                            eprintln!(
                                "Socket was already closed, error shutting down socket: {:?}",
                                e
                            );
                        }
                    }
                    ServerMessage::Names(data) => handle_names_msg(self, data),
                    ServerMessage::Who(data) => handle_who(self, data),
                    ServerMessage::WhoIs(data) => handle_whois(self, data),
                    ServerMessage::Topic(data) => handle_topic_msg(self, data),
                    ServerMessage::Nicknames(data) => handle_nicknames(self, data),
                    ServerMessage::Mode(data) => handle_mode_msg(self, data),
                    ServerMessage::Kick(data) => handle_kick(self, data),
                    ServerMessage::Away(data) => handle_away(self, data),
                    ServerMessage::ServerQuit(data) => handle_server_quit(self, data),
                    ServerMessage::Server(data) => handle_server_msg(self, data),
                    ServerMessage::ClientInfo(data) => handle_client_info_msg(self, data),
                },
                Err(_) => {
                    continue;
                }
            }
        }
    }

    pub fn send_response<S: Write>(mut stream: S, res: String) {
        stream.write_all(res.as_bytes()).unwrap();
    }

    pub fn response_from(text: &str) -> String {
        let mut res = String::from(text);
        res.push_str(CRLF);
        res
    }
}
