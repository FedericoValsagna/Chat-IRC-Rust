use std::fmt;
use super::error_res::{
    ERR_NOOPERHOST,
    ERR_SERVERMSGFAILED, ERR_CONNECTIONTOROOT
};

pub struct Error {
    pub name: String,
    pub message: String,
}

/// A unique format for dubugging output
impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

pub fn no_oper_host() -> Error {
    Error {
        name: ERR_NOOPERHOST.to_string(),
        message: "Client is not operator".to_string()
    }
}

pub fn server_msg_failed() -> Error {
    Error {
        name: ERR_SERVERMSGFAILED.to_string(),
        message: "Failed while attempting to send SERVER message".to_string()
    }
}

pub fn connection_to_root() -> Error {
    Error {
        name: ERR_CONNECTIONTOROOT.to_string(),
        message: "Failed connecting to root".to_string()
    }
}
