use std::{
    fmt::{self, Display},
    str::FromStr,
};

use crate::message::MethodError;

#[derive(Debug, Eq, PartialEq)]
pub enum Command {
    Pass,
    Nick,
    User,
    Server,
    Oper,
    Quit,
    Privmsg,
    Join,
    Notice,
    Part,
    List,
    Invite,
    Names,
    Who,
    WhoIs,
    Topic,
    Nicknames,
    Kick,
    Away,
    Mode,
    ServerQuit,
    BroadcastCommand,
    ClientInfo,
}

impl FromStr for Command {
    type Err = MethodError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "PASS" => Ok(Self::Pass),
            "NICK" => Ok(Self::Nick),
            "USER" => Ok(Self::User),
            "SERVER" => Ok(Self::Server),
            "OPER" => Ok(Self::Oper),
            "QUIT" => Ok(Self::Quit),
            "PRIVMSG" => Ok(Self::Privmsg),
            "JOIN" => Ok(Self::Join),
            "NOTICE" => Ok(Self::Notice),
            "PART" => Ok(Self::Part),
            "NAMES" => Ok(Self::Names),
            "LIST" => Ok(Self::List),
            "INVITE" => Ok(Self::Invite),
            "WHO" => Ok(Self::Who),
            "WHOIS" => Ok(Self::WhoIs),
            "TOPIC" => Ok(Self::Topic),
            "NICKNAMES" => Ok(Self::Nicknames),
            "KICK" => Ok(Self::Kick),
            "AWAY" => Ok(Self::Away),
            "MODE" => Ok(Self::Mode),
            "SQUIT" => Ok(Self::ServerQuit),
            "BROADCAST" => Ok(Self::BroadcastCommand),
            "CLIINFODB" => Ok(Self::ClientInfo),
            _ => Err(MethodError),
        }
    }
}

impl Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter) -> Result<(), std::fmt::Error> {
        let symbol: String = match self {
            Self::Pass => "PASS".to_string(),
            Self::Nick => "NICK".to_string(),
            Self::User => "USER".to_string(),
            Self::Server => "SERVER".to_string(),
            Self::Oper => "OPER".to_string(),
            Self::Quit => "QUIT".to_string(),
            Self::Privmsg => "PRIVMSG".to_string(),
            Self::Join => "JOIN".to_string(),
            Self::Notice => "NOTICE".to_string(),
            Self::Part => "PART".to_string(),
            Self::List => "LIST".to_string(),
            Self::Invite => "INVITE".to_string(),
            Self::Names => "NAMES".to_string(),
            Self::Who => "WHO".to_string(),
            Self::WhoIs => "WHOIS".to_string(),
            Self::Topic => "TOPIC".to_string(),
            Self::Nicknames => "NICKNAMES".to_string(),
            Self::Kick => "KICK".to_string(),
            Self::Away => "AWAY".to_string(),
            Self::Mode => "MODE".to_string(),
            Self::ServerQuit => "SQUIT".to_string(),
            Self::BroadcastCommand => "BROADCAST".to_string(),
            Self::ClientInfo => "CLIINFODB".to_string(),
        };
        write!(f, "{}", symbol)?;
        Ok(())
    }
}

#[cfg(test)]
mod command_tests {

    use std::str::FromStr;

    use crate::parser::command;

    #[test]
    fn string_to_cmd() {
        let parsed_cmd = command::Command::from_str("PASS").unwrap();

        assert_eq!(parsed_cmd, command::Command::Pass);
    }

    #[test]
    fn cmd_to_string() {
        let parsed_str = command::Command::to_string(&command::Command::Pass);

        assert_eq!(parsed_str, "PASS");
    }
}
