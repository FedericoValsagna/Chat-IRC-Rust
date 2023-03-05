use crate::errors::error_res::{
    ERR_ALREADYREGISTRED, ERR_BADCHANNELKEY, ERR_CHANOPRIVSNEEDED, ERR_CLONE, ERR_CONNECTIONTOROOT,
    ERR_DCC_CLOSING_CONNECTION_FAILED, ERR_DCC_COMPRESSING_FILE_FAILED, ERR_DCC_CONNECTION_FAILED,
    ERR_DCC_OPENING_CONNECTION_FAILED, ERR_DCC_WRITING_TO_PEER_FAILED,
    ERR_DCC_WRITING_TO_UI_CHANNEL_FAILED, ERR_INVALIDARGUMENTS, ERR_INVALIDUSERLIMIT,
    ERR_INVITEONLYCHAN, ERR_LOCK, ERR_LOOPROOTCONNECTION, ERR_NEEDMOREPARAMS, ERR_NICKCOLLISION,
    ERR_NICK_IN_USE, ERR_NONICKNAMEGIVEN, ERR_NOOPERHOST, ERR_NORECIPIENT, ERR_NOSUCHCHANNEL,
    ERR_NOSUCHNICK, ERR_NOTEXTTOSEND, ERR_NOTONCHANNEL, ERR_NOTONROOTSERVER, ERR_OPENINGFILE,
    ERR_PASSNEEDEDFIRST, ERR_PASSWDMISMATCH, ERR_RUNNINGSERVER, ERR_SENDINGSIGNALTOROOT,
    ERR_SENDSIGNAL, ERR_SEND_RES, ERR_SERVERALREADYCONNECTED, ERR_SERVERMSGFAILED, ERR_UNKNOWNMODE,
    ERR_USERONCHANNEL, ERR_USERSDONTMATCH, ERR_WRITINGFILE,
};
use std::fmt;

use super::{DccError, FileError, InternalServerError, MessageError, ServerError, SystemError};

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
            MessageError::ErrNotexttosend => write!(f, "{ERR_NOTEXTTOSEND}"),
            MessageError::ErrNickAlreadyInUse => write!(f, "{ERR_NICK_IN_USE}"),
        }
    }
}

impl fmt::Display for SystemError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SystemError::ErrLock => write!(f, "{ERR_LOCK}"),
            SystemError::ErrSendingsignaltoroot => write!(f, "{ERR_SENDINGSIGNALTOROOT}"),
            SystemError::ErrSendsignal => write!(f, "{ERR_SENDSIGNAL}"),
            SystemError::InvalidArguments => write!(f, "{ERR_INVALIDARGUMENTS}"),
            SystemError::ErrRunningserver => write!(f, "{ERR_RUNNINGSERVER}"),
            SystemError::ErrClone => write!(f, "{ERR_CLONE}"),
        }
    }
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FileError::OpeningError => write!(f, "{ERR_WRITINGFILE}"),
            FileError::WritingFile => write!(f, "{ERR_OPENINGFILE}"),
        }
    }
}

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ServerError::ErrServermsgfailed => write!(f, "{ERR_SERVERMSGFAILED}"),
            ServerError::ErrServeralreadyconnected => write!(f, "{ERR_SERVERALREADYCONNECTED}"),
            ServerError::ErrConnectiontoroot => write!(f, "{ERR_CONNECTIONTOROOT}"),
            ServerError::ErrLooprootconnection => write!(f, "{ERR_LOOPROOTCONNECTION}"),
            ServerError::ErrNotonrootserver => write!(f, "{ERR_NOTONROOTSERVER}"),
        }
    }
}

impl fmt::Display for DccError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DccError::ErrDccConnectionFailed => write!(f, "{ERR_DCC_CONNECTION_FAILED}"),
            DccError::ErrOpeningConnectionFailed => {
                write!(f, "{ERR_DCC_OPENING_CONNECTION_FAILED}")
            }
            DccError::ErrWritingToPeerFailed => write!(f, "{ERR_DCC_WRITING_TO_PEER_FAILED}"),
            DccError::ErrWritingToUiChannelFailed => {
                write!(f, "{ERR_DCC_WRITING_TO_UI_CHANNEL_FAILED}")
            }
            DccError::ErrCompressingFileFailed => write!(f, "{ERR_DCC_COMPRESSING_FILE_FAILED}"),
            DccError::ErrClosingConnectionFailed => {
                write!(f, "{ERR_DCC_CLOSING_CONNECTION_FAILED}")
            }
        }
    }
}

impl fmt::Display for InternalServerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            InternalServerError::MessageError(message) => write!(f, "{}", message.to_string()),
            InternalServerError::ServerError(message) => write!(f, "{}", message.to_string()),
            InternalServerError::SystemError(message) => write!(f, "{}", message.to_string()),
            InternalServerError::FileError(message) => write!(f, "{}", message.to_string()),
            InternalServerError::DccError(message) => write!(f, "{}", message.to_string()),
        }
    }
}
