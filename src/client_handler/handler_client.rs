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
use crate::message::ServerMessage;
use crate::utils::constants::{CRLF, RPL_UMODE, RPL_YOUREOPER};
use crate::{db::dbmanager::DatabaseManager, errors::error::Error, parser};
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use std::{collections::HashMap, io::Write, net::TcpStream};

#[derive(Debug)]
pub struct Client {
    pub nickname: Option<String>,
    pub hostname: Option<String>,
    pub username: Option<String>,
    pub realname: Option<String>,
    pub server: Option<String>,
    pub password: Option<String>,
    pub is_registered: Option<bool>,
    pub is_operator: Option<bool>,
    pub is_away: Option<bool>,
    pub is_invisible: Option<bool>,
    pub is_server_notice_receiver: Option<bool>,
}
// pub struct ClientHandler<R: Write>
pub struct ClientHandler {
    pub db: DatabaseManager,
    pub logger: Logger,
    pub stream: TcpStream,
    pub client_connection: Client,
    pub channels: ChannelMap,
}

pub type ClientMap = Arc<Mutex<HashMap<String, TcpStream>>>;

pub type ClientMessageStatus = Arc<Mutex<HashMap<String, Option<String>>>>;

// impl<R: Write> Write for ClientHandler<R> {}

// impl<R: Write> ClientHandler<R> {
impl ClientHandler {
    pub fn new(stream: TcpStream, channels: ChannelMap) -> Result<Self, Error> {
        let client_connection = Self::new_client();
        let db = DatabaseManager::new();
        let logger = Logger::new();

        Ok(Self {
            db,
            logger,
            stream,
            client_connection,
            channels,
        })
    }

