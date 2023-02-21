pub mod connection;
pub mod handler;

const DCC_WRAPPER: &str = "1";
const BYTE_ONE: u8 = 49; // 49 is the ascii representation of 1. Still need to know how to use the
                         // byte 1

#[derive(Debug, PartialEq, Eq)]
pub enum DccTypes {
    CHAT,
    SEND,
    CLOSE,
    RESUME,
}

impl DccTypes {
    fn is_dcc_close(&self) -> bool {
        if let DccTypes::CLOSE = self {
            return true;
        }
        false
    }
}

/// Returns the type of dcc message
pub fn get_type(text: &str) -> Option<DccTypes> {
    match text {
        "DCC CHAT" => Some(DccTypes::CHAT),
        "DCC SEND" => Some(DccTypes::SEND),
        "DCC CLOSE" => Some(DccTypes::CLOSE),
        "DCC RESUME" => Some(DccTypes::RESUME),
        _ => None,
    }
}

pub fn received_dcc_close(msg: &str) -> bool {
    if let Some(dcc_type) = get_type(msg) {
        return dcc_type.is_dcc_close();
    }
    false
}

/// Returns true if message is DCC type
pub fn is_dcc_msg(msg: &str) -> bool {
    println!("is_dcc_msg msg is: {:?}", msg);
    let last_byte = msg.as_bytes()[msg.len() - 1];
    let first_byte = msg.as_bytes()[0];
    first_byte == BYTE_ONE && last_byte == BYTE_ONE
}

/// This function will return Some(String) if the
/// message is a DCC message. Otherwise, it will return None
pub fn wrap_dcc_message(msg: &str) -> Option<String> {
    if !msg.contains("DCC") {
        return None;
    }
    Some(format!("{}{}{}", DCC_WRAPPER, msg, DCC_WRAPPER))
}

pub fn unwrap_dcc_message(msg: &str) -> &str {
    let mut chars = msg.chars();
    chars.next();
    chars.next_back();
    chars.as_str()
}

#[cfg(test)]
mod dcc_tests {
    use super::*;

    #[test]
    fn test_wrap_dcc_msg() {
        let msg_to_wrap = wrap_dcc_message("DCC chat 127.0.0.1 300");

        assert!(msg_to_wrap.is_some())
    }

    #[test]
    fn test_wrap_non_dcc_msg() {
        let non_dcc_msg = wrap_dcc_message("Hello World!");

        assert!(non_dcc_msg.is_none())
    }

    #[test]
    fn test_wrap_dcc_message() {
        let msg_to_wrap = "DCC chat 127.0.0.1 300";
        let expected_msg = "1DCC chat 127.0.0.1 3001";

        assert_eq!(
            wrap_dcc_message(msg_to_wrap).as_ref().unwrap(),
            expected_msg
        );
    }

    #[test]
    fn test_unwrap_dcc_message() {
        let msg_to_unwrap = "1DCC chat 127.0.0.1 30001";
        let expected_msg = "DCC chat 127.0.0.1 3000";

        assert_eq!(unwrap_dcc_message(msg_to_unwrap), expected_msg);
    }

    #[test]
    fn test_is_dcc_message() {
        let msg = wrap_dcc_message("DCC chat 127.0.0.1 300");

        assert!(msg.is_some());
        assert!(is_dcc_msg(&msg.unwrap()));
    }

    #[test]
    fn test_dcc_types() {
        let dcc_type = "DCC CHAT";
        let expected_type = Some(DccTypes::CHAT);

        assert_eq!(get_type(dcc_type), expected_type);
    }

    #[test]
    fn test_not_a_dcc_type() {
        let dcc_type = "Bye World!";

        assert!(get_type(dcc_type).is_none());
    }

    #[test]
    fn test_is_dcc_close() {
        let text = "DCC CLOSE";
        let dcc_type = get_type(text);

        assert!(dcc_type.is_some());
        assert!(dcc_type.unwrap().is_dcc_close());
    }

    #[test]
    fn test_not_dcc_close() {
        let text = "DCC SEND";
        let dcc_type = get_type(text);

        assert!(dcc_type.is_some());
        assert!(!dcc_type.unwrap().is_dcc_close());
    }
}
