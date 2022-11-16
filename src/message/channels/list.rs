use crate::message::Message;
use crate::parser::command::Command;
use crate::parser::parser_file;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct ListMessage {
    pub command: Command,
    pub channels: Option<Vec<String>>,
    // pub server: Option<i32>, TODO: add when we have multiple servers
    pub params: Vec<String>,
}

impl Message for ListMessage {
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
        let message = parser_file::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }
    fn validate_params_amount(_params: Vec<String>) -> bool {
        false
    }
}
