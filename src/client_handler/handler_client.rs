use super::client::{Client, ClientMap};
use crate::channel::ChannelMap;
use crate::logger::Logger;
use crate::message::channels::invite::InviteMessage;
use crate::message::channels::join::JoinMessage;
use crate::message::channels::kick::KickMessage;
use crate::message::channels::list::ListMessage;
use crate::message::channels::mode::ModeMessage;
use crate::message::channels::names::NamesMessage;
use crate::message::channels::part::PartMessage;
use crate::message::channels::topic::TopicMessage;
use crate::message::communication::away_msg::AwayMessage;
use crate::message::communication::{notice_msg::NoticeMessage, priv_msg::PrivateMessage};
use crate::message::connection::{
    nick::NickMessage, oper::OperatorMessage, password::PasswordMessage, quit::QuitMessage,
    user::UserMessage,
};
use crate::message::info::nicknames::NicknamesMessage;
use crate::message::info::who::WhoQueryMessage;
use crate::message::info::whois::WhoIsQueryMessage;
use crate::message::{ServerMessage, server};
use crate::message::server::server::ServerMsg;
use crate::message::server::server_quit::ServerQuitMessage;
use crate::threads::signals::Signal;
use crate::utils::constants::CRLF;
use crate::{db::dbmanager::DatabaseManager, errors::error::Error, parser};
use std::io::BufReader;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::{collections::HashMap, io::Write, net::TcpStream};

pub struct ClientHandler {
    pub db: DatabaseManager,
    pub logger: Logger,
    pub stream: TcpStream,
    pub client_connection: Client,
    pub channels: ChannelMap,
    pub server: Arc<Mutex<Sender<Signal>>>,
}

pub type ClientMessageStatus = Arc<Mutex<HashMap<String, Option<String>>>>;

impl ClientHandler {
    pub fn new(
        stream: TcpStream,
        channels: ChannelMap,
        server: Arc<Mutex<Sender<Signal>>>,
    ) -> Result<Self, Error> {
        let client_connection = Self::new_client();
        let db = DatabaseManager::new();
        let logger = Logger::new();

        Ok(Self {
            db,
            logger,
            stream,
            client_connection,
            channels,
            server,
        })
    }

