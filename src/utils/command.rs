use std::{
    fmt::{self, Display},
    str::FromStr,
};

use super::message::MethodError;

#[derive(Debug, PartialEq)]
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
        };
        write!(f, "{}", symbol)?;
        Ok(())
    }
}
