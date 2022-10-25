use std::{
    io::{Read, Write},
    str,
    str::FromStr,
};

use crate::parser::parser;

use super::{command, Command};

#[derive(Debug)]
pub struct Message {
    pub command_type: Command,
    pub value: String,
}

#[derive(Debug)]
pub struct MethodError;

impl Message {
    pub fn new(command_type: &str, value: &str) -> Result<Self, MethodError> {
        let parsed_command = match command::Command::from_str(command_type) {
            Ok(command) => command,
            Err(error) => return Err(error),
        };
        Ok(Self {
            command_type: parsed_command,
            value: value.to_string(),
        })
    }

    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command_type, &self.value)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &String,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Message> {
        Ok(parser::message_from(stream)?)
    }

    pub fn get_cmd(&self) -> &Command {
        &self.command_type
    }

    pub fn get_value(&self) -> &str {
        &self.value
    }
}
