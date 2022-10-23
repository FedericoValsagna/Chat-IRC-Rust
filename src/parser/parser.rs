use std::{
    io::{BufRead, BufReader, Read},
    str,
    str::FromStr,
};

use crate::utils::{Command, Message};

pub fn message_to_write(
    command: &Command,
    data: &String,
) -> String {
    let line_to_write = format!("{} {}", command.to_string(), data);
    line_to_write
}

pub fn message_from(stream: &mut dyn Read) -> Result<Message, std::io::Error> {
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
