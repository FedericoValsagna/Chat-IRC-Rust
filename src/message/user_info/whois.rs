use crate::{parser::{command::Command, parser}, message::Message};
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct WhoIsQueryMessage {
    pub command: Command,
    pub server: Option<String>,
    pub nickmasks: Option<Vec<String>>,
    pub params: Vec<String>,
}

impl Message for WhoIsQueryMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        params.is_empty()
    }
}
