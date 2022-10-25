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
        };
        write!(f, "{}", symbol)?;
        Ok(())
    }
}