    pub fn handle(&mut self, clients: &ClientMap, clients_data: &ClientMessageStatus) -> bool {
        // TODO: remove these prints or use logger instead
        println!("Current password: {:?}", self.client_connection.password);
        println!("Current nickname: {:?}", self.client_connection.nickname);
        println!(
            "Current user: {:?}, {:?}, {:?}, {:?}",
            self.client_connection.realname,
            self.client_connection.hostname,
            self.client_connection.server,
            self.client_connection.username
        );
        let mut reader = BufReader::new(self.stream.try_clone().unwrap());
        self.db.start_write();
        self.logger.start_logging();
        loop {
            let message = parser::message_from(&mut reader);
            match message {
                Ok(data) => {
                    match data {
                        ServerMessage::PrivMsg(data) => {
                            if let Err(error) =
                                PrivateMessage::handle_privmsg(clients, self, data, clients_data)
                            {
                                self.logger.error_log(&error.name, error.message)
                            } else {
                                self.logger.info_log("OK_PRIVMSG".to_string());
                            }
                        }
                        ServerMessage::Notice(data) => {
                            NoticeMessage::handle_noticemsg(clients, self, data);
                        }
                        ServerMessage::Pass(data) => {
                            if let Some(pass) = PasswordMessage::handle_passmsg(self, data) {
                                self.client_connection.password = Some(pass);
                                self.logger
                                    .info_log("Logged INFO for pasword input".to_string());
                            }
                        }
                        ServerMessage::Nick(data) => {
                            if !NickMessage::handle_nickmsg(clients, self, data) {
                                continue;
                            }
                        }
                        ServerMessage::User(data) => {
                            if !UserMessage::handle_usermsg(self, data) {
                                continue;
                            }
                        }
                        ServerMessage::Operator(data) => {
                            OperatorMessage::handle_opermsg(self, data);
                            continue;
                        }
                        ServerMessage::Join(data) => {
                            if let Some(res) = JoinMessage::handle_joinmsg(
                                &mut self.channels,
                                &self.client_connection.nickname,
                                data,
                            ) {
                                self.logger
                                    .info_log("Logged INFO for join input".to_string());
                                self.send_response(res);
                            } else {
                                break;
                            }
                        }
                        ServerMessage::Part(data) => {
                            if !PartMessage::handle_partmsg(self, data) {
                                continue;
                            }
                        }
                        ServerMessage::Invite(data) => {
                            if !InviteMessage::handle_invitemsg(clients, self, data) {
                                continue;
                            }
                        }
                        ServerMessage::List(data) => {
                            if !ListMessage::handle_listmsg(self, data) {
                                continue;
                            }
                        }
                        ServerMessage::Quit(data) => {
                            if QuitMessage::handle_quitmsg(clients, self, data) {
                                return false;
                            }
                        }
                        ServerMessage::Names(data) => {
                            match NamesMessage::handle_namesmsg(self, data) {
                                Ok(_) => self
                                    .logger
                                    .info_log("Logged INFO for Names Message".to_string()),
                                Err(error) => {
                                    let res_msg = Self::response_from(&error.name);
                                    self.send_response(res_msg);
                                    self.logger.error_log(&error.name, error.message);
                                }
                            };
                        }
                        ServerMessage::Who(data) => {
                            if !WhoQueryMessage::handle_whomsg(clients, self, data) {
                                continue;
                            }
                        }
                        ServerMessage::WhoIs(data) => {
                            if !WhoIsQueryMessage::handle_whoismsg(self, data) {
                                continue;
                            }
                        }
                        ServerMessage::Topic(data) => {
                            match TopicMessage::handle_topicmsg(self, data) {
                                Err(error) => {
                                    let res_msg = Self::response_from(&error.name);
                                    self.send_response(res_msg);
                                    self.logger.error_log(&error.name, error.message);
                                }
                                Ok(res) => {
                                    let res_msg = Self::response_from(&res);
                                    self.send_response(res_msg);
                                    let log = format!("TOPIC_RES: {:?}", res);
                                    self.logger.info_log(log);
                                }
                            }
                        }
                        ServerMessage::Nicknames(_data) => {
                            NicknamesMessage::handle_nicknamesmsg(clients, self);
                        }
                        ServerMessage::Mode(data) => {
                            match ModeMessage::handle_modemsg(self, data) {
                                Ok(reply) => {
                                    if let Err(error) =
                                        ModeMessage::send_reply(reply, &mut self.stream)
                                    {
                                        self.logger.error_log(&error.name, error.message);
                                    }
                                }
                                Err(error) => {
                                    if let Err(err) = ModeMessage::send_error_response(
                                        error,
                                        &mut self.stream,
                                        &mut self.logger,
                                    ) {
                                        self.logger.error_log(&err.name, err.message);
                                    }
                                }
                            }
                        }
                        ServerMessage::Kick(data) => {
                            KickMessage::handle_kickmsg(self, data);
                        }
                        ServerMessage::Away(data) => {
                            AwayMessage::handle_awaymsg(self, data, clients_data);
                        }
                        ServerMessage::ServerQuit(data) => {
                            if let Err(err) = ServerQuitMessage::handle_squit(data, &self.server, self.client_connection.is_operator) {
                                let res = Self::response_from(&err.name);
                                self.logger.error_log(&err.name.to_string(), err.message);
                                self.send_response(res);
                            }
                        }
                        ServerMessage::Server(data) => {
                            if let Err(err) = ServerMsg::handle_server(&data.name, &data.server_port, &self.server, &self.client_connection.is_operator) {
                                self.logger.error_log(&err.name.to_string(), err.message);
                            }
                        }

                    }
                }
                Err(_) => {
                    continue;
                }
            }
        }
        self.db.stop(); // FIXME: se cierra en el quit msg y tambien acá. Puede llegar a haber algun error con eso
        self.logger.stop();
        true
    }

    pub fn send_response(&mut self, res: String) {
        self.stream.write_all(res.as_bytes()).unwrap()
    }

    pub fn response_from(text: &str) -> String {
        let mut res = String::from(text);
        res.push_str(CRLF);
        res
    }

    pub fn new_client() -> Client {
        Client {
            nickname: None,
            hostname: None,
            username: None,
            realname: None,
            server: None,
            password: None,
            is_registered: Some(false),
            is_operator: Some(false),
            is_away: Some(false),
            is_invisible: Some(false),
            is_server_notice_receiver: Some(false),
        }
    }
}
