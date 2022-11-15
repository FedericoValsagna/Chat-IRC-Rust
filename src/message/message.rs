use crate::client_handler::handler_client::{Client, ClientHandler};
use crate::parser::command::Command;
use crate::parser::parser;
use crate::threads::thread_pool::Signal;
use std::io::Write;
use std::{sync::{mpsc, mpsc::{Sender, Receiver}, MutexGuard}};
use std::{collections::HashMap, net::TcpStream};

use super::user_info::who::WhoQueryMessage;

#[derive(PartialEq, Eq, Debug)]
pub struct PasswordMessage {
    pub command: Command,
    pub password: String,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct NickMessage {
    pub command: Command,
    pub nickname: String,
    pub hopcount: i32,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct UserMessage {
    pub command: Command,
    pub username: String,
    pub hostname: String,
    pub servername: String,
    pub realname: String,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct OperatorMessage {
    pub command: Command,
    pub user: String,
    pub password: String,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct QuitMessage {
    pub command: Command,
    pub quit: String,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct PrivateMessage {
    pub command: Command,
    pub recievers: Vec<String>,
    pub text: String,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct NoticeMessage {
    pub command: Command,
    pub recievers: Vec<String>,
    pub text: String,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct JoinMessage {
    pub command: Command,
    pub channels: HashMap<String, Option<String>>,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct PartMessage {
    pub command: Command,
    pub channels: Vec<String>,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct InviteMessage {
    pub command: Command,
    pub nickname: String,
    pub channel: String,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct NamesMessage {
    pub command: Command,
    pub channels: Option<Vec<String>>,
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub struct ListMessage {
    pub command: Command,
    pub channels: Option<Vec<String>>,
    // pub server: Option<i32>, TODO: add when we have multiple servers
    pub params: Vec<String>,
}

#[derive(PartialEq, Eq, Debug)]
pub enum ServerMessage {
    Pass(PasswordMessage),
    Nick(NickMessage),
    User(UserMessage),
    Operator(OperatorMessage),
    Quit(QuitMessage),
    PrivMsg(PrivateMessage),
    Join(JoinMessage),
    Part(PartMessage),
    Notice(NoticeMessage),
    Invite(InviteMessage),
    List(ListMessage),
    Names(NamesMessage),
    Who(WhoQueryMessage),
}

#[derive(Debug)]
pub struct MethodError;

pub trait Message {
    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error>;

    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()>;

    fn validate_params_amount(params: Vec<String>) -> bool;
}

// IMPL TRAIT FOR MESSAGES

impl Message for QuitMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_default_msg = 1;
        params.len() != params_default_msg
    }
}

impl Message for NickMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}

impl Message for UserMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 4;
        params.len() != params_needed
    }
}

impl Message for OperatorMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}

impl Message for PasswordMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 1;
        params.len() != params_needed
    }
}

impl Message for NoticeMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}

impl Message for PrivateMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}

impl Message for JoinMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 1;
        params.len() < params_needed
    }
}

impl Message for PartMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 1;
        params.len() < params_needed
    }
}

impl Message for NamesMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(_params: Vec<String>) -> bool {
        false
    }
}

impl Message for ListMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }
    fn validate_params_amount(_params: Vec<String>) -> bool {
        false
    }
}

impl Message for InviteMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}

// IMPL MESSAGES

impl PrivateMessage {
    // IDEA: instead of sending the message, return vec of
    // clients to write to and let the client handler send
    // the message to all of the clients
    pub fn send_message(
        sender: &Option<String>,
        recievers: Vec<String>,
        text: String,
        clients: &HashMap<String, TcpStream>,
    ) {
        println!("HashMap {:?}", clients);
        let recievers: Vec<Option<&TcpStream>> = recievers
            .iter()
            .map(|nick| match clients.get(nick) {
                Some(client) => Some(client),
                None => {
                    println!("entre al none en el primer match");
                    None
                }
            })
            .collect();
        println!("recievers {:?}", recievers);
        recievers.iter().for_each(move |client| match client {
            Some(receiver) => {
                let mut receiver = receiver.try_clone().unwrap();
                if let Some(sender) = sender {
                    let res = Self::create_response(sender, &text);
                    receiver.write_all(res.as_bytes()).unwrap();
                    println!("sending private message...");
                } else {
                    println!("error sending priv message");
                }
            }
            _ => {
                println!("error sending priv message");
            }
        })
    }

    fn create_response(sender: &str, text: &str) -> String {
        let mut res = format!("PRIVMSG {} {}", sender, text);
        res.push('\0');
        res
    }
}

