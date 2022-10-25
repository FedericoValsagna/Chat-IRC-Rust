use super::Command;
use crate::parser::parser;
use std::io::{Read, Write};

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

pub enum ServerMessage {
    Pass(PasswordMessage),
    Nick(NickMessage),
    User(UserMessage),
    Operator(OperatorMessage),
    Quit(QuitMessage),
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

    //fn read_from(stream: &mut dyn Read) -> std::io::Result<Either<PasswordMessage, NickMessage, UserMessage, OperatorMessage, QuitMessage>>;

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

    pub fn get_cmd(&self) -> &Command {
        &self.command_type
    }

    pub fn get_value(&self) -> &str {
        &self.value
    }
}
