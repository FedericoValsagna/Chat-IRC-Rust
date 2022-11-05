use super::Command;
use crate::client_handler::handler_client::{Client, ClientHandler};
use crate::parser::parser;
use std::io::Write;
use std::{collections::HashMap, net::TcpStream};

pub struct PasswordMessage {
    pub command: Command,
    pub password: String,
    pub params: Vec<String>,
}

pub struct NickMessage {
    pub command: Command,
    pub nickname: String,
    pub hopcount: i32,
    pub params: Vec<String>,
}

pub struct UserMessage {
    pub command: Command,
    pub username: String,
    pub hostname: String,
    pub servername: String,
    pub realname: String,
    pub params: Vec<String>,
}

pub struct OperatorMessage {
    pub command: Command,
    pub user: String,
    pub password: String,
    pub params: Vec<String>,
}

pub struct QuitMessage {
    pub command: Command,
    pub quit: String,
    pub params: Vec<String>,
}

pub struct PrivateMessage {
    pub command: Command,
    pub recievers: Vec<String>,
    pub text: String,
    pub params: Vec<String>,
}
pub struct NoticeMessage {
    pub command: Command,
    pub recievers: Vec<String>,
    pub text: String,
    pub params: Vec<String>,
}

pub enum ServerMessage {
    Pass(PasswordMessage),
    Nick(NickMessage),
    User(UserMessage),
    Operator(OperatorMessage),
    Quit(QuitMessage),
    PrivMsg(PrivateMessage),
    Notice(NoticeMessage),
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

    fn get_params(&self) -> &Vec<String>;

    fn get_command_type(&self) -> &Command;

    fn validate_params_amount(params: Vec<String>) -> bool;
}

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

    fn get_params(&self) -> &Vec<String> {
        &self.params
    }

    fn get_command_type(&self) -> &Command {
        &self.command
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

    fn get_params(&self) -> &Vec<String> {
        &self.params
    }

    fn get_command_type(&self) -> &Command {
        &self.command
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

    fn get_params(&self) -> &Vec<String> {
        &self.params
    }

    fn get_command_type(&self) -> &Command {
        &self.command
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

    fn get_params(&self) -> &Vec<String> {
        &self.params
    }

    fn get_command_type(&self) -> &Command {
        &self.command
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

    fn get_params(&self) -> &Vec<String> {
        &self.params
    }

    fn get_command_type(&self) -> &Command {
        &self.command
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

    fn get_params(&self) -> &Vec<String> {
        &self.params
    }

    fn get_command_type(&self) -> &Command {
        &self.command
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}


impl NickMessage {
    pub fn get_nickname(&self) -> &str {
        &self.nickname
    }
}

impl PasswordMessage {
    pub fn process_password(
        data: &mut Vec<String>,
        stream: &mut dyn Write,
        client: &mut Client,
        message: &PasswordMessage,
    ) -> () {
        if data.len() != 1 {
            let error = format!("ERR_NEEDMOREPARAMS");
            let res = 400;
            println!("{}", error);
            return;
        };

        let pass = data.pop().unwrap();
        client.password = Some(pass.to_string());

        message.write_to(stream);
        println!("Todo OK!");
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

    fn get_params(&self) -> &Vec<String> {
        &self.params
    }

    fn get_command_type(&self) -> &Command {
        &self.command
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}

impl PrivateMessage {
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
                    return None;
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
                    return None;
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
        match handler.get_nickname() {
            Some(nick) => {
                nick_to_write = nick;
            }
            _ => {}
        };
        match handler.get_password() {
            Some(pass) => {
                pass_to_write = pass;
            }
            _ => {}
        };
        match handler.get_realname() {
            Some(name) => {
                name_to_write = name;
            }
            _ => {}
        };
        let data_to_write = format!(
            "{:?},{:?},{:?}\n",
            nick_to_write, pass_to_write, name_to_write
        );
        println!("Registred Client: {}", data_to_write);
        handler.get_db().write(data_to_write);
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