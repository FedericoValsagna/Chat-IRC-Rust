use crate::{
    message::Message,
    parser::{self, command::Command},
};
use std::io::Write;

/// This struct models nicknames message in our server.  
/// `command`: a command representing the action to be performed.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct ServerMsg {
    pub command: Command,
    pub server_port: String,
    pub hop_count: String,
    pub name: String,
    pub params: Vec<String>,
}

/// This is the common trait for Nicknames Message.  
impl Message for ServerMsg {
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

#[cfg(test)]
mod server_msg_tests {
}
