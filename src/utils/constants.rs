pub const CRLF: &str = "\r\n";
pub const MAX_MSG_LENGTH: u32 = 520;
pub const HEADERS: &str =
    "nickname,hostname,username,realname,password,server,isRegistred,isOperator\n";

// Response constants

pub const RPL_YOUREOPER: &str = "RPL_YOUREOPER";
pub const RPL_INVITING: &str = "RPL_INVITING";
pub const RPL_LIST: &str = "RPL_LIST";
pub const RPL_LISTEND: &str = "RPL_LISTEND";
pub const RPL_UMODE: &str = "RPL_UMODE";
pub const RPL_NAMREPLY: &str = "RPL_NAMREPLY";
pub const RPL_NOTOPIC: &str = "RPL_NOTOPIC";
pub const RPL_TOPIC: &str = "RPL_TOPIC";
pub const RPL_NICKNAMES: &str = "RPL_NICKNAMES";
pub const RPL_WHOREPLY: &str = "RPL_WHOREPLY";
pub const RPL_ENDOFWHO: &str = "RPL_ENDOFWHO";
pub const RPL_NICKOK: &str = "RPL_NICKOK";
pub const RPL_LOGIN_OK: &str = "RPL_LOGIN_OK";
pub const RPL_NO_NICK: &str = "NO_NICK_AVAILABLE";
