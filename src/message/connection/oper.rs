use crate::message::Message;
use crate::parser::command::Command;
use crate::parser::parser_file;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct OperatorMessage {
    pub command: Command,
    pub user: String,
    pub password: String,
    pub params: Vec<String>,
}

impl Message for OperatorMessage {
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

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}
