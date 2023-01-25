pub mod error;
pub mod error_res;

pub enum FileError {
    OpeningError,
    WritingFile,
}

pub enum MessageError {
    ErrNeedmoreparams,
    ErrAlreadyregistred,
    ErrNonicknamegiven,
    ErrPassneededfirst,
    ErrNooperhost,
    ErrPasswdmismatch,
    ErrNosuchnick,
    ErrNotonchannel,
    ErrChanoprivsneeded,
    ErrUseronchannel,
    ErrInviteonlychan,
    ErrBadchannelkey,
    ErrNosuchchannel,
    ErrUnknownmode,
    ErrUsersdontmatch,
    ErrInvaliduserlimit,
    ErrSendRes,
    ErrNickcollision,
    ErrNorecipient,
}

pub enum ServerError {
    ErrServermsgfailed,
    ErrServeralreadyconnected,
    ErrConnectiontoroot,
    ErrLooprootconnection,
    ErrNotonrootserver,
}

pub enum SystemError {
    ErrLock,
    ErrSendingsignaltoroot,
    ErrSendsignal,
}
