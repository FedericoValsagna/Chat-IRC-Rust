pub mod handler;
pub mod connection;

const DCC_WRAPPER: &str = "^A";

/// Returns true if message is DCC type
pub fn is_dcc_msg(msg: &str) -> bool {
    &msg[..2] == DCC_WRAPPER
}

/// This function will return Some(String) if the
/// message is a DCC message. Otherwise, it will return None
pub fn wrap_dcc_message(msg: &str) -> Option<String> {
    if !msg.contains("DCC") {
        return None;
    }
    Some(format!("{}{}{}", DCC_WRAPPER, msg, DCC_WRAPPER))
}

#[cfg(test)]
mod nicknames_tests {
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
        let expected_msg = "^ADCC chat 127.0.0.1 300^A";

        assert_eq!(wrap_dcc_message(msg_to_wrap).as_ref().unwrap(), expected_msg);
    }

    #[test]
    fn test_is_dcc_message() {
        let msg = wrap_dcc_message("DCC chat 127.0.0.1 300");

        assert!(msg.is_some());
        assert!(is_dcc_msg(msg.as_ref().unwrap()));
    }
}
