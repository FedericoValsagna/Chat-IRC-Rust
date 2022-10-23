use std::{
    fmt::{self, Display},
    str::FromStr,
};

use super::message::MethodError;

#[derive(Debug)]
#[derive(PartialEq)]
pub enum Command {
    Pass,
    Nick,
    User,
    Server,
    Oper,
    Quit,
    Squit,
    Join,
    Part,
    Mode,
    Topic,
    Names,
    List,
    Invite,
    Kick,
    Version,
    Stats,
    Link,
    Time,
    Connect,
    Trace,
    Admin,
    Info,
    Privmsg,
    Notice,
    Who,
    Whois,
    Whowas,
    Kill,
    Ping,
    Pong,
    Error,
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
            "SQUIT" => Ok(Self::Squit),
            "JOIN" => Ok(Self::Join),
            "PART" => Ok(Self::Part),
            "MODE" => Ok(Self::Mode),
            "TOPIC" => Ok(Self::Topic),
            "NAMES" => Ok(Self::Names),
            "LIST" => Ok(Self::List),
            "INVITE" => Ok(Self::Invite),
            "KICK" => Ok(Self::Kick),
            "VERSION" => Ok(Self::Version),
            "STATS" => Ok(Self::Stats),
            "LINK" => Ok(Self::Link),
            "TIME" => Ok(Self::Time),
            "CONNECT" => Ok(Self::Connect),
            "TRACE" => Ok(Self::Trace),
            "ADMIN" => Ok(Self::Admin),
            "INFO" => Ok(Self::Info),
            "PRIVMSG" => Ok(Self::Privmsg),
            "NOTICE" => Ok(Self::Notice),
            "WHO" => Ok(Self::Who),
            "WHOIS" => Ok(Self::Whois),
            "WHOWAS" => Ok(Self::Whowas),
            "KILL" => Ok(Self::Kill),
            "PING" => Ok(Self::Ping),
            "PONG" => Ok(Self::Pong),
            "ERROR" => Ok(Self::Error),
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
            Self::Squit => "SQUIT".to_string(),
            Self::Join => "JOIN".to_string(),
            Self::Part => "PART".to_string(),
            Self::Mode => "MODE".to_string(),
            Self::Topic => "TOPIC".to_string(),
            Self::Names => "NAMES".to_string(),
            Self::List => "LIST".to_string(),
            Self::Invite => "INVITE".to_string(),
            Self::Kick => "KICK".to_string(),
            Self::Version => "VERSION".to_string(),
            Self::Stats => "STATS".to_string(),
            Self::Link => "LINK".to_string(),
            Self::Time => "TIME".to_string(),
            Self::Connect => "CONNECT".to_string(),
            Self::Trace => "TRACE".to_string(),
            Self::Admin => "ADMIN".to_string(),
            Self::Info => "INFO".to_string(),
            Self::Privmsg => "PRIVMSG".to_string(),
            Self::Notice => "NOTICE".to_string(),
            Self::Who => "WHO".to_string(),
            Self::Whois => "WHOIS".to_string(),
            Self::Whowas => "WHOWAS".to_string(),
            Self::Kill => "KILL".to_string(),
            Self::Ping => "PING".to_string(),
            Self::Pong => "PONG".to_string(),
            Self::Error => "ERROR".to_string(),
        };
        write!(f, "{}", symbol)?;
        Ok(())
    }
}
