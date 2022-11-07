use crate::channel::Channel;
use crate::utils::message::{
    JoinMessage, NickMessage, NoticeMessage, OperatorMessage, PartMessage, PasswordMessage,
    PrivateMessage, QuitMessage, UserMessage, NamesMessage, ListMessage,
};
use crate::utils::{Message, ServerMessage};
use crate::{db::dbmanager::DatabaseManager, errors::error::Error, parser::parser};
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use std::{collections::HashMap, io::Write, net::TcpStream};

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
    pub channels: HashMap<String, Arc<Mutex<Channel>>>,
}

impl ClientHandler {
    pub fn new(
        stream: TcpStream,
        channels: &HashMap<String, Arc<Mutex<Channel>>>,
    ) -> Result<Self, Error> {
        let client_connection = Self::new_connection_from(stream.try_clone().unwrap());
        let db = DatabaseManager::new();

        Ok(Self {
            db,
            stream,
            client_connection,
            channels: channels.to_owned(),
        })
    }

    pub fn handle(&mut self, clients: Arc<Mutex<HashMap<String, TcpStream>>>) {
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
        loop {
            let message = parser::message_from(&mut reader);
            match message {
                Ok(data) => {
                    println!("Está entrando un nuevo mensaje");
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
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };

                            if let Some(true) = self.client_connection.is_registered {
                                let error = Self::response_from("ERR_ALREADYREGISTRED");
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };

                            let pass = data.password.to_owned();
                            self.client_connection.password = Some(pass);
                            println!("Nueva pass seteada: {:?}", &self.client_connection.password);
                        }
                        ServerMessage::Nick(data) => {
                            if NickMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NONICKNAMEGIVEN");
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };

                            if let Some(_pass) = &self.client_connection.password {
                                let nick = data.nickname.to_string();
                                self.client_connection.nickname = Some(nick);
                                println!(
                                    "Nuevo nick seteado: {:?}",
                                    &self.client_connection.nickname
                                );
                                let handle_nick = self.client_connection.nickname.to_owned();
                                if let Some(nick) = handle_nick {
                                    let socket = self.stream.try_clone().unwrap();
                                    let mut clients = clients.lock().unwrap();
                                    clients.insert(nick, socket);
                                }
                            } else {
                                let error = Self::response_from("ERR_PASSNEEDEDFIRST");
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }
                        }
                        ServerMessage::User(data) => {
                            if let Some(true) = self.client_connection.is_registered {
                                let error = Self::response_from("ERR_ALREADYREGISTRED");
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }
                            if UserMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }
                            self.client_connection.username = Some(data.username);
                            self.client_connection.hostname = Some(data.hostname);
                            self.client_connection.realname = Some(data.realname);
                            self.client_connection.server = Some(data.servername);
                            UserMessage::save_user(self);
                            self.client_connection.is_registered = Some(true);
                        }
                        ServerMessage::Operator(data) => {
                            if OperatorMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };
                            if let Some(false) = self.client_connection.is_registered {
                                let error = Self::response_from("ERR_NOOPERHOST");
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }

                            let user = data.user;
                            let pass = data.password;

