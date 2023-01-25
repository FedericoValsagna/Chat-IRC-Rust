use crate::errors::error_res::{
    ERR_ALREADYREGISTRED, ERR_BADCHANNELKEY, ERR_CHANOPRIVSNEEDED, ERR_INVALIDUSERLIMIT,
    ERR_INVITEONLYCHAN, ERR_NEEDMOREPARAMS, ERR_NICKCOLLISION, ERR_NONICKNAMEGIVEN, ERR_NOOPERHOST,
    ERR_NORECIPIENT, ERR_NOSUCHCHANNEL, ERR_NOSUCHNICK, ERR_NOTONCHANNEL, ERR_PASSNEEDEDFIRST,
    ERR_PASSWDMISMATCH, ERR_SEND_RES, ERR_UNKNOWNMODE, ERR_USERONCHANNEL, ERR_USERSDONTMATCH,
};
use std::fmt;

use super::MessageError;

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

impl fmt::Display for MessageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MessageError::ErrNeedmoreparams => write!(f, "{ERR_NEEDMOREPARAMS}"),
            MessageError::ErrAlreadyregistred => write!(f, "{ERR_ALREADYREGISTRED}"),
            MessageError::ErrNonicknamegiven => write!(f, "{ERR_NONICKNAMEGIVEN}"),
            MessageError::ErrPassneededfirst => write!(f, "{ERR_PASSNEEDEDFIRST}"),
            MessageError::ErrNooperhost => write!(f, "{ERR_NOOPERHOST}"),
            MessageError::ErrPasswdmismatch => write!(f, "{ERR_PASSWDMISMATCH}"),
            MessageError::ErrNosuchnick => write!(f, "{ERR_NOSUCHNICK}"),
            MessageError::ErrNotonchannel => write!(f, "{ERR_NOTONCHANNEL}"),
            MessageError::ErrChanoprivsneeded => write!(f, "{ERR_CHANOPRIVSNEEDED}"),
            MessageError::ErrUseronchannel => write!(f, "{ERR_USERONCHANNEL}"),
            MessageError::ErrInviteonlychan => write!(f, "{ERR_INVITEONLYCHAN}"),
            MessageError::ErrBadchannelkey => write!(f, "{ERR_BADCHANNELKEY}"),
            MessageError::ErrNosuchchannel => write!(f, "{ERR_NOSUCHCHANNEL}"),
            MessageError::ErrUnknownmode => write!(f, "{ERR_UNKNOWNMODE}"),
            MessageError::ErrUsersdontmatch => write!(f, "{ERR_USERSDONTMATCH}"),
            MessageError::ErrInvaliduserlimit => write!(f, "{ERR_INVALIDUSERLIMIT}"),
            MessageError::ErrSendRes => write!(f, "{ERR_SEND_RES}"),
            MessageError::ErrNickcollision => write!(f, "{ERR_NICKCOLLISION}"),
            MessageError::ErrNorecipient => write!(f, "{ERR_NORECIPIENT}"),
        }
    }
}