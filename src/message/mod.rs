pub mod channels;
pub mod communication;
pub mod connection;
pub mod info;
pub mod server;

use crate::parser::command::Command;
use crate::utils::constants::RPL_NO_NICK;
use std::io::Write;

use self::channels::invite::InviteMessage;
use self::channels::join::JoinMessage;
use self::channels::kick::KickMessage;
use self::channels::list::ListMessage;
use self::channels::mode::ModeMessage;
use self::channels::names::NamesMessage;
use self::channels::part::PartMessage;
use self::channels::topic::TopicMessage;
use self::communication::away_msg::AwayMessage;
use self::communication::notice_msg::NoticeMessage;
use self::communication::priv_msg::PrivateMessage;
use self::connection::nick::NickMessage;
use self::connection::oper::OperatorMessage;
use self::connection::password::PasswordMessage;
use self::connection::quit::QuitMessage;
use self::connection::user::UserMessage;
use self::info::nicknames::NicknamesMessage;
use self::info::who::WhoQueryMessage;
use self::info::whois::WhoIsQueryMessage;
use self::server::client_information::ClientInfoMsg;
use self::server::server_msg::ServerMsg;
use self::server::server_quit::ServerQuitMessage;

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
    Nicknames(NicknamesMessage),
    Topic(TopicMessage),
    Kick(KickMessage),
    Away(AwayMessage),
    Mode(ModeMessage),
    Server(ServerMsg),
    ServerQuit(ServerQuitMessage),
    ClientInfo(ClientInfoMsg),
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

    fn get_nickname_or_no_nick_reply<'a>(&'a self, nickname: &'a Option<String>) -> &str {
        if let Some(nick) = nickname {
            nick
        } else {
            RPL_NO_NICK
        }
    }
}
