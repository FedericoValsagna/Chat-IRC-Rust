pub mod error;
pub mod error_res;

#[derive(Debug, PartialEq, Eq)]
pub enum FileError {
    OpeningError,
    WritingFile,
}

#[derive(Debug, PartialEq, Eq)]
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
    ErrNickAlreadyInUse,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ServerError {
    ErrServermsgfailed,
    ErrServeralreadyconnected,
    ErrConnectiontoroot,
    ErrLooprootconnection,
    ErrNotonrootserver,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SystemError {
    ErrLock,
    ErrSendingsignaltoroot,
    ErrSendsignal,
    InvalidArguments,
    ErrRunningserver,
    ErrClone,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DccError {
    ErrDccConnectionFailed,
    ErrOpeningConnectionFailed,
    ErrClosingConnectionFailed,
    ErrWritingToPeerFailed,
    ErrWritingToUiChannelFailed,
    ErrCompressingFileFailed,
}

#[derive(Debug, PartialEq, Eq)]
pub enum InternalServerError {
    MessageError(MessageError),
    ServerError(ServerError),
    SystemError(SystemError),
    FileError(FileError),
    DccError(DccError),
}
