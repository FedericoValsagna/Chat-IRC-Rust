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
use crate::message::server::client_information::ClientInfoMsg;
use crate::message::server::server_msg::ServerMsg;
use crate::message::server::server_quit::ServerQuitMessage;
use crate::message::ServerMessage;
use crate::server::Server;
use crate::utils::constants::{CRLF, RPL_UMODE, RPL_YOUREOPER};
use crate::{db::dbmanager::DatabaseManager, errors::error::Error, parser};
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use std::{collections::HashMap, io::Write, net::TcpStream};

pub struct ClientHandler {
    pub db: DatabaseManager,
    pub logger: Logger,
    pub stream: TcpStream,
    pub client_connection: Client,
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
        self.logger.start_logging();
        loop {
            let message = parser::message_from(&mut reader);
            match message {
                Ok(data) => {
                    println!("New message incoming");
                    match data {
                        ServerMessage::PrivMsg(data) => {
                            println!("PRIVMSG DATA: {:?}", data);
                            let nick = if data.is_broadcast {
                                data.broadcast_sender.clone()
                            } else {
                                self.client_connection.nickname.clone()
                            };
                            if let Err(error) = PrivateMessage::handle_privmsg(
                                clients,
                                data,
                                clients_data,
                                nick,
                                self.stream.try_clone().unwrap(),
                                self.channels.clone(),
                                &self.server,
                            ) {
                                self.logger.error_log(&error.name, error.message)
                            } else {
                                self.logger.info_log("OK_PRIVMSG".to_string());
                            }
                        }
                        ServerMessage::Notice(data) => {
                            let server = self.server.lock().unwrap();
                            println!("NOTICE HANDLER DATA: {:?}", data);
                            NoticeMessage::handle_noticemsg(
                                clients,
                                data,
                                self.client_connection.nickname.clone(),
                                &server.sender,
                                &server.is_root,
                            );
                        }
                        ServerMessage::Pass(data) => {
                            match PasswordMessage::handle_passmsg(
                                &mut self.logger,
                                &data,
                                self.client_connection.is_registered,
                            ) {
                                Ok(res) => {
                                    self.client_connection.password = Some(res.clone());
                                    let reply = Self::response_from("RPL_PASSOK");
                                    Self::send_response(&mut self.stream, reply);
                                    self.logger
                                        .info_log("Logged INFO for pasword input".to_string());
                                }
                                Err(err) => {
                                    Self::send_response(&mut self.stream, err.name);
                                }
                            }
                        }
                        ServerMessage::Nick(data) => {
                            let clients_info_db =
                                self.server.lock().unwrap().registered_clients.clone();
                            match NickMessage::handle_nickmsg(
                                clients,
                                &mut self.logger,
                                &data,
                                self.client_connection.password.clone(),
                                self.stream.try_clone().unwrap(),
                                &clients_info_db,
                            ) {
                                Ok(nick) => {
                                    self.client_connection.nickname = nick;
                                    let reply = Self::response_from("RPL_NICKOK");
                                    Self::send_response(&mut self.stream, reply);
                                }
                                Err(res) => {
                                    // TODO: see if i need to check if its a broadcast or not
                                    Self::send_response(&mut self.stream, res);
                                }
                            }
                        }
                        ServerMessage::User(data) => {
                            let server = self.server.clone();
                            let server = server.lock().unwrap();
                            let registered_clients = server.registered_clients.clone();
                            match UserMessage::handle_usermsg(
                                &mut self.logger,
                                &data,
                                self.client_connection.is_registered,
                                server.database.as_ref(),
                                &registered_clients,
                            ) {
                                Ok(is_oper) => {
                                    self.client_connection.is_operator = is_oper;
                                    self.build_client(&data);
                                    let extra_data = UserMessage::save_extra_info_data(
                                        self.client_connection.is_registered,
                                        self.client_connection.is_operator,
                                        self.client_connection.server.clone(),
                                    );
                                    let client_info = (
                                        self.client_connection.nickname.clone(),
                                        self.client_connection.hostname.clone(),
                                        self.client_connection.username.clone(),
                                        self.client_connection.realname.clone(),
                                        self.client_connection.password.clone(),
                                    );
                                    UserMessage::save_registration_data(
                                        client_info,
                                        extra_data,
                                        server.database.as_ref(),
                                        &registered_clients,
                                        &data,
                                        &server,
                                    );
                                    let msg = Self::response_from("RPL_USEROK");
                                    Self::send_response(&mut self.stream, msg);
                                    self.logger
                                        .info_log("Logged INFO for user input".to_string());
                                }
                                Err(res) => {
                                    Self::send_response(&mut self.stream, res);
                                }
                            }
                        }
                        ServerMessage::Operator(data) => {
                            println!("DATA EN OPER ES: {:?}", data);
                            let server = self.server.lock().unwrap();
                            let registred_clients = server.registered_clients.lock().unwrap();
                            let mut is_user_oper = false;
                            if let Some(nick) = &self.client_connection.nickname {
                                let registred_client = registred_clients.get(nick);
                                println!("CLIENTES REGISTRADOS: {:?}", registred_client);
                                if let Some(client) = registred_client {
                                    if client.is_operator {
                                        is_user_oper = true;
                                    }
                                }
                            }
                            
                            let client_data = (
                                // Oper ahora mismo no funciona xq se toma la data del client handler en vez de db y no están los cambios como para modificar el clienthandler
                                Some(is_user_oper),
                                self.client_connection.password.clone(),
                                &self.client_connection.nickname,
                            );
                            println!("DATA DEL CLIENTE: {:?}", clients_data);
                            match OperatorMessage::handle_opermsg(
                                &mut self.logger,
                                &data,
                                clients,
                                &server,
                                client_data,
                            ) {
                                Ok(_) => {
                                    if data.is_broadcast {
                                        let clients = clients.lock().unwrap();
                                        if let Some(stream) = clients.get(&data.user) {
                                            Self::send_response(
                                                stream,
                                                ClientHandler::response_from(RPL_YOUREOPER),
                                            );
                                        }
                                    } else {
                                        Self::send_response(
                                            &self.stream,
                                            ClientHandler::response_from(RPL_YOUREOPER),
                                        );
                                    }
                                }
                                Err(res) => Self::send_response(&self.stream, res),
                            }
                        }
                        ServerMessage::Join(data) => {
                            if let Some(res) = JoinMessage::handle_joinmsg(
                                &mut self.channels,
                                &self.client_connection.nickname,
                                data,
                                &self.server,
                            ) {
                                self.logger
                                    .info_log("Logged INFO for join input".to_string());
                                Self::send_response(&mut self.stream, res);
                            }
                        }
                        ServerMessage::Part(data) => {
                            PartMessage::handle_partmsg(
                                data,
                                self.channels.clone(),
                                &mut self.logger,
                                &mut self.stream.try_clone().unwrap(),
                                &self.client_connection.nickname,
                                &self.server,
                            );
                        }
                        ServerMessage::Invite(data) => {
                            InviteMessage::handle_invitemsg(
                                clients,
                                data,
                                self.channels.clone(),
                                &mut self.logger,
                                &mut self.stream.try_clone().unwrap(),
                                &self.client_connection.nickname,
                                &self.server,
                            );
                        }
                        ServerMessage::List(data) => {
                            if !ListMessage::handle_listmsg(
                                data,
                                &mut self.logger,
                                &mut self.stream.try_clone().unwrap(),
                                self.channels.clone(),
                                self.client_connection.nickname.clone(),
                            ) {
                                continue;
                            }
                        }
                        ServerMessage::Quit(data) => {
                            if QuitMessage::handle_quitmsg(
                                clients,
                                &data,
                                &mut self.logger,
                                self.client_connection.nickname.clone(),
                                &self.server,
                            ) {
                                self.logger.stop();
                            }
                        }
                        ServerMessage::Names(data) => {
                            match NamesMessage::handle_namesmsg(
                                data,
                                self.channels.clone(),
                                self.client_connection.nickname.clone().as_ref(),
                                &mut self.stream.try_clone().unwrap(),
                                &mut self.logger,
                            ) {
                                Ok(_) => self
                                    .logger
                                    .info_log("Logged INFO for Names Message".to_string()),
                                Err(error) => {
                                    let res_msg = Self::response_from(&error.name);
                                    Self::send_response(&mut self.stream, res_msg);
                                    self.logger.error_log(&error.name, error.message);
                                }
                            };
                        }
                        ServerMessage::Who(data) => {
                            if !WhoQueryMessage::handle_whomsg(
                                &self.server,
                                data,
                                &mut self.logger,
                                &mut self.stream.try_clone().unwrap(),
                            ) {
                                continue;
                            }
                        }
                        ServerMessage::WhoIs(data) => {
                            let server = self.server.lock().unwrap();
                            if !WhoIsQueryMessage::handle_whoismsg(
                                data,
                                &mut self.logger,
                                &mut self.stream.try_clone().unwrap(),
                                server.registered_clients.clone(),
                            ) {
                                continue;
                            }
                        }
                        ServerMessage::Topic(data) => {
                            match TopicMessage::handle_topicmsg(
                                data,
                                self.client_connection.nickname.clone(),
                                self.channels.clone(),
                                &self.server,
                            ) {
                                Err(error) => {
                                    let res_msg = Self::response_from(&error.name);
                                    Self::send_response(&mut self.stream, res_msg);
                                    self.logger.error_log(&error.name, error.message);
                                }
                                Ok(res) => {
                                    let res_msg = Self::response_from(&res);
                                    Self::send_response(&mut self.stream, res_msg);
                                    let log = format!("TOPIC_RES: {:?}", res);
                                    self.logger.info_log(log);
                                }
                            }
                        }
                        ServerMessage::Nicknames(_data) => {
                            NicknamesMessage::handle_nicknamesmsg(
                                clients,
                                &mut self.logger,
                                &mut self.stream.try_clone().unwrap(),
                            );
                        }
                        ServerMessage::Mode(data) => {
                            match ModeMessage::handle_modemsg(
                                data,
                                self.client_connection.nickname.clone(),
                                self.channels.clone(),
                                &self.server,
                            ) {
                                Ok(Some((is_invisible, is_server_notice, is_oper))) => {
                                    self.client_connection.is_invisible = is_invisible;
                                    self.client_connection.is_server_notice_receiver =
                                        is_server_notice;
                                    self.client_connection.is_operator = is_oper;
                                    self.logger.info_log(RPL_UMODE.to_string());
                                }
                                Ok(None) => {
                                    self.logger.info_log(RPL_UMODE.to_string());
                                }
                                Err(res) => {
                                    let response = ClientHandler::response_from(&res.name.clone());
                                    Self::send_response(&mut self.stream, response);
                                    self.logger.error_log(&res.name, res.message);
                                }
                            }
                        }
                        ServerMessage::Kick(data) => {
                            KickMessage::handle_kickmsg(
                                data,
                                &mut self.logger,
                                &self.client_connection.nickname,
                                self.channels.clone(),
                                &mut self.stream.try_clone().unwrap(),
                                &self.server,
                            );
                        }
                        ServerMessage::Away(data) => {
                            // TODO: add response RPL_UNAWAY & RPL_NOWAWAY
                            let is_away = AwayMessage::handle_awaymsg(
                                &data,
                                clients_data,
                                self.client_connection.nickname.clone(),
                                &self.server,
                            );
                            self.client_connection.is_away = is_away;
                        }
                        ServerMessage::ServerQuit(data) => {
                            let server = self.server.lock().unwrap();
                            if let Err(err) = ServerQuitMessage::handle_squit(
                                data,
                                &server.sender,
                                self.client_connection.is_operator,
                                server.is_root,
                            ) {
                                let res = Self::response_from(&err.name);
                                self.logger.error_log(&err.name.to_string(), err.message);
                                Self::send_response(&mut self.stream, res);
                            }
                        }
                        ServerMessage::Server(data) => {
                            println!("entro a server client_handler");
                            let server = self.server.lock().unwrap();
                            if let Err(err) = ServerMsg::handle_server(
                                &server,
                                &data.name,
                                &data.hop_count,
                                &data.server_port,
                            ) {
                                self.logger.error_log(&err.name.to_string(), err.message);
                            }
                        }
                        ServerMessage::ClientInfo(data) => {
                            let server = self.server.lock().unwrap();
                            if let Err(err) =
                                ClientInfoMsg::handle_client_information(&server.sender, data)
                            {
                                self.logger.error_log(&err.name.to_string(), err.message);
                            } else {
                                self.logger
                                    .info_log("Client information succesfully loaded".to_string());
                            }
                        }
                    }
                }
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

    pub fn new_client() -> Client {
        Client::default()
    }

    fn build_client(&mut self, data: &UserMessage) {
        self.client_connection.username = Some(data.username.to_owned());
        self.client_connection.hostname = Some(data.hostname.to_owned());
        self.client_connection.realname = Some(data.realname.to_owned());
        self.client_connection.server = Some(data.servername.to_owned());
        self.client_connection.is_registered = Some(true);
    }
}
