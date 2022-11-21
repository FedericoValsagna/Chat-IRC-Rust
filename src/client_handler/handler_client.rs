use crate::channel::{Channel, ChannelMap};
use crate::logger::Logger;
use crate::message::channels::invite::InviteMessage;
use crate::message::channels::join::JoinMessage;
use crate::message::channels::list::ListMessage;
use crate::message::channels::part::PartMessage;
use crate::message::communication::notice_msg::NoticeMessage;
use crate::message::communication::priv_msg::PrivateMessage;
use crate::message::connection::nick::NickMessage;
use crate::message::connection::oper::OperatorMessage;
use crate::message::connection::password::PasswordMessage;
use crate::message::connection::quit::QuitMessage;
use crate::message::connection::user::UserMessage;
use crate::message::info::who::WhoQueryMessage;
use crate::message::info::whois::WhoIsQueryMessage;
use crate::message::{Message, ServerMessage};
use crate::utils::constants::CRLF;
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
    pub socket: Option<TcpStream>,
    pub is_registered: Option<bool>,
    pub is_operator: Option<bool>,
}

pub struct ClientHandler {
    pub db: DatabaseManager,
    pub logger: Logger,
    pub stream: TcpStream,
    pub client_connection: Client,
    pub channels: ChannelMap,
}

pub type ClientMap = Arc<Mutex<HashMap<String, TcpStream>>>;

impl ClientHandler {
    pub fn new(stream: TcpStream, channels: ChannelMap) -> Result<Self, Error> {
        let client_connection = Self::new_connection_from(stream.try_clone().unwrap());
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

    pub fn handle(&mut self, clients: &ClientMap) {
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
                            let clients = clients.lock().unwrap();
                            PrivateMessage::send_message(
                                &self.client_connection.nickname,
                                data.recievers,
                                data.text,
                                &clients,
                            );
                        }
                        ServerMessage::Notice(data) => {
                            let clients = clients.lock().unwrap();
                            NoticeMessage::send_message(
                                &self.client_connection.nickname,
                                data.recievers,
                                data.text,
                                &clients,
                            );
                        }
                        ServerMessage::Pass(data) => {
                            if PasswordMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                self.send_response(&error);
                                self.logger
                                    .error_log(error, "Logged ERROR in pasword input".to_string());
                                continue;
                            };

                            if let Some(true) = self.client_connection.is_registered {
                                let error = Self::response_from("ERR_ALREADYREGISTRED");
                                self.send_response(&error);
                                self.logger
                                    .error_log(error, "Logged ERROR in pasword input".to_string());
                                continue;
                            };

                            let pass = data.password.to_owned();
                            self.client_connection.password = Some(pass);
                            self.logger
                                .info_log("Logged INFO for pasword input".to_string());
                        }
                        ServerMessage::Nick(data) => {
                            if NickMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NONICKNAMEGIVEN");
                                self.send_response(&error);
                                self.logger
                                    .error_log(error, "Logged ERROR in nick input".to_string());
                                continue;
                            };

