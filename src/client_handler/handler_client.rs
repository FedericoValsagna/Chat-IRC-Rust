use crate::channel::{Channel, ChannelMap};
use crate::message::channels::invite::InviteMessage;
use crate::message::channels::join::JoinMessage;
use crate::message::channels::list::ListMessage;
use crate::message::channels::names::NamesMessage;
use crate::message::channels::part::PartMessage;
use crate::message::communication::{notice_msg::NoticeMessage, priv_msg::PrivateMessage};
use crate::message::connection::{
    nick::NickMessage, oper::OperatorMessage, password::PasswordMessage, quit::QuitMessage,
    user::UserMessage,
};
use crate::message::info::who::WhoQueryMessage;
use crate::message::info::whois::WhoIsQueryMessage;
use crate::message::{Message, ServerMessage};
use crate::{db::dbmanager::DatabaseManager, errors::error::Error, parser::parser_file};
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
    pub stream: TcpStream,
    pub client_connection: Client,
    pub channels: ChannelMap,
}

pub type ClientMap = Arc<Mutex<HashMap<String, TcpStream>>>;

impl ClientHandler {
    pub fn new(stream: TcpStream, channels: ChannelMap) -> Result<Self, Error> {
        let client_connection = Self::new_connection_from(stream.try_clone().unwrap());
        let db = DatabaseManager::new();

        Ok(Self {
            db,
            stream,
            client_connection,
            channels,
        })
    }

    pub fn handle(&mut self, clients: ClientMap) {
        println!("Contraseña actual: {:?}", self.client_connection.password);
        println!("Nickname actual: {:?}", self.client_connection.nickname);
        println!(
            "User actual: {:?}, {:?}, {:?}, {:?}",
            self.client_connection.realname,
            self.client_connection.hostname,
            self.client_connection.server,
            self.client_connection.username
        );
        let mut reader = BufReader::new(self.stream.try_clone().unwrap());
        self.db.start_write();
        println!("channels: {:?}", self.channels.lock().unwrap().keys());
        loop {
            let message = parser_file::message_from(&mut reader);
            match message {
                Ok(data) => {
                    println!("Está entrando un nuevo mensaje");
                    match data {
                        ServerMessage::PrivMsg(data) => {
                            PrivateMessage::handle_privmsg(&clients, self, data);
                            continue;
                        }
                        ServerMessage::Notice(data) => {
                            NoticeMessage::handle_noticemsg(&clients, self, data);
                            continue;
                        }
                        ServerMessage::Pass(data) => {
                            if let Some(pass) = PasswordMessage::handle_passmsg(self, data) {
                                self.client_connection.password = Some(pass);
                                println!(
                                    "Nueva pass seteada: {:?}",
                                    self.client_connection.password
                                );
                            } else {
                                continue;
                            }
                        }
                        ServerMessage::Nick(data) => {
                            NickMessage::handle_nickmsg(&clients, self, data);
                            continue;
                        }
                        ServerMessage::User(data) => {
                            UserMessage::handle_usermsg(self, data);
                            continue;
                        }
                        ServerMessage::Operator(data) => {
                            OperatorMessage::handle_opermsg(self, data);
                            continue;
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
                                println!("cree nuevo cannal #foo");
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
                                println!("cree nuevo cannal #bar");
                            }
                            if JoinMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                println!("{}", error);
                                self.stream.write_all(error.as_bytes()).unwrap();
                                break;
                            }
                            // TODO: fix can't use send_message
                            data.channels.iter().for_each(|(key, value)| {
                                if let Some(c) = handler_channels.get_mut(key) {
                                    if let Some(channel) = c {
                                        if channel.is_invite_only {
                                            let error = Self::response_from("ERR_INVITEONLYCHAN");
                                            self.stream.write_all(error.as_bytes()).unwrap();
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
                                                        }
                                                    } else {
                                                        let error = Self::response_from(
                                                            "ERR_BADCHANNELKEY",
                                                        );
                                                        self.stream
                                                            .write_all(error.as_bytes())
                                                            .unwrap();
                                                    }
                                                } else {
                                                    // If no key was provided, we'll send bad channel key error as well
                                                    let error =
                                                        Self::response_from("ERR_BADCHANNELKEY");
                                                    self.stream
                                                        .write_all(error.as_bytes())
                                                        .unwrap();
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
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    let error = Self::response_from("ERR_NOSUCHCHANNEL");
                                    self.stream.write_all(error.as_bytes()).unwrap();
                                }
                            });
                        }
                        ServerMessage::Part(data) => {
                            PartMessage::handle_partmsg(self, data);
                            continue;
                        }
                        ServerMessage::Invite(data) => {
                            InviteMessage::handle_invitemsg(&clients, self, data);
                            continue;
                        }
                        ServerMessage::List(data) => {
                            ListMessage::handle_listmsg(self, data);
                            continue;
                        }
                        // add new message from here
                        ServerMessage::Quit(data) => {
                            QuitMessage::handle_quitmsg(&clients, self, data);
                        }
                        ServerMessage::Names(data) => {
                            NamesMessage::handle_namesmsg(self, data);
                            continue;
                        }
                        ServerMessage::Who(data) => {
                            WhoQueryMessage::handle_whomsg(&clients, self, data);
                            continue;
                        }
                        ServerMessage::WhoIs(data) => {
                            WhoIsQueryMessage::handle_whoismsg(self, data);
                            continue;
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
                            continue;
                        }
                    }
                }
                Err(_) => {
                    continue;
                }
            }
        }
        self.db.stop();
    }

    pub fn send_response(&mut self, res: String) {
        self.stream.write_all(res.as_bytes()).unwrap()
    }

    pub fn response_from(text: &str) -> String {
        let mut res = String::from(text);
        res.push('\0');
        res
    }

    pub fn new_connection_from(stream: TcpStream) -> Client {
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
}

impl Client {
    pub fn client_data_as_str(client: &Client) -> String {
        // TODO: add more info to response (I don't think we should show a clients pass)
        let mut res = String::from("");
        if let Some(nick) = &client.nickname {
            let nick = format!("NICK: {}", nick);
            res.push_str(&nick);
        }
        if let Some(name) = &client.realname {
            let name = format!("REALNAME: {}\n", name);
            res.push_str(&name);
        }
        res
    }
}
