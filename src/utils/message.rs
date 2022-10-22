use std::{
    io::{BufRead, Read, Write, BufReader},
    str::FromStr,
    str
};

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
        let line_to_write = format!("{} {}", command.to_string(), data);
        stream.write_all(line_to_write.as_bytes())?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Message> {
        let mut reader = BufReader::new(stream);
        let mut buf = Vec::<u8>::new();
        let _command_bytes = reader.read_until(b' ', &mut buf)?;
        let mut command = str::from_utf8(&buf).unwrap().to_owned();
        buf.clear();
        let _value_bytes = reader.read_until(b' ', &mut buf)?;
        let value = str::from_utf8(&buf).unwrap().to_owned();
        command.pop();
        buf.clear();
        let message = Message {
            command_type: Command::from_str(&command).unwrap(),
            value: value,
        };
        Ok(message)
    }
}
