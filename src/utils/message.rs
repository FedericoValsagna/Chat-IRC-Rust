use std::{
    io::{self, BufRead, Read, Write},
    str::FromStr,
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
        let size_command_be = (self.command_type.to_string().len() as u32).to_be_bytes();
        stream.write_all(&size_command_be)?;
        stream.write_all(command.to_string().as_bytes())?;
        let size_value_be = (self.value.len() as u32).to_be_bytes();
        stream.write_all(&size_value_be)?;
        stream.write_all(data.as_bytes())?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Message> {
        // what we need to figure out is how to read from the stream
        // this is hardcoding the message so far
        let mut cursor = io::Cursor::new("NICK nazarena_rueda");
        let mut buf = vec![];
        let command_bytes = cursor
            .read_until(b' ', &mut buf)
            .expect("reading from cursor won't fail");
        let mut command = Self::deserialize_input(stream, command_bytes - 1)?;
        buf.clear();
        let bytes_to_substract = command_bytes - 1;
        let _value_bytes = cursor
            .read_until(b' ', &mut buf)
            .expect("reading from cursor won't fail");
        let value = Self::deserialize_input(stream, bytes_to_substract)?;
        buf.clear();
        command.pop(); // had a "/n" at the end
        let message = Message {
            command_type: Command::from_str(&command).unwrap(),
            value,
        };
        Ok(message)
    }

    fn deserialize_input(stream: &mut dyn Read, n_buffer: usize) -> Result<String, std::io::Error> {
        let mut n_buff = Vec::with_capacity(n_buffer);
        for _ in 0..n_buffer {
            n_buff.push(0)
        }
        stream.read(&mut n_buff)?; // read x amount of bytes from the stream
        let size = Self::read_be_u32(&mut n_buff.as_slice());
        let mut input_buf = vec![0; size as usize];
        stream.read(&mut input_buf)?;
        let input_str = std::str::from_utf8(&input_buf).expect("Error when reading value");
        let input = input_str.to_owned();
        Ok(input)
    }

    fn read_be_u32(input: &mut &[u8]) -> u32 {
        let (int_bytes, rest) = input.split_at(std::mem::size_of::<u32>());
        *input = rest;
        u32::from_be_bytes(int_bytes.try_into().unwrap())
    }
}
