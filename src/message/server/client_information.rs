use crate::{
    errors::error::{self, Error},
    message::Message,
    parser::{self, command::Command},
    server::Server,
    threads::signals::Signal, client_handler::registered_client::RegisteredClient,
};
use std::{
    io::Write,
    sync::{mpsc::Sender, MutexGuard},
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

    pub fn handle_client_information(&self, sender: Sender<Signal>) -> Result<(), Error> {
        if self.params.len() != 8 {
            return Err(Error {
                name: "".to_string(),
                message: "".to_string(),
            });
        }
        let registered_client = RegisteredClient{
            nickname: self.params[0].to_string(),
            hostname: self.params[1].to_string(),
            username: self.params[2].to_string(),
            realname: self.params[3].to_string(),
            password: self.params[4].to_string(),
            server: self.params[5].to_string(),
            is_registered: self.params[6] == "true",
            is_operator: self.params[7] == "true",
        };
        let signal = Signal::ClientInfo(registered_client);
        sender.send(signal);
        Ok(())
    }

}



#[cfg(test)]
mod client_info_tests {}
