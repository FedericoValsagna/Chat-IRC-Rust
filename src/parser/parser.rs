use std::{
    io::{BufRead, BufReader, Read, Write},
    str,
    str::FromStr,
};

use crate::utils::{Command, Message};

pub fn parse_write_data(
    command: &Command,
    data: &String,
    stream: &mut dyn Write,
) -> Result<(), std::io::Error> {
    let line_to_write = format!("{} {}", command.to_string(), data);
    stream.write_all(line_to_write.as_bytes())?;
    Ok(())
}

pub fn parse_read_data(stream: &mut dyn Read) -> Result<Message, std::io::Error> {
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
