use crate::channel::ChannelMap;
use crate::client::{Client, ClientMap};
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

    pub fn handle(&mut self, clients: &ClientMap, clients_data: &ClientMessageStatus) -> bool {
        if let Some(socket) = &self.client.socket {
            let mut reader = BufReader::new(socket.try_clone().unwrap());
            self.logger.start_logging();
            loop {
                let message = parser::message_from(&mut reader);
                match message {
                    Ok(data) => match data {
                        ServerMessage::PrivMsg(data) => {
                            Self::handle_privmsg(self, data, clients, clients_data)
                        }
                        ServerMessage::Notice(data) => {
                            let server = self.server.lock().unwrap();
                            NoticeMessage::handle_noticemsg(
                                clients,
                                data,
                                self.client.nickname.clone(),
                                &server.sender,
                                &server.is_root,
                            );
                        }
                        ServerMessage::Pass(data) => {
                            Self::handle_pass_msg(self, data);
                        }
                        ServerMessage::Nick(data) => {
                            Self::handle_nick_msg(self, data, clients);
                        }
                        ServerMessage::User(data) => {
                            Self::handle_usermsg(self, data);
                        }
                        ServerMessage::Operator(data) => {
                            Self::handle_oper_msg(self, data, clients);
                        }
                        ServerMessage::Join(data) => {
                            Self::handle_join_msg(self, data);
                        }
                        ServerMessage::Part(data) => {
                            PartMessage::handle_partmsg(
                                data,
                                self.channels.clone(),
                                &mut self.logger,
                                &mut self.client.socket.as_ref().unwrap().try_clone().unwrap(),
                                &self.client.nickname,
                                &self.server,
                            );
                        }
                        ServerMessage::Invite(data) => {
                            InviteMessage::handle_invitemsg(
                                clients,
                                data,
                                self.channels.clone(),
                                &mut self.logger,
                                &mut self.client.socket.as_ref().unwrap().try_clone().unwrap(),
                                &self.client.nickname,
                                &self.server,
                            );
                        }
                        ServerMessage::List(data) => {
                            ListMessage::handle_listmsg(
                                data,
                                &mut self.logger,
                                &mut self.client.socket.as_ref().unwrap().try_clone().unwrap(),
                                self.channels.clone(),
                                self.client.nickname.clone(),
                            );
                        }
                        ServerMessage::Quit(data) => {
                            if QuitMessage::handle_quitmsg(
                                clients,
                                &data,
                                &mut self.logger,
                                self.client.nickname.clone(),
                                &self.server,
                            ) {
                                self.logger.stop();
                            }
                        }
                        ServerMessage::Names(data) => {
                            Self::handle_names_msg(self, data);
                        }
                        ServerMessage::Who(data) => {
                            WhoQueryMessage::handle_whomsg(
                                &self.server,
                                data,
                                &mut self.logger,
                                &mut self.client.socket.as_ref().unwrap().try_clone().unwrap(),
                            );
                        }
                        ServerMessage::WhoIs(data) => {
                            let server = self.server.lock().unwrap();
                            WhoIsQueryMessage::handle_whoismsg(
                                data,
                                &mut self.logger,
                                &mut self.client.socket.as_ref().unwrap().try_clone().unwrap(),
                                server.registered_clients.clone(),
                            );
                        }
                        ServerMessage::Topic(data) => {
                            Self::handle_topic_msg(self, data);
                        }
                        ServerMessage::Nicknames(_data) => {
                            NicknamesMessage::handle_nicknamesmsg(
                                clients,
                                &mut self.logger,
                                &mut self.client.socket.as_ref().unwrap().try_clone().unwrap(),
                            );
                        }
                        ServerMessage::Mode(data) => {
                            Self::handle_mode_msg(self, data);
                        }
                        ServerMessage::Kick(data) => {
                            KickMessage::handle_kickmsg(
                                data,
                                &mut self.logger,
                                &self.client.nickname,
                                self.channels.clone(),
                                &mut self.client.socket.as_ref().unwrap().try_clone().unwrap(),
                                &self.server,
                            );
                        }
                        ServerMessage::Away(data) => {
                            let is_away = AwayMessage::handle_awaymsg(
                                &data,
                                clients_data,
                                self.client.nickname.clone(),
                                &self.server,
                            );
                            self.client.is_away = is_away;
                        }
                        ServerMessage::ServerQuit(data) => {
                            Self::handle_server_quit(self, data);
                        }
                        ServerMessage::Server(data) => {
                            Self::handle_server_msg(self, data);
                        }
                        ServerMessage::ClientInfo(data) => {
                            Self::handle_client_info_msg(self, data);
                        }
                    },
                    Err(_) => {
                        continue;
                    }
                }
            }
        } else {
            return false;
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

    fn handle_privmsg(
        &mut self,
        data: PrivateMessage,
        clients: &ClientMap,
        clients_data: &ClientMessageStatus,
    ) {
        let nick = if data.is_broadcast {
            data.broadcast_sender.clone()
        } else {
            self.client.nickname.clone()
        };
        if let Err(error) = PrivateMessage::send_privmsg(
            clients,
            data,
            clients_data,
            nick,
            self.client.socket.as_ref().unwrap().try_clone().unwrap(),
            self.channels.clone(),
            &self.server,
        ) {
            self.logger.error_log(&error.name, error.message)
        } else {
            self.logger.info_log("OK_PRIVMSG".to_string());
        }
    }

    fn handle_server_quit(&mut self, data: ServerQuitMessage) {
        let server = self.server.lock().unwrap();
        let registred_clients = server.registered_clients.lock().unwrap();
        let mut is_oper = false;
        let nick = if data.is_broadcast {
            &data.broadcast_sender
        } else {
            &self.client.nickname
        };
        if let Some(client_nick) = nick {
            if let Some(client) = registred_clients.get(client_nick) {
                is_oper = client.is_operator.is_some();
            }
        }
        if let Err(err) =
            ServerQuitMessage::execute_squit(data, &server.sender, Some(is_oper), server.is_root)
        {
            let res = Self::response_from(&err.name);
            self.logger.error_log(&err.name.to_string(), err.message);
            Self::send_response(&mut self.client.socket.as_ref().unwrap(), res);
        }
    }

    fn handle_mode_msg(&mut self, data: ModeMessage) {
        match ModeMessage::execute_modemsg(
            data,
            self.client.nickname.clone(),
            self.channels.clone(),
            &self.server,
        ) {
            Ok(Some((is_invisible, is_server_notice, is_oper))) => {
                self.client.is_invisible = is_invisible;
                self.client.is_server_notice_receiver = is_server_notice;
                self.client.is_operator = is_oper;
                self.logger.info_log(RPL_UMODE.to_string());
            }
            Ok(None) => {
                self.logger.info_log(RPL_UMODE.to_string());
            }
            Err(res) => {
                let response = ClientHandler::response_from(&res.name.clone());
                Self::send_response(&mut self.client.socket.as_ref().unwrap(), response);
                self.logger.error_log(&res.name, res.message);
            }
        }
    }

    fn handle_server_msg(&mut self, data: ServerMsg) {
        let server = self.server.lock().unwrap();
        if let Err(err) =
            ServerMsg::execute_server(&server, &data.name, &data.hop_count, &data.server_port)
        {
            self.logger.error_log(&err.name.to_string(), err.message);
        }
    }

    fn handle_client_info_msg(&mut self, data: ClientInfoMsg) {
        let server = self.server.lock().unwrap();
        if let Err(err) = ClientInfoMsg::execute_client_information(&server.sender, data) {
            self.logger.error_log(&err.name.to_string(), err.message);
        } else {
            self.logger
                .info_log("Client information succesfully loaded".to_string());
        }
    }

    fn handle_topic_msg(&mut self, data: TopicMessage) {
        match TopicMessage::execute_topicmsg(
            data,
            self.client.nickname.clone(),
            self.channels.clone(),
            &self.server,
        ) {
            Err(error) => {
                let res_msg = Self::response_from(&error.name);
                Self::send_response(&mut self.client.socket.as_ref().unwrap(), res_msg);
                self.logger.error_log(&error.name, error.message);
            }
            Ok(res) => {
                let res_msg = Self::response_from(&res);
                Self::send_response(&mut self.client.socket.as_ref().unwrap(), res_msg);
                let log = format!("TOPIC_RES: {:?}", res);
                self.logger.info_log(log);
            }
        }
    }

    fn handle_names_msg(&mut self, data: NamesMessage) {
        match NamesMessage::execute_namesmsg(
            data,
            self.channels.clone(),
            self.client.nickname.clone().as_ref(),
            &mut self.client.socket.as_ref().unwrap().try_clone().unwrap(),
            &mut self.logger,
        ) {
            Ok(_) => self
                .logger
                .info_log("Logged INFO for Names Message".to_string()),
            Err(error) => {
                let res_msg = Self::response_from(&error.name);
                Self::send_response(&mut self.client.socket.as_ref().unwrap(), res_msg);
                self.logger.error_log(&error.name, error.message);
            }
        };
    }

    fn handle_oper_msg(&mut self, data: OperatorMessage, clients: &ClientMap) {
        let server = self.server.lock().unwrap();
        let mut registred_clients = server.registered_clients.lock().unwrap();
        let mut is_user_oper = false;
        if let Some(nick) = &self.client.nickname {
            let registred_client = registred_clients.get(nick);
            if let Some(client) = registred_client {
                is_user_oper = client.is_operator.is_some()
            }
        }
        let client_data = (
            // Oper ahora mismo no funciona xq se toma la data del client handler en vez de db y no están los cambios como para modificar el clienthandler
            Some(is_user_oper),
            self.client.password.clone(),
            &self.client.nickname,
        );
        match OperatorMessage::execute_opermsg(
            &mut self.logger,
            &data,
            clients,
            &server,
            &mut registred_clients,
            client_data,
        ) {
            Ok(_) => {
                if data.is_broadcast {
                    let clients = clients.lock().unwrap();
                    if let Some(client) = clients.get(&data.user) {
                        if let Some(socket) = &client.socket {
                            Self::send_response(
                                socket,
                                ClientHandler::response_from(RPL_YOUREOPER),
                            );
                        }
                    }
                } else {
                    Self::send_response(self.client.socket.as_ref().unwrap(), ClientHandler::response_from(RPL_YOUREOPER));
                }
            }
            Err(res) => Self::send_response(&*self.client.socket.as_ref().unwrap(), res),
        }
    }

    fn handle_usermsg(&mut self, data: UserMessage) {
        let server = self.server.clone();
        let server = server.lock().unwrap();
        match UserMessage::execute_usermsg(
            &mut self.logger,
            &data,
            self.client.is_registered,
            server.database.as_ref(),
            &server.registered_clients,
        ) {
            Ok(is_oper) => {
                self.client.is_operator = is_oper;
                self.build_client(&data);
                let extra_data = UserMessage::save_extra_info_data(
                    self.client.is_registered,
                    self.client.is_operator,
                    self.client.server.clone(),
                );
                let client_info = (
                    self.client.nickname.clone(),
                    self.client.hostname.clone(),
                    self.client.username.clone(),
                    self.client.realname.clone(),
                    self.client.password.clone(),
                );
                let data_to_write = UserMessage::save_registration_data(
                    client_info,
                    extra_data,
                    &server.registered_clients,
                    &data,
                    &server,
                    &self.client.socket.as_ref().unwrap(),
                );
                UserMessage::register_client_to_db(server.database.as_ref(), data_to_write);
                let msg = Self::response_from("RPL_USEROK");
                Self::send_response(&mut self.client.socket.as_ref().unwrap(), msg);
                self.logger
                    .info_log("Logged INFO for user input".to_string());
            }
            Err(res) => {
                Self::send_response(&mut self.client.socket.as_ref().unwrap(), res);
            }
        }
    }

    fn handle_nick_msg(&mut self, data: NickMessage, clients: &ClientMap) {
        let clients_info_db = self.server.lock().unwrap().registered_clients.clone();
        match NickMessage::execute_nickmsg(
            clients,
            &mut self.logger,
            &data,
            self.client.password.clone(),
            &clients_info_db,
        ) {
            Ok(nick) => {
                self.client.nickname = nick;
                let reply = Self::response_from("RPL_NICKOK");
                Self::send_response(&mut self.client.socket.as_ref().unwrap(), reply);
            }
            Err(res) => {
                // TODO: see if i need to check if its a broadcast or not
                Self::send_response(&mut self.client.socket.as_ref().unwrap(), res);
            }
        }
    }

    fn handle_pass_msg(&mut self, data: PasswordMessage) {
        match PasswordMessage::execute_passmsg(
            &mut self.logger,
            &data,
            self.client.is_registered,
        ) {
            Ok(res) => {
                self.client.password = Some(res);
                let reply = Self::response_from("RPL_PASSOK");
                Self::send_response(&mut self.client.socket.as_ref().unwrap(), reply);
                self.logger
                    .info_log("Logged INFO for pasword input".to_string());
            }
            Err(err) => {
                Self::send_response(&mut self.client.socket.as_ref().unwrap(), err.name);
            }
        }
    }

    fn handle_join_msg(&mut self, data: JoinMessage) {
        if let Some(res) = JoinMessage::execute_joinmsg(
            &mut self.channels,
            &self.client.nickname,
            data,
            &self.server,
        ) {
            self.logger
                .info_log("Logged INFO for join input".to_string());
            Self::send_response(&mut self.client.socket.as_ref().unwrap(), res);
        }
    }

    fn build_client(&mut self, data: &UserMessage) {
        self.client.username = Some(data.username.to_owned());
        self.client.hostname = Some(data.hostname.to_owned());
        self.client.realname = Some(data.realname.to_owned());
        self.client.server = Some(data.servername.to_owned());
        self.client.is_registered = Some(true);
    }
}
