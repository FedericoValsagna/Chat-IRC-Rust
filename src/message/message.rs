use crate::parser::command::Command;
use crate::parser::parser;
use std::io::Write;
use std::collections::HashMap;
use super::communication::notice_msg::NoticeMessage;
use super::communication::priv_msg::PrivateMessage;
use super::connection::nick::NickMessage;
use super::connection::oper::OperatorMessage;
use super::connection::password::PasswordMessage;
use super::connection::quit::QuitMessage;
use super::connection::user::UserMessage;
use super::info::who::WhoQueryMessage;
use super::info::whois::WhoIsQueryMessage;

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
    WhoIs(WhoIsQueryMessage),
}

#[derive(Debug)]
pub struct MethodError;

pub trait Message {
    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &[String],
    ) -> Result<(), std::io::Error>;

    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()>;

    fn validate_params_amount(params: Vec<String>) -> bool;
}

// IMPL TRAIT FOR MESSAGES

impl Message for JoinMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &[String],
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
        data: &[String],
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
        data: &[String],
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
        data: &[String],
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
        data: &[String],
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