                            if let Some(u) = self.client_connection.username.to_owned() {
                                println!("usuario ingresado: {} - usuario registrado: {}", user, u);
                                if user == u {
                                    if Some(pass) != self.client_connection.password {
                                        let error = Self::response_from("ERR_PASSWDMISMATCH");
                                        println!("{}", error);
                                        self.send_response(error);
                                        break;
                                    } else {
                                        self.client_connection.is_operator = Some(true);
                                        let res = Self::response_from("RPL_YOUREOPER");
                                        self.send_response(res);
                                        println!("Nuevo user como oper seteado");
                                        break;
                                    }
                                }
                            } else {
                                let error = Self::response_from("ERR_NOOPERHOST");
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }
                        }
                        ServerMessage::Join(data) => {
                            // For testing: creates a new channel called #foo
                            // to test this, send two JOIN messages, in the second
                            // one, the channel should exist
                            if let Some(c) = self.channels.get("#foo") {
                                let c = c.lock().unwrap();
                                println!("channel: {}, members: {:?}", c.topic, c.members);
                            } else {
                                self.channels.insert(
                                    "#foo".to_string(),
                                    Arc::new(Mutex::new(Channel::new(
                                        None,
                                        "#foo".to_string(),
                                        false,
                                    ))),
                                );
                                println!("cree nuevo cannal #foo");
                                self.channels.insert(
                                    "#bar".to_string(),
                                    Arc::new(Mutex::new(Channel::new(
                                        Some("test".to_owned()),
                                        "#foo".to_string(),
                                        true,
                                    ))),
                                );
                                println!("cree nuevo cannal #bar");
                            }
                            if JoinMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }
                            // TODO: fix can't use send_message
                            data.channels.iter().for_each(|(key, value)| {
                                if let Some(channel) = self.channels.get(key) {
                                    let mut channel = channel.lock().unwrap();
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
                                                        let res_msg =
                                                            format!("RPL_TOPIC {}", channel.topic);
                                                        let res = Self::response_from(&res_msg);
                                                        self.stream
                                                            .write_all(res.as_bytes())
                                                            .unwrap();
                                                    }
                                                } else {
                                                    let error =
                                                        Self::response_from("ERR_BADCHANNELKEY");
                                                    self.stream
                                                        .write_all(error.as_bytes())
                                                        .unwrap();
                                                }
                                            } else {
                                                // If no key was provided, we'll send bad channel key error as well
                                                let error =
                                                    Self::response_from("ERR_BADCHANNELKEY");
                                                self.stream.write_all(error.as_bytes()).unwrap();
                                            }
                                            println!("channel members: {:?}", channel.members);
                                        }
                                        None => {
                                            // Channel has no key
                                            if let Some(nick) = &self.client_connection.nickname {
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
                                } else {
                                    let error = Self::response_from("ERR_NOSUCHCHANNEL");
                                    self.stream.write_all(error.as_bytes()).unwrap();
                                }
                            });
                        }
                        ServerMessage::Part(data) => {
                            if PartMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                self.stream.write_all(error.as_bytes()).unwrap();
                                break;
                            }
                            data.channels.iter().for_each(|name| {
                                if let Some(channel) = self.channels.get(name) {
                                    let mut channel = channel.lock().unwrap();
                                    if let Some(nick) = &self.client_connection.nickname {
                                        if channel.members.contains(nick) {
                                            channel.remove(nick);
                                            return;
                                        }
                                        let error = Self::response_from("ERR_NOTONCHANNEL");
                                        self.stream.write_all(error.as_bytes()).unwrap();
                                        return;
                                    }
                                } else {
                                    let error = Self::response_from("ERR_NOSUCHCHANNEL");
                                    self.stream.write_all(error.as_bytes()).unwrap();
                                    return;
                                }
                            });
                        }
                        ServerMessage::List(data) => {
                            if ListMessage::validate_params_amount(data.params.to_owned()) {
                                let error = Self::response_from("ERR_NEEDMOREPARAMS");
                                self.stream.write_all(error.as_bytes()).unwrap();
                                break;
                            }

                            if let Some(cls) = &data.channels {
                                // TODO: improve parsing data so I can check by None in Option<>
                                if cls.len() == 1 && cls.contains(&"".to_string()) {
                                    let c = self.channels.keys().cloned().collect::<Vec<String>>();
                                    let res_msg= format!("RPL_LIST {:?}", c);
                                    let res = Self::response_from(&res_msg);
                                    self.stream.write_all(res.as_bytes()).unwrap();
                                    println!("Listing all channels: {:?}", c);
                                    break;
                                }
                                let mut channels_to_list = Vec::<String>::new();
                                self.channels.iter().for_each(|(key, _)| {
                                    if cls.contains(key) {
                                        channels_to_list.push(key.to_string())
                                    }
                                });
                                let res_msg= format!("RPL_LISTEND {:?}", channels_to_list);
                                let res = Self::response_from(&res_msg);
                                self.stream.write_all(res.as_bytes()).unwrap();
                                println!("Listing specific channels: {:?}", channels_to_list);
                                break;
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
                            println!("User has disconnected :(");
                            self.kill_connection(&mut clients);
                        }
                        ServerMessage::Names(data) => {
                            if let Some(cls) = &data.channels {
                                let mut chanmem_to_list: Vec<String> = vec![];
                                self.channels.iter().for_each(|(name, channel)|{
                                    let channel = channel.lock().unwrap();
                                    if cls.contains(name) {
                                        let mut name = name.to_string();
                                        name.push(' ');
                                        name.push_str(&channel.members.join(" "));
                                        chanmem_to_list.push(name);
                                        chanmem_to_list.push("|".to_string())
                                    }
                                });
                                let res = chanmem_to_list.join(" ");
                                let res = Self::response_from(&res);
                                self.stream.write_all(res.as_bytes()).unwrap();
                            } else {
                                let mut chan_members: Vec<String> = vec![];
                                self.channels.iter().for_each(|(name, channel)|{
                                    let channel = channel.lock().unwrap();
                                    let mut name = name.to_string();
                                    name.push(' ');
                                    name.push_str(&channel.members.join(" "));
                                    chan_members.push(name);
                                    chan_members.push("|".to_string());
                                });
                                let res = chan_members.join(" ");
                                let res = Self::response_from(&res);
                                self.stream.write_all(res.as_bytes()).unwrap();
                            }
                        }
                        _ => {
                            break;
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

    fn send_response(&mut self, res: String) {
        self.stream.write_all(res.as_bytes()).unwrap()
    }

    fn response_from(text: &str) -> String {
        let mut res = String::from(text);
        res.push('\0');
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