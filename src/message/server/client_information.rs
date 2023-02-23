use crate::{
    client::Client,
    errors::{InternalServerError, MessageError},
    message::Message,
    parser::{self, command::Command},
    threads::signals::Signal,
};
use std::{
    io::Write,
    sync::{mpsc::Sender, Arc, Mutex},
};

#[derive(PartialEq, Eq, Debug)]
pub struct ClientInfoMsg {
    pub command: Command,
    pub params: Vec<String>,
}

impl Message for ClientInfoMsg {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &[String],
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        params.len() != 8
    }
}

impl ClientInfoMsg {
    pub fn execute_client_information(
        sender: &Arc<Mutex<Sender<Signal>>>,
        data: &ClientInfoMsg,
    ) -> Result<(), InternalServerError> {
        if Self::validate_params_amount(data.params.clone()) {
            return Err(InternalServerError::MessageError(
                MessageError::ErrNeedmoreparams,
            ));
        }
        let registered_client = build_client_data(data);
        let signal = Signal::ClientInfo(registered_client);
        match sender.lock().unwrap().send(signal) {
            Ok(_) => Ok(()),
            Err(_) => Err(InternalServerError::MessageError(MessageError::ErrSendRes)),
        }
    }
}

fn build_client_data(data: &ClientInfoMsg) -> Client {
    Client {
        nickname: Some(data.params[0].to_string()),
        hostname: Some(data.params[1].to_string()),
        username: Some(data.params[2].to_string()),
        realname: Some(data.params[3].to_string()),
        password: Some(data.params[4].to_string()),
        server: Some(data.params[5].to_string()),
        is_registered: Some(data.params[6] == "true"),
        is_operator: Some(data.params[7] == "true"),
        is_away: false,
        away_msg: None,
        is_invisible: Some(false),
        is_server_notice_receiver: Some(false),
        socket: None,
    }
}

#[cfg(test)]
mod client_info_tests {
    use crate::{message::Message, mocks::registered_clients_mock::ClientMock, parser::command};

    use super::{build_client_data, ClientInfoMsg};

    #[test]
    fn test_invalid_amount_of_params() {
        let client_info_data: ClientInfoMsg = ClientInfoMsg {
            command: command::Command::ClientInfo,
            params: vec![],
        };

        let are_params_valid = ClientInfoMsg::validate_params_amount(client_info_data.params);

        assert_ne!(are_params_valid, false)
    }

    #[test]
    fn test_build_client_data() {
        let client = ClientMock::mock_client();
        let mut client_info_data: ClientInfoMsg = ClientInfoMsg {
            command: command::Command::ClientInfo,
            params: vec![],
        };
        client_info_data.params.push(client.nickname.unwrap());
        client_info_data.params.push(client.hostname.unwrap());
        client_info_data.params.push(client.username.unwrap());
        client_info_data.params.push(client.realname.unwrap());
        client_info_data.params.push(client.password.unwrap());
        client_info_data.params.push(client.server.unwrap());
        client_info_data.params.push("false".to_string());
        client_info_data.params.push("true".to_string());
        client_info_data.params.push("false".to_string());
        client_info_data.params.push("".to_string());
        client_info_data.params.push("false".to_string());
        client_info_data.params.push("false".to_string());
        client_info_data.params.push("".to_string());

        let built_client = self::build_client_data(&client_info_data);
        println!("{:?}", built_client);

        assert_eq!(built_client.nickname, Some("mickey_mouse".to_string()));
        assert_eq!(built_client.hostname, Some("8081".to_string()));
        assert_eq!(built_client.username, Some("mickey_mouse".to_string()));
        assert_eq!(built_client.realname, Some("Micheal Mouse".to_string()));
        assert_eq!(built_client.password, Some("Goofy123".to_string()));
        assert_eq!(built_client.server, Some("8081".to_string()));
        assert_eq!(built_client.is_registered, Some(false));
        assert_eq!(built_client.is_operator, Some(true));
        assert_eq!(built_client.is_away, false);
        assert_eq!(built_client.away_msg, None);
        assert_eq!(built_client.is_invisible, Some(false));
        assert_eq!(built_client.is_server_notice_receiver, Some(false));
    }
}
