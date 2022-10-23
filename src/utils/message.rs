use std::{
    io::{Read, Write},
    str,
    str::FromStr, fmt::Error,
};

use crate::parser::parser;

use super::{command, Command};

#[derive(Debug)]
pub struct Message {
    pub command_type: Command,
    pub value: String,
}

pub struct PasswordMessage {
    pub command: Command,
    pub password: String,
}

pub struct NickMessage {
    pub command: Command,
    pub nickname: String,
    pub hopcount: i32
}

pub struct UserMessage {
    pub command: Command,
    pub username: String,
    pub hostname: String,
    pub servername: String,
    pub realname: String
}

pub struct OperatorMessage {
    pub command: Command,
    pub user: String,
    pub password: String,
}

pub struct QuitMessage {
    pub command: Command,
    pub quit: String
}

pub enum Either<PasswordMessage, NickMessage, UserMessage, OperatorMessage, QuitMessage> {
    Pass(PasswordMessage),
    Nick(NickMessage),
    User(UserMessage),
    Operator(OperatorMessage),
    Quit(QuitMessage)
}


#[derive(Debug)]
pub struct MethodError;

impl Message {
    pub fn new(command_type: &str, value: &str) -> Result<Either<PasswordMessage, NickMessage, UserMessage, OperatorMessage, QuitMessage>, Error> {
        let parsed_command = match command::Command::from_str(command_type) {
            Ok(command) => command,
            Err(error) => return Err(Error {}),
        };
        if parsed_command == command::Command::Pass {
            return Ok(Either::Pass(PasswordMessage {command: parsed_command, password: value.to_string() }))
        }
        if parsed_command == command::Command::Nick {
            return Ok(Either::Nick(NickMessage { command: parsed_command, nickname: "".to_string(), hopcount: 0 }))
        }
        if parsed_command == command::Command::User {
            return Ok(Either::User(UserMessage { command: parsed_command, username: "".to_string(), hostname: "".to_string(), servername: "".to_string(), realname: "".to_string() }))
        }
        if parsed_command == command::Command::Oper {
            return Ok(Either::Operator(OperatorMessage { command: parsed_command, user: "".to_string(), password: "".to_string() }))
        }
        if parsed_command == command::Command::Quit {
            return Ok(Either::Quit(QuitMessage { command: parsed_command, quit: "".to_string() }));
        } else {
            return Err(Error {})
        } 
    }

    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command_type, &self.value)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &String,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Message> {
        Ok(parser::message_from(stream)?)
    }
}
