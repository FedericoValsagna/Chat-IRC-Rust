use crate::parser::command::Command;
use std::io::Write;
use super::channels::invite::InviteMessage;
use super::channels::join::JoinMessage;
use super::channels::list::ListMessage;
use super::channels::names::NamesMessage;
use super::channels::part::PartMessage;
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