impl NoticeMessage {
    // Notice Message's difference with Private message server side relies on not sending the automatic responses errors to the client.
    pub fn send_message(
        sender: &Option<String>,
        recievers: Vec<String>,
        text: String,
        clients: &HashMap<String, TcpStream>,
    ) {
        println!("HashMap {:?}", clients);
        let recievers: Vec<Option<&TcpStream>> = recievers
            .iter()
            .map(|nick| match clients.get(nick) {
                Some(client) => Some(client),
                None => {
                    println!("entre al none en el primer match");
                    None
                }
            })
            .collect();
        println!("recievers {:?}", recievers);
        recievers.iter().for_each(move |client| match client {
            Some(receiver) => {
                let mut receiver = receiver.try_clone().unwrap();
                if let Some(sender) = sender {
                    let res = Self::create_response(sender, &text);
                    receiver.write_all(res.as_bytes()).unwrap();
                    println!("sending notice message...");
                } else {
                    println!("error sending notice message");
                }
            }
            _ => {
                println!("error sending notice message");
            }
        })
    }

    fn create_response(sender: &str, text: &str) -> String {
        let mut res = format!("NOTICE {} {}", sender, text);
        res.push('\0');
        res
    }
}

impl UserMessage {
    pub fn save_user(handler: &mut ClientHandler) {
        let mut nick_to_write = "";
        let mut pass_to_write = "";
        let mut name_to_write = "";
        if let Some(nick) = &handler.client_connection.nickname {
            nick_to_write = nick;
        };
        if let Some(pass) = &handler.client_connection.password {
            pass_to_write = pass;
        };
        if let Some(name) = &handler.client_connection.realname {
            name_to_write = name;
        };
        let data_to_write = format!(
            "{:?},{:?},{:?}\n",
            nick_to_write, pass_to_write, name_to_write
        );
        println!("Registred Client: {}", data_to_write);
        if let Ok(sender) = handler.db.sender.lock() {
            if let Err(err) = sender.send(Signal::DataToWrite(data_to_write)) {
                eprintln!("Error sending data to dbmanager: {err:?}");
            }

            Self::create_oper_user(handler, sender);
        }
        

        

    }

    pub fn create_oper_user(handler: &mut ClientHandler, db_sender: MutexGuard<Sender<Signal>>) {
        // The line below will set as oper user to the first registered user.
        if Self::is_registered_user(handler, db_sender) {
            if Self::amount_of_registered_users(handler, db_sender) == 1 {
                handler.client_connection.is_operator = Some(true);
                println!("Nuevo user como oper seteado");
            }
        }
    }

    pub fn is_registered_user(handler: &mut ClientHandler, db_sender: MutexGuard<Sender<Signal>>) -> bool {
        let nick = handler.client_connection.nickname.as_ref().unwrap().to_string();
        let (sender, receiver) = mpsc::channel();
        if let Err(err) = db_sender.send(Signal::IsRegisteredUser(nick, sender)) {
            println!("Error when requesting data from database {:?}", err);
        }
        if let Ok(isRegistered) = receiver.recv() {
            return isRegistered;
        }
        return false
    }

    pub fn amount_of_registered_users(handler: &mut ClientHandler, db_sender: MutexGuard<Sender<Signal>>) -> i32 {
        let (sender, receiver) = mpsc::channel();
        if let Err(err) = db_sender.send(Signal::AmountOfRecords(sender)) {
            println!("Error when requesting data from database {:?}", err);
        }
        if let Ok(amount_records) = receiver.recv() {
            return amount_records;
        }
        return -1
    }
}

impl PasswordMessage {
    pub fn process_password(
        data: &mut Vec<String>,
        stream: &mut dyn Write,
        client: &mut Client,
        message: &PasswordMessage,
    ) {
        if data.len() != 1 {
            println!("ERR_NEEDMOREPARAMS");
            return;
        };

        let pass = data.pop().unwrap();
        client.password = Some(pass);

        if message.write_to(stream).is_ok() {
            println!("Todo OK!");
        }
    }
}

impl QuitMessage {
    pub fn send_message(
        sender: &Option<String>,
        quit: String,
        clients: &HashMap<String, TcpStream>,
    ) {
        clients.iter().for_each(|(_nick, mut stream)| {
            if let Some(sender) = sender {
                let res = Self::create_response(sender, &quit);
                stream.write_all(res.as_bytes()).unwrap();
            } else {
                println!("error sending quit message");
            }
        });
    }

    fn create_response(sender: &str, quit: &str) -> String {
        let mut res = format!("QUIT {} {}", sender, quit);
        res.push('\0');
        res
    }
}