    pub fn handle(&mut self, clients: &ClientMap, clients_data: &ClientMessageStatus) -> bool {
        // TODO: Re-verify if continues are needed after executing each message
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
        println!("channels: {:?}", self.channels.lock().unwrap().keys());
        loop {
            let message = parser::message_from(&mut reader);
            match message {
                Ok(data) => {
                    println!("New message incoming");
                    match data {
                        ServerMessage::PrivMsg(data) => {
                            if let Err(error) = PrivateMessage::handle_privmsg(
                                clients,
                                data,
                                clients_data,
                                self.client_connection.nickname.clone(),
                                self.stream.try_clone().unwrap(),
                                self.channels.clone(),
                            ) {
                                self.logger.error_log(&error.name, error.message)
                            } else {
                                self.logger.info_log("OK_PRIVMSG".to_string());
                            }
                        }
                        ServerMessage::Notice(data) => {
                            NoticeMessage::handle_noticemsg(
                                clients,
                                data,
                                self.client_connection.nickname.clone(),
                            );
                        }
                        ServerMessage::Pass(data) => {
                            if let Some(res) = PasswordMessage::handle_passmsg(
                                &mut self.logger,
                                data,
                                self.client_connection.is_registered,
                            ) {
                                self.client_connection.password = Some(res.clone());
                                self.logger
                                    .info_log("Logged INFO for pasword input".to_string());
                                self.send_response(res.clone());
                            }
                        }
                        ServerMessage::Nick(data) => {
                            match NickMessage::handle_nickmsg(
                                clients,
                                &mut self.logger,
                                data,
                                self.client_connection.password.clone(),
                                self.stream.try_clone().unwrap(),
                            ) {
                                Ok(nick) => {
                                    self.client_connection.nickname = nick;
                                }
                                Err(res) => {
                                    self.send_response(res);
                                    continue;
                                }
                            }
                        }
                        ServerMessage::User(data) => {
                            match UserMessage::handle_usermsg(
                                &mut self.logger,
                                &data,
                                self.client_connection.is_registered,
                                &self.db,
                            ) {
                                Ok(is_oper) => {
                                    self.client_connection.is_operator = is_oper;
                                    self.build_client(data);
                                    UserMessage::save_user(
                                        self.client_connection.nickname.clone(),
                                        self.client_connection.hostname.clone(),
                                        self.client_connection.username.clone(),
                                        self.client_connection.realname.clone(),
                                        self.client_connection.server.clone(),
                                        self.client_connection.password.clone(),
                                        self.client_connection.is_operator,
                                        &self.db,
                                    );
                                    self.logger
                                        .info_log("Logged INFO for user input".to_string());
                                }
                                Err(res) => {
                                    self.send_response(res);
                                    continue;
                                }
                            }
                        }
                        ServerMessage::Operator(data) => {
                            match OperatorMessage::handle_opermsg(
                                &mut self.logger,
                                data,
                                self.client_connection.is_registered,
                                self.client_connection.username.clone(),
                                self.client_connection.password.clone(),
                            ) {
                                Ok(is_oper) => {
                                    self.client_connection.is_operator = is_oper;
                                    self.send_response(ClientHandler::response_from(RPL_YOUREOPER))
                                }
                                Err(res) => self.send_response(res),
                            }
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
                            if !PartMessage::handle_partmsg(
                                data,
                                self.channels.clone(),
                                &mut self.logger,
                                &mut self.stream.try_clone().unwrap(),
                                self.client_connection.nickname.clone().as_ref(),
                            ) {
                                continue;
                            }
                        }
                        ServerMessage::Invite(data) => {
                            if !InviteMessage::handle_invitemsg(
                                clients,
                                data,
                                self.channels.clone(),
                                &mut self.logger,
                                &mut self.stream.try_clone().unwrap(),
                                self.client_connection.nickname.clone().as_ref(),
                            ) {
                                continue;
                            }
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
                                data,
                                &mut self.logger,
                                self.client_connection.nickname.clone(),
                            ) {
                                self.db.stop();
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
                                    self.send_response(res_msg);
                                    self.logger.error_log(&error.name, error.message);
                                }
                            };
                        }
                        ServerMessage::Who(data) => {
                            if !WhoQueryMessage::handle_whomsg(
                                clients,
                                data,
                                &mut self.logger,
                                &mut self.stream.try_clone().unwrap(),
                            ) {
                                continue;
                            }
                        }
                        ServerMessage::WhoIs(data) => {
                            if !WhoIsQueryMessage::handle_whoismsg(
                                data,
                                &mut self.logger,
                                &mut self.stream.try_clone().unwrap(),
                                &self.db,
                            ) {
                                continue;
                            }
                        }
                        ServerMessage::Topic(data) => {
                            match TopicMessage::handle_topicmsg(
                                data,
                                self.client_connection.nickname.clone(),
                                self.channels.clone(),
                            ) {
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
                            ) {
                                Ok((is_invisible, is_server_notice, is_oper)) => {
                                    self.client_connection.is_invisible = is_invisible;
                                    self.client_connection.is_server_notice_receiver =
                                        is_server_notice;
                                    self.client_connection.is_operator = is_oper;
                                    self.logger.info_log(RPL_UMODE.to_string());
                                }
                                Err(res) => {
                                    self.send_response(res.name.clone());
                                    self.logger.error_log(&res.name, res.message);
                                }
                            }
                        }
                        ServerMessage::Kick(data) => {
                            KickMessage::handle_kickmsg(
                                data,
                                &mut self.logger,
                                self.channels.clone(),
                                &mut self.stream.try_clone().unwrap(),
                                &self.db,
                                self.client_connection.is_operator,
                            );
                        }
                        ServerMessage::Away(data) => {
                            let is_away = AwayMessage::handle_awaymsg(
                                data,
                                clients_data,
                                self.client_connection.nickname.clone(),
                            );
                            self.client_connection.is_away = is_away;
                        }
                    }
                }
                Err(_) => {
                    continue;
                }
            }
        }
        self.db.stop();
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

    fn build_client(&mut self, data: UserMessage) {
        self.client_connection.username = Some(data.username);
        self.client_connection.hostname = Some(data.hostname);
        self.client_connection.realname = Some(data.realname);
        self.client_connection.server = Some(data.servername);
        self.client_connection.is_registered = Some(true);
    }
}

impl Client {
    pub fn client_data_as_str(client: &Client) -> String {
        // TODO: add more info to response (I don't think we should show a clients pass)
        let mut res = String::new();
        if let Some(nick) = &client.nickname {
            let nick = format!("NICK: {},", nick);
            res.push_str(&nick);
        }
        if let Some(name) = &client.realname {
            let name = format!("REALNAME: {},", name);
            res.push_str(&name);
        }
        res.pop(); // get rid of new line that breaks reading res
        res
    }
}

#[cfg(test)]
mod handler_tests {
    use std::{
        collections::HashMap,
        io::Write,
        net::{TcpListener, TcpStream},
        sync::{Arc, Mutex},
    };

    use crate::{
        channel::Channel,
        mocks::{ClientMapMock, MockTcpStream},
        parser::command,
    };

    use super::{ClientHandler, ClientMessageStatus};

    #[test]
    fn test01() {
        let map = ClientMapMock::new();
        let stream = MockTcpStream::new();
        let map_data: ClientMessageStatus = Arc::new(Mutex::new(HashMap::new()));
        let mut bar = Channel::new(None, &"mickey_mouse".to_string());
        bar.topic = "this is a topic".to_string();

        let handler_channels = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));

        let mut stream = TcpStream::connect("0.0.0.0:8080").unwrap();

        stream.write_all(b"PASS password");

        let mut client_handler = ClientHandler::new(stream, handler_channels).unwrap();

        let can_handle = client_handler.handle(&map.clients, &map_data);

        println!("CAN HANDLE?: {}", can_handle);
    }
}
