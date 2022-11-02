use crate::utils::message::{
    NickMessage, OperatorMessage, PasswordMessage, PrivateMessage, UserMessage,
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
    pub clients: HashMap<String, TcpStream>,
    pub stream: TcpStream,
    pub client_connection: Client,
}

impl ClientHandler {
    pub fn new(stream: TcpStream) -> Result<Self, Error> {
        let client_connection = Self::new_connection_from(stream.try_clone().unwrap());
        let clients = HashMap::new();
        let db = DatabaseManager::new();

        Ok(Self {
            db,
            clients,
            stream,
            client_connection,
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
        loop {
            self.db.start();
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
                        ServerMessage::Pass(data) => {
                            if PasswordMessage::validate_params_amount(data.params.to_owned())
                            {
                                let mut error = String::from("ERR_NEEDMOREPARAMS");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };

                            if let Some(true) = self.client_connection.is_registered {
                                let mut error = String::from("ERR_ALREADYREGISTRED");
                                error.push('\0');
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
                                let mut error = String::from("ERR_NONICKNAMEGIVEN");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };

                            if let Some(_pass) = &self.client_connection.password {
                                let nick = data.get_nickname().to_string();
                                self.client_connection.nickname = Some(nick);
                                println!("Nuevo nick seteado: {:?}", &self.client_connection.nickname);
                                let handle_nick = self.client_connection.nickname.to_owned();
                                if let Some(nick) = handle_nick {
                                    let socket = self.stream.try_clone().unwrap();
                                    let mut clients = clients.lock().unwrap();
                                    clients.insert(nick, socket);
                                }
                            } else {
                                let mut error = String::from("ERR_PASSNEEDEDFIRST");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }
                        }
                        ServerMessage::User(data) => {
                            if let Some(true) = self.client_connection.is_registered {
                                let mut error = String::from("ERR_ALREADYREGISTRED");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }
                            if UserMessage::validate_params_amount(data.params.to_owned()) {
                                let mut error = String::from("ERR_NEEDMOREPARAMS");
                                error.push('\0');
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
                            if OperatorMessage::validate_params_amount(data.params.to_owned())
                            {
                                let mut error = String::from("ERR_NEEDMOREPARAMS");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };
                            if let Some(false) = self.client_connection.is_registered {
                                let mut error = String::from("ERR_NOOPERHOST");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }

                            let user = data.user;
                            let pass = data.password;

                            if let Some(u) = self.client_connection.username.to_owned() {
                                println!("usuario ingresado: {} - usuario registrado: {}", user, u);
                                if user == u {
                                    if &Some(pass) != &self.client_connection.password {
                                        let mut error = String::from("ERR_PASSWDMISMATCH");
                                        error.push('\0');
                                        println!("{}", error);
                                        self.send_response(error);
                                        break;
                                    } else {
                                        self.client_connection.is_operator = Some(true);
                                        let mut res = String::from("RPL_YOUREOPER");
                                        res.push('\0');
                                        self.send_response(res);
                                        println!("Nuevo user como oper seteado");
                                        break;
                                    }
                                }
                            } else {
                                let mut error = String::from("ERR_NOOPERHOST");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }
                        }
                        ServerMessage::Join(data) => {
                            println!("command: {:?}", data.command);
                            println!("channels: {:?}", data.channels);
                            println!("params: {:?}", data.params);
                        }
                        // add new message from here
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

    pub fn send_response(&mut self, res: String) {
        self.stream.write_all(res.as_bytes()).unwrap()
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
}
