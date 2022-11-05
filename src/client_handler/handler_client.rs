use crate::utils::message::{
    NickMessage, OperatorMessage, PasswordMessage, PrivateMessage, UserMessage, NoticeMessage, QuitMessage,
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
    db: DatabaseManager,
    clients: HashMap<String, TcpStream>,
    stream: TcpStream,
    client_connection: Client,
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
        println!("Contraseña actual: {:?}", self.get_password());
        println!("Nickname actual: {:?}", self.get_nickname());
        println!(
            "User actual: {:?}, {:?}, {:?}, {:?}",
            self.get_realname(),
            self.client_connection.hostname,
            self.client_connection.server,
            self.client_connection.username
        );
        let mut reader = BufReader::new(self.get_stream());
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
                                self.get_nickname(),
                                data.recievers,
                                data.text,
                                &clients,
                            );
                        }
                        ServerMessage::Notice(data) => {
                            let clients = clients.lock().unwrap();
                            NoticeMessage::send_message(
                                self.get_nickname(),
                                data.recievers,
                                data.text,
                                &clients,
                            );
                        }
                        ServerMessage::Pass(data) => {
                            if PasswordMessage::validate_params_amount(data.get_params().to_owned())
                            {
                                let mut error = String::from("ERR_NEEDMOREPARAMS");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };

                            if let Some(true) = self.is_registered() {
                                let mut error = String::from("ERR_ALREADYREGISTRED");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };

                            let pass = data.get_params().to_owned().pop().unwrap();
                            self.set_new_pass(pass);
                            println!("Nueva pass seteada: {:?}", self.get_password());
                        }
                        ServerMessage::Nick(data) => {
                            if NickMessage::validate_params_amount(data.get_params().to_owned()) {
                                let mut error = String::from("ERR_NONICKNAMEGIVEN");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };

                            if let Some(_pass) = self.get_password() {
                                let nick = data.get_nickname().to_string();
                                self.set_new_nickname(nick);
                                println!("Nuevo nick seteado: {:?}", self.get_nickname());
                                let handle_nick = self.get_nickname().to_owned();
                                if let Some(nick) = handle_nick {
                                    let socket = self.get_stream().try_clone().unwrap();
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
                            if let Some(true) = self.is_registered() {
                                let mut error = String::from("ERR_ALREADYREGISTRED");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }
                            if UserMessage::validate_params_amount(data.get_params().to_owned()) {
                                let mut error = String::from("ERR_NEEDMOREPARAMS");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }
                            self.set_new_username(data.username);
                            self.set_new_hostname(data.hostname);
                            self.set_new_realname(data.realname);
                            self.set_new_servername(data.servername);
                            UserMessage::save_user(self);
                            self.register_client();
                        }
                        ServerMessage::Operator(data) => {
                            if OperatorMessage::validate_params_amount(data.get_params().to_owned())
                            {
                                let mut error = String::from("ERR_NEEDMOREPARAMS");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            };
                            if let Some(false) = self.is_registered() {
                                let mut error = String::from("ERR_NOOPERHOST");
                                error.push('\0');
                                println!("{}", error);
                                self.send_response(error);
                                break;
                            }

                            let pass = data.get_params()[1].to_owned();
                            let user = data.get_params()[0].to_owned();

                            if let Some(u) = self.get_user().to_owned() {
                                println!("usuario ingresado: {} - usuario registrado: {}", user, u);
                                if user == u {
                                    if &Some(pass) != self.get_password() {
                                        let mut error = String::from("ERR_PASSWDMISMATCH");
                                        error.push('\0');
                                        println!("{}", error);
                                        self.send_response(error);
                                        break;
                                    } else {
                                        self.set_new_oper_user();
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
                        ServerMessage::Quit(data) => {
                            if QuitMessage::validate_params_amount(data.get_params().to_owned()) {
                                let clients = clients.lock().unwrap();
                                QuitMessage::send_message(
                                    self.get_nickname(),
                                    data.quit,
                                    &clients,
                                );
                                println!("User has disconnected :(");
                                Self::kill_connection(self);
                            } else {
                                let clients = clients.lock().unwrap();
                                QuitMessage::send_message(
                                    self.get_nickname(),
                                    "The user has disconnected from chat".to_string(),
                                    &clients,
                                );
                                println!("hola soy un quitmsg");
                                Self::kill_connection(self);
                            }
                        }
                        _ => {
                            // TODO: add different msg implementations, use PrivMsg as guide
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

    pub fn get_stream(&self) -> TcpStream {
        self.stream.try_clone().unwrap()
    }

    pub fn get_clients(&mut self) -> &mut HashMap<String, TcpStream> {
        &mut self.clients
    }

    pub fn get_db(&mut self) -> &mut DatabaseManager {
        &mut self.db
    }

    pub fn get_client_socket_by_nick(&self, nick: &str) -> Option<&TcpStream> {
        self.clients.get(nick)
    }

    pub fn get_client(&self) -> &Client {
        &self.client_connection
    }

    pub fn get_password(&self) -> &Option<String> {
        &self.client_connection.password
    }

    pub fn get_user(&self) -> &Option<String> {
        &self.client_connection.username
    }

    pub fn get_nickname(&self) -> &Option<String> {
        &self.client_connection.nickname
    }

    pub fn get_realname(&self) -> &Option<String> {
        &self.client_connection.realname
    }

    pub fn set_new_pass(&mut self, new_pass: String) {
        self.client_connection.password = Some(new_pass);
    }

    pub fn set_new_username(&mut self, username: String) {
        self.client_connection.username = Some(username);
    }

    pub fn set_new_realname(&mut self, realname: String) {
        self.client_connection.realname = Some(realname);
    }

    pub fn set_new_hostname(&mut self, hostname: String) {
        self.client_connection.hostname = Some(hostname);
    }

    pub fn set_new_servername(&mut self, servername: String) {
        self.client_connection.server = Some(servername);
    }

    pub fn set_new_nickname(&mut self, new_nick: String) {
        self.client_connection.nickname = Some(new_nick);
    }

    pub fn is_registered(&self) -> &Option<bool> {
        &self.client_connection.is_registered
    }

    pub fn set_new_oper_user(&mut self) {
        self.client_connection.is_operator = Some(true)
    }

    pub fn register_client(&mut self) {
        self.client_connection.is_registered = Some(true);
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

    fn kill_connection(&mut self) {
        let _stream_killed = self.stream.shutdown(std::net::Shutdown::Both);
        let client_list = &mut self.clients;

        if let Some(nick) = &self.client_connection.nickname {
            client_list.remove(nick);
        }
    }
}
