use crate::errors::error_res::ERR_NEEDMOREPARAMS;

use super::error_res::{
    ERR_ALREADYREGISTRED, ERR_CONNECTIONTOROOT, ERR_LOCK, ERR_LOOPROOTCONNECTION, ERR_NOOPERHOST,
    ERR_NORECIPIENT, ERR_NOTONROOTSERVER, ERR_OPENINGFILE, ERR_SENDSIGNAL, ERR_SERVERMSGFAILED,
    ERR_WRITINGFILE,
};
use std::fmt;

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
        message: "Client is not operator".to_string(),
    }
}

pub fn need_more_params() -> Error {
    Error {
        name: ERR_NEEDMOREPARAMS.to_string(),
        message: "Password needs more params".to_string(),
    }
}

pub fn already_registred() -> Error {
    Error {
        name: ERR_ALREADYREGISTRED.to_string(),
        message: "Password is already registred".to_string(),
    }
}

pub fn server_msg_failed() -> Error {
    Error {
        name: ERR_SERVERMSGFAILED.to_string(),
        message: "Failed while attempting to send SERVER message".to_string(),
    }
}

pub fn connection_to_root() -> Error {
    Error {
        name: ERR_CONNECTIONTOROOT.to_string(),
        message: "Failed connecting to root".to_string(),
    }
}

pub fn root_connection_loop() -> Error {
    Error {
        name: ERR_LOOPROOTCONNECTION.to_string(),
        message: "Cannot attempt connection to root server from root".to_string(),
    }
}

pub fn not_root() -> Error {
    Error {
        name: ERR_NOTONROOTSERVER.to_string(),
        message: "You must be connected to root server in order to execute this command"
            .to_string(),
    }
}

pub fn lock_error() -> Error {
    Error {
        name: ERR_LOCK.to_string(),
        message: "Error while attempting to lock mutext".to_string(),
    }
}

pub fn send_signal_err() -> Error {
    Error {
        name: ERR_SENDSIGNAL.to_string(),
        message: "An error occured when sending signal to receiver".to_string(),
    }
}

pub fn no_recipient() -> Error {
    Error {
        name: ERR_NORECIPIENT.to_string(),
        message: "No recipient for server response".to_string(),
    }
}

pub fn open_file() -> Error {
    Error {
        name: ERR_OPENINGFILE.to_string(),
        message: "Error while attempting to open file".to_string(),
    }
}

pub fn write_file() -> Error {
    Error {
        name: ERR_WRITINGFILE.to_string(),
        message: "Error while attempting to write to file".to_string(),
    }
}