                            if let Some(_pass) = &self.client_connection.password {
                                let nick = data.nickname.to_string();
                                self.client_connection.nickname = Some(nick);
                                let handle_nick = self.client_connection.nickname.to_owned();
                                if let Some(nick) = handle_nick {
                                    let socket = self.stream.try_clone().unwrap();
                                    let mut clients = clients.lock().unwrap();
                                    clients.insert(nick, socket);
                                    self.logger
                                        .info_log("Logged INFO for nick input".to_string());
                                }
                            } else {
                                let error = Self::response_from("ERR_PASSNEEDEDFIRST");
                                self.send_response(&error);
                                self.logger
                                    .error_log(error, "Logged ERROR for nick input".to_string());
                                continue;
                            }
                        }
                        ServerMessage::User(data) => {
                            if let Some(true) = self.client_connection.is_registered {
                                let error = Self::response_from("ERR_ALREADYREGISTRED");
                                self.send_response(&error);
                                self.logger
                                    .error_log(error, "Logged ERROR for user input".to_string());
                                continue;
                            }
                            if UserMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                self.send_response(&error);
                                self.logger
                                    .error_log(error, "Logged ERROR for user input".to_string());
                                continue;
                            }
                            self.client_connection.username = Some(data.username);
                            self.client_connection.hostname = Some(data.hostname);
                            self.client_connection.realname = Some(data.realname);
                            self.client_connection.server = Some(data.servername);
                            UserMessage::save_user(self);
                            self.client_connection.is_registered = Some(true);
                            self.logger
                                .info_log("Logged INFO for user input".to_string());
                        }
                        ServerMessage::Operator(data) => {
                            if OperatorMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                self.send_response(&error);
                                self.logger.error_log(
                                    error,
                                    "Logged ERROR for operator input".to_string(),
                                );
                                continue;
                            };
                            if let Some(false) = self.client_connection.is_registered {
                                let error = Self::response_from("ERR_NOOPERHOST");
                                self.send_response(&error);
                                self.logger.error_log(
                                    error,
                                    "Logged ERROR for operator input".to_string(),
                                );
                                continue;
                            }

                            let user = data.user;
                            let pass = data.password;

                            if let Some(u) = self.client_connection.username.to_owned() {
                                if user == u {
                                    if Some(pass) != self.client_connection.password {
                                        let error = Self::response_from("ERR_PASSWDMISMATCH");
                                        self.send_response(&error);
                                        self.logger.error_log(
                                            error,
                                            "Logged ERROR for operator input".to_string(),
                                        );
                                        continue;
                                    } else {
                                        self.client_connection.is_operator = Some(true);
                                        let res = Self::response_from("RPL_YOUREOPER");
                                        self.send_response(&res);
                                        self.logger
                                            .info_log("Logged INFO for operator input".to_string());
                                        continue;
                                    }
                                }
                            } else {
                                let error = Self::response_from("ERR_NOOPERHOST");
                                self.send_response(&error);
                                self.logger.error_log(
                                    error,
                                    "Logged ERROR for operator input".to_string(),
                                );
                                continue;
                            }
                        }
                        ServerMessage::Join(data) => {
                            // For testing: creates a new channel called #foo
                            // to test this, send two JOIN messages, in the second
                            // one, the channel should exist
                            let mut handler_channels = self.channels.lock().unwrap();
                            if handler_channels.get("#foo").is_none() {
                                handler_channels.insert(
                                    "#foo".to_string(),
                                    Some(Channel::new(None, "#foo".to_string(), false)),
                                );
                                println!("New channel created #foo");
                            }
                            if handler_channels.get("#bar").is_none() {
                                handler_channels.insert(
                                    "#bar".to_string(),
                                    Some(Channel::new(
                                        Some("test".to_owned()),
                                        "#foo".to_string(),
                                        true,
                                    )),
                                );
                                println!("New channel created #bar");
                            }
                            if JoinMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                self.stream.write_all(error.as_bytes()).unwrap();
                                self.logger
                                    .error_log(error, "Logged ERROR for join input".to_string());
                                break;
                            }
                            // TODO: fix can't use send_message
                            data.channels.iter().for_each(|(key, value)| {
                                if let Some(c) = handler_channels.get_mut(key) {
                                    if let Some(channel) = c {
                                        if channel.is_invite_only {
                                            let error = Self::response_from("ERR_INVITEONLYCHAN");
                                            self.stream.write_all(error.as_bytes()).unwrap();
                                            self.logger.error_log(
                                                error,
                                                "Logged ERROR for join input".to_string(),
                                            );
                                            return;
                                        }
                                        match &channel.key {
                                            Some(k) => {
                                                // if channel has a key, check if the passed key is correct
                                                // if its correct, add the client to the channel, otherwise send error
                                                if let Some(received_value) = value {
                                                    if k == received_value {
                                                        if let Some(nick) =
                                                            &self.client_connection.nickname
                                                        {
                                                            if channel.members.contains(nick) {
                                                                return;
                                                            }
                                                            channel.add(nick);
                                                            let res_msg = format!(
                                                                "RPL_TOPIC {}",
                                                                channel.topic
                                                            );
                                                            let res = Self::response_from(&res_msg);
                                                            self.stream
                                                                .write_all(res.as_bytes())
                                                                .unwrap();
                                                            self.logger.info_log(
                                                                "Logged INFO for join input"
                                                                    .to_string(),
                                                            );
                                                        }
                                                    } else {
                                                        let error = Self::response_from(
                                                            "ERR_BADCHANNELKEY",
                                                        );
                                                        self.stream
                                                            .write_all(error.as_bytes())
                                                            .unwrap();
                                                        self.logger.error_log(
                                                            error,
                                                            "Logged ERROR for join input"
                                                                .to_string(),
                                                        );
                                                    }
                                                } else {
                                                    // If no key was provided, we'll send bad channel key error as well
                                                    let error =
                                                        Self::response_from("ERR_BADCHANNELKEY");
                                                    self.stream
                                                        .write_all(error.as_bytes())
                                                        .unwrap();
                                                    self.logger.error_log(
                                                        error,
                                                        "Logged ERROR for join input".to_string(),
                                                    );
                                                }
                                                println!("channel members: {:?}", channel.members);
                                            }
                                            None => {
                                                // Channel has no key
                                                if let Some(nick) = &self.client_connection.nickname
                                                {
                                                    if channel.members.contains(nick) {
                                                        return;
                                                    }
                                                    channel.add(nick);
                                                    println!(
                                                        "members after add: {:?}",
                                                        channel.members
                                                    );
                                                    let res_msg =
                                                        format!("RPL_TOPIC {}", channel.topic);
                                                    let res = Self::response_from(&res_msg);
                                                    self.stream.write_all(res.as_bytes()).unwrap();
                                                    self.logger.info_log(
                                                        "Logged INFO for join input".to_string(),
                                                    );
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    let error = Self::response_from("ERR_NOSUCHCHANNEL");
                                    self.stream.write_all(error.as_bytes()).unwrap();
                                    self.logger.error_log(
                                        error,
                                        "Logged ERROR for join input".to_string(),
                                    );
                                }
                            });
                        }
                        ServerMessage::Part(data) => {
                            let mut handler_channels = self.channels.lock().unwrap();
                            if PartMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                self.stream.write_all(error.as_bytes()).unwrap();
                                self.logger
                                    .error_log(error, "Logged ERROR for part input".to_string());
                                continue;
                            }
                            data.channels.iter().for_each(|name| {
                                if let Some(c) = &mut handler_channels.get_mut(name) {
                                    if let Some(channel) = c {
                                        if let Some(nick) = &self.client_connection.nickname {
                                            if channel.members.contains(nick) {
                                                channel.remove(nick);
                                                self.logger.info_log(
                                                    "Logged INFO for part input".to_string(),
                                                );
                                                return;
                                            }
                                            let error = Self::response_from("ERR_NOTONCHANNEL");
                                            self.stream.write_all(error.as_bytes()).unwrap();
                                            self.logger.error_log(
                                                error,
                                                "Logged ERROR for part input".to_string(),
                                            );
                                        }
                                    }
                                } else {
                                    let error = Self::response_from("ERR_NOSUCHCHANNEL");
                                    self.stream.write_all(error.as_bytes()).unwrap();
                                    self.logger.error_log(
                                        error,
                                        "Logged ERROR for part input".to_string(),
                                    );
                                }
                            });
                        }
                        ServerMessage::Invite(data) => {
                            let mut channels_lock = self.channels.lock().unwrap();

                            if InviteMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                self.stream.write_all(error.as_bytes()).unwrap();
                                self.logger
                                    .error_log(error, "Logged ERROR for invite input".to_string());
                                continue;
                            }
                            let clients_lock = clients.lock().unwrap();
                            if let Some(client_inviter_nickname) = &self.client_connection.nickname
                            {
                                if !clients_lock.contains_key(client_inviter_nickname) {
                                    let error = Self::response_from("ERR_NOSUCHNICK");
                                    self.stream.write_all(error.as_bytes()).unwrap();
                                    self.logger.error_log(
                                        error,
                                        "Logged ERROR for invite input".to_string(),
                                    );
                                    continue;
                                }
                            } else {
                                let error = Self::response_from("ERR_NOSUCHNICK");
                                self.stream.write_all(error.as_bytes()).unwrap();
                                self.logger
                                    .error_log(error, "Logged ERROR for invite input".to_string());
                                continue;
                            }
                            if !clients_lock.contains_key(&data.nickname) {
                                let error = Self::response_from("ERR_NOSUCHNICK");
                                self.stream.write_all(error.as_bytes()).unwrap();
                                self.logger
                                    .error_log(error, "Logged ERROR for invite input".to_string());
                                continue;
                            }
                            if let Some(option_channel) = channels_lock.get_mut(&data.channel) {
                                if let Some(channel) = option_channel {
                                    println!("CHANNEL: {:?}", channel.members);
                                    if let Some(client_inviter_nickname) =
                                        &self.client_connection.nickname
                                    {
                                        if !channel.members.contains(client_inviter_nickname) {
                                            let error = Self::response_from("ERR_NOTONCHANNEL");
                                            self.stream.write_all(error.as_bytes()).unwrap();
                                            self.logger.error_log(
                                                error,
                                                "Logged ERROR for invite input".to_string(),
                                            );
                                            continue;
                                        }
                                    } else {
                                        let error = Self::response_from("ERR_NOSUCHNICK");
                                        self.stream.write_all(error.as_bytes()).unwrap();
                                        self.logger.error_log(
                                            error,
                                            "Logged ERROR for invite input".to_string(),
                                        );
                                        continue;
                                    }
                                    if channel.is_invite_only {
                                        if let Some(false) = self.client_connection.is_operator {
                                            let error = Self::response_from("ERR_CHANOPRIVSNEEDED");
                                            self.stream.write_all(error.as_bytes()).unwrap();
                                            self.logger.error_log(
                                                error,
                                                "Logged ERROR for invite input".to_string(),
                                            );
                                            continue;
                                        }
                                    }
                                    if channel.members.contains(&data.nickname) {
                                        let error = Self::response_from("ERR_USERONCHANNEL");
                                        self.stream.write_all(error.as_bytes()).unwrap();
                                        self.logger.error_log(
                                            error,
                                            "Logged ERROR for invite input".to_string(),
                                        );
                                        continue;
                                    }

                                    println!("ADDING TO EXISTING CHANNELS");

                                    channel.add(&data.nickname);
                                    let res_msg = "RPL_INVITING";
                                    let res = Self::response_from(res_msg);
                                    self.stream.write_all(res.as_bytes()).unwrap();
                                    self.logger
                                        .info_log("Logged INFO for invite input".to_string());
                                    continue;
                                } else {
                                    println!("CREATING NONEXISTANT CHANNEL");

                                    channels_lock.insert(
                                        data.channel.clone(),
                                        Some(Channel::new(None, data.channel.clone(), false)),
                                    );

                                    if let Some(Some(channel)) =
                                        channels_lock.get_mut(&data.channel)
                                    {
                                        if let Some(nickname) = &self.client_connection.nickname {
                                            channel.add(nickname);
                                        }
                                        channel.add(&data.nickname);

                                        let res_msg = "RPL_INVITING";
                                        let res = Self::response_from(res_msg);
                                        self.stream.write_all(res.as_bytes()).unwrap();
                                        self.logger
                                            .info_log("Logged INFO for invite input".to_string());
                                        continue;
                                    }
                                }
                            } else {
                                channels_lock.insert(
                                    data.channel.clone(),
                                    Some(Channel::new(None, data.channel.clone(), false)),
                                );

                                if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
                                    if let Some(nickname) = &self.client_connection.nickname {
                                        channel.add(nickname);
                                    }
                                    channel.add(&data.nickname);

                                    let res_msg = "RPL_INVITING";
                                    let res = Self::response_from(res_msg);
                                    self.stream.write_all(res.as_bytes()).unwrap();
                                    self.logger
                                        .info_log("Logged INFO for invite input".to_string());
                                    continue;
                                }
                            }
                        }
                        ServerMessage::List(data) => {
                            if ListMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                self.stream.write_all(error.as_bytes()).unwrap();
                                self.logger
                                    .error_log(error, "Logged ERROR for list input".to_string());
                                continue;
                            }

                            let channels = self.channels.lock().unwrap();
                            if let Some(cls) = &data.channels {
                                // TODO: improve parsing data so I can check by None in Option<>
                                if cls.len() == 1 && cls.contains(&"".to_string()) {
                                    let c = channels.keys().cloned().collect::<Vec<String>>();
                                    let res_msg = format!("RPL_LIST {:?}", c);
                                    let res = Self::response_from(&res_msg);
                                    self.stream.write_all(res.as_bytes()).unwrap();
                                    println!("Listing all channels: {:?}", c);
                                    self.logger
                                        .info_log("Logged INFO for list input".to_string());
                                    continue;
                                }
                                let mut channels_to_list = Vec::<String>::new();
                                channels.iter().for_each(|(key, _)| {
                                    if cls.contains(key) {
                                        channels_to_list.push(key.to_string())
                                    }
                                });
                                let res_msg = format!("RPL_LISTEND {:?}", channels_to_list);
                                let res = Self::response_from(&res_msg);
                                self.stream.write_all(res.as_bytes()).unwrap();
                                self.logger
                                    .info_log("Logged INFO for list input".to_string());
                                continue;
                            }
                        }
                        // add new message from here
                        ServerMessage::Quit(data) => {
                            let mut clients = clients.lock().unwrap();
                            QuitMessage::send_message(
                                &self.client_connection.nickname,
                                data.quit,
                                &clients,
                            );
                            self.kill_connection(&mut clients);
                            self.logger
                                .info_log("Logged INFO for quit input".to_string());
                        }
                        ServerMessage::Names(data) => {
                            let channels = self.channels.lock().unwrap();
                            if let Some(cls) = &data.channels {
                                let mut chanmem_to_list: Vec<String> = vec![];
                                chanmem_to_list.push(String::from("RPL_NAMREPLY"));
                                channels.iter().for_each(|(name, channel)| {
                                    if let Some(channel) = channel {
                                        if cls.contains(name) {
                                            let mut name = name.to_string();
                                            name.push(' ');
                                            name.push_str(&channel.members.join(" "));
                                            chanmem_to_list.push(name);
                                            chanmem_to_list.push("|".to_string())
                                        }
                                    }
                                });
                                let res = chanmem_to_list.join(" ");
                                let res = Self::response_from(&res);
                                self.stream.write_all(res.as_bytes()).unwrap();
                                self.logger
                                    .info_log("Logged INFO for names input".to_string());
                            } else {
                                let mut chan_members: Vec<String> = vec![];
                                chan_members.push(String::from("RPL_NAMREPLY "));
                                channels.iter().for_each(|(name, channel)| {
                                    if let Some(channel) = channel {
                                        let mut name = name.to_string();
                                        name.push(' ');
                                        name.push_str(&channel.members.join(" "));
                                        chan_members.push(name);
                                        chan_members.push("|".to_string());
                                    }
                                });
                                let res = chan_members.join(" ");
                                let res = Self::response_from(&res);
                                self.stream.write_all(res.as_bytes()).unwrap();
                                self.logger
                                    .info_log("Logged names for quit input".to_string());
                            }
                        }
                        ServerMessage::Who(data) => {
                            let users = WhoQueryMessage::get_users_from_query(&data.query, clients);
                            let res = WhoQueryMessage::build_response(users);
                            let res = Self::response_from(&res);
                            if let Err(e) = self.stream.write_all(res.as_bytes()) {
                                self.logger.error_log(
                                    e.to_string(),
                                    "Logged INFO for who input".to_string(),
                                );
                                continue;
                            }
                        }
                        ServerMessage::WhoIs(data) => {
                            if WhoIsQueryMessage::validate_params_amount(data.params) {
                                let res = Self::response_from("ERR_NONICKNAMEGIVEN");
                                if let Err(e) = self.stream.write_all(res.as_bytes()) {
                                    self.logger.error_log(
                                        e.to_string(),
                                        "Logged INFO for who input".to_string(),
                                    );
                                    continue;
                                }
                            }
                            // TODO: add ERR_NOSUCHNICK & ERR_NOSUCHSERVER
                            if let Some(nicks) = data.nickmasks {
                                if let Ok(db_sender) = self.db.sender.lock() {
                                    if let Some(res) =
                                        WhoIsQueryMessage::get_info_from(nicks, db_sender)
                                    {
                                        let client_data =
                                            WhoIsQueryMessage::build_client_response_from(res);
                                        let res = Self::response_from(&client_data);
                                        if let Err(err) = self.stream.write_all(res.as_bytes()) {
                                            self.logger.error_log(
                                                err.to_string(),
                                                "Logged INFO for who input".to_string(),
                                            );
                                            continue;
                                        }
                                    } else {
                                        let res = Self::response_from("ERR_NOSUCHNICK");
                                        if let Err(e) = self.stream.write_all(res.as_bytes()) {
                                            self.logger.error_log(
                                                e.to_string(),
                                                "Logged INFO for who input".to_string(),
                                            );
                                            continue;
                                        }
                                    };
                                }
                            }
                        }
                        ServerMessage::Nicknames(_data) => {
                            let clients = clients.lock().unwrap();
                            let mut nicknames_list: Vec<String> = vec![];
                            nicknames_list.push(String::from("RPL_NICKNAMES"));
                            clients.iter().for_each(|(nickname, _)| {
                                nicknames_list.push(nickname.to_string());
                            });
                            let res = nicknames_list.join(" ");
                            let res = Self::response_from(&res);
                            self.stream.write_all(res.as_bytes()).unwrap();
                            self.logger
                                .info_log("Logged INFO for nicknames input".to_string());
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
    }

    fn send_response(&mut self, res: &str) {
        self.stream.write_all(res.as_bytes()).unwrap()
    }

    fn response_from(text: &str) -> String {
        let mut res = String::from(text);
        res.push_str(CRLF);
        res
    }

    fn new_connection_from(stream: TcpStream) -> Client {
        Client {
            nickname: None,
            hostname: None,
            username: None,
            realname: None,
            server: None,
            password: None,
            socket: Some(stream),
            is_registered: Some(false),
            is_operator: Some(false),
        }
    }

    fn kill_connection(&mut self, clients: &mut HashMap<String, TcpStream>) {
        let _stream_killed = self.stream.shutdown(std::net::Shutdown::Both);
        if let Some(nick) = &self.client_connection.nickname {
            clients.remove(nick);
        }
        self.db.stop();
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
            let name = format!("REALNAME: {}", name);
            res.push_str(&name);
        }
        res.pop(); // get rid of new line that breaks reading res
        res
    }
}
