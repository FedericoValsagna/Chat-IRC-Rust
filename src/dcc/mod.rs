pub mod connection;
pub mod handler;

const DCC_WRAPPER: [u8; 1] = [1u8];
const BYTE_ONE: u8 = 1u8;


/// This type represents the filename and file size in a DCC SEND
pub type FileTransferData = (Option<String>, Option<usize>);

/// Enum that represents each DCC message type
#[derive(Debug, PartialEq, Eq)]
pub enum DccTypes {
    CHAT,
    SEND(FileTransferData),
    CLOSE,
    RESUME(FileTransferData),
}

impl DccTypes {
    /// Determines whether the DCC Type is DCC CLOSE
    fn is_dcc_close(&self) -> bool {
        if let DccTypes::CLOSE = self {
            return true;
        }
        false
    }

    /// Sets the filename and file data (can be size or position of file) and returns
    /// a DccType with said data. If this function is used on a CHAT or CLOSE type, 
    /// it will just return the same types without the data.
    pub fn set_transfer_data(&self, filename: &str, data: usize) -> DccTypes {
        match self {
           DccTypes::SEND(_) => DccTypes::SEND((Some(filename.to_string()), Some(data))),
           DccTypes::RESUME(_) => DccTypes::RESUME((Some(filename.to_string()), Some(data))),
           DccTypes::CHAT => DccTypes::CHAT,
           DccTypes::CLOSE => DccTypes::CLOSE,
        }
    }
}

/// Receives a string and returns the type of dcc message
pub fn get_type(text: &str) -> Option<DccTypes> {
    match text {
        "DCC CHAT" => Some(DccTypes::CHAT),
        "DCC SEND" => Some(DccTypes::SEND((None, None))),
        "DCC CLOSE" => Some(DccTypes::CLOSE),
        "DCC RESUME" => Some(DccTypes::RESUME((None, None))),
        _ => None,
    }
}

/// Receives a string and returns true if it is DCC CLOSE type
pub fn received_dcc_close(msg: &str) -> bool {
    if let Some(dcc_type) = get_type(msg) {
        return dcc_type.is_dcc_close();
    }
    false
}

/// Returns true if message is DCC type
pub fn is_dcc_msg(msg: &str) -> bool {
    let first_byte = msg.as_bytes()[0];
    let last_byte = msg.as_bytes()[msg.len() - 1];
    first_byte == BYTE_ONE && last_byte == BYTE_ONE
}

/// This function will return Some(String) if the
/// message is a DCC message. Otherwise, it will return None
pub fn wrap_dcc_message(msg: &str) -> Option<String> {
    if !msg.contains("DCC") {
        return None;
    }

    let mut message = Vec::new();
    message.extend_from_slice(&DCC_WRAPPER);
    message.extend_from_slice(msg.as_bytes());
    message.extend_from_slice(&DCC_WRAPPER);

    if let Ok(wrapped_msg) = std::str::from_utf8(&message) {
        return Some(wrapped_msg.to_string());
    }

    None
}

/// Removes first and last character from a string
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
        let msg_to_wrap = "DCC chat 127.0.0.1 3000";
        let expected_msg = "\u{1}DCC chat 127.0.0.1 3000\u{1}";

        assert_eq!(
            wrap_dcc_message(msg_to_wrap).as_ref().unwrap(),
            expected_msg
        );
    }

    #[test]
    fn test_unwrap_dcc_message() {
        let msg_to_unwrap = "\u{1}DCC chat 127.0.0.1 3000\u{1}";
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
