use super::Command;
use crate::client_handler::handler_client::Client;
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

pub enum ServerMessage {
    Pass(PasswordMessage),
    Nick(NickMessage),
    User(UserMessage),
    Operator(OperatorMessage),
    Quit(QuitMessage),
    PrivMsg(PrivateMessage),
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
}

impl Message for NickMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        println!("ESTOY EN WRITETO DE NICKMESSAGE");
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        println!("ESTOY EN WRITEDATA DE NICKMESSAGE");
        let message = parser::message_to_write(command, data);
        println!("El mensaje que escribe writedata al socket es: {:?}", message);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn get_params(&self) -> &Vec<String> {
        &self.params
    }

    fn get_command_type(&self) -> &Command {
        &self.command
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

        // if self.client.registration_state != RegistrationState::NotInitialized {
        //     let error = format!("ERR_ALREADYREGISTRED");
        //     let res = 409;
        //     let message = Message::new(res).unwrap();
        //     message.write_to(&mut self.stream);
        // };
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
}

impl PrivateMessage {
    pub fn send_message(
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
                let mut text = text.to_string();
                text.push('\0');
                receiver.write_all(text.as_bytes()).unwrap();
                println!("sending response...");
            }
            _ => {
                println!("error sending priv message");
            }
        })
    }
}