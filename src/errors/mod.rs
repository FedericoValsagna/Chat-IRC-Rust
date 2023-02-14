pub mod error;
pub mod error_res;

#[derive(Debug)]
pub enum FileError {
    OpeningError,
    WritingFile,
}

#[derive(Debug)]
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
    ErrNotexttosend,
}

#[derive(Debug)]
pub enum ServerError {
    ErrServermsgfailed,
    ErrServeralreadyconnected,
    ErrConnectiontoroot,
    ErrLooprootconnection,
    ErrNotonrootserver,
}

#[derive(Debug)]
pub enum SystemError {
    ErrLock,
    ErrSendingsignaltoroot,
    ErrSendsignal,
    InvalidArguments,
    ErrRunningserver,
    ErrClone,
}

#[derive(Debug)]
pub enum DccError {
    ErrDccConnectionFailed,
    ErrOpeningConnectionFailed,
}

#[derive(Debug)]
pub enum InternalServerError {
    MessageError(MessageError),
    ServerError(ServerError),
    SystemError(SystemError),
    FileError(FileError),
    DccError(DccError),
}
