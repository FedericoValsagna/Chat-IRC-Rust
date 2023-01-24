use crate::{
    client::Client,
    errors::error::Error,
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
        !params.is_empty()
    }
}

impl ClientInfoMsg {
    pub fn execute_client_information(
        sender: &Arc<Mutex<Sender<Signal>>>,
        data: ClientInfoMsg,
    ) -> Result<(), Error> {
        if data.params.len() != 8 {
            return Err(Error {
                name: "".to_string(),
                message: "".to_string(),
            });
        }
        let registered_client = Client {
            nickname: Some(data.params[0].to_string()),
            hostname: Some(data.params[1].to_string()),
            username: Some(data.params[2].to_string()),
            realname: Some(data.params[3].to_string()),
            password: Some(data.params[4].to_string()),
            server: Some(data.params[5].to_string()),
            is_registered: Some(data.params[6] == "true"),
            is_operator: Some(data.params[7] == "true"),
            is_away: Some(false),
            is_invisible: Some(false),
            is_server_notice_receiver: Some(false),
            socket: None,
        };
        let signal = Signal::ClientInfo(registered_client);
        match sender.lock().unwrap().send(signal) {
            Ok(_) => Ok(()),
            Err(_) => Err(Error {
                name: "".to_string(),
                message: "".to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod client_info_tests {}
