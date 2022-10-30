use std::{
    fmt::Error,
    io::{BufRead, BufReader, Read},
    str,
    str::FromStr,
};

use crate::parser::parser;
use crate::utils::{
    message::{
        NickMessage, OperatorMessage, PasswordMessage, PrivateMessage, QuitMessage, UserMessage,
    },
    Command, ServerMessage,
};

pub fn message_to_write(command: &Command, data: &Vec<String>) -> String {
    let line_to_write = format!("{} {}", command.to_string(), data.join(" "));
    line_to_write
}

pub fn cmd_params_from(params: &str) -> Vec<String> {
    let params: Vec<&str> = params.split(' ').collect();
    params.iter().map(|param| param.to_string()).collect()
}

pub fn message_from(stream: &mut dyn Read) -> Result<ServerMessage, Error> {
    // TOOD: redear should be outside the parser. Parser should only reciev
    // a String and parse it to the message.
    // Reading should occur inside a loop (we might need multithreads to get
    // it working correctly)
    let mut reader = BufReader::new(stream);
    let mut buf = Vec::<u8>::new();
    let _command_bytes = reader.read_until(b' ', &mut buf);
    let mut command = str::from_utf8(&buf).unwrap().to_owned();
    buf.clear();
    let _value_bytes = reader.read_until(b'\0', &mut buf);
    let value = str::from_utf8(&buf).unwrap().to_owned();
    command.pop();
    buf.clear();
    let message = self::new_message(&command, &value);
    match message {
        Ok(msg) => Ok(msg),
        _ => {
            return Err(Error {});
        }
    }
}

pub fn new_message(cmd: &str, strparams: &str) -> Result<ServerMessage, Error> {
    println!("CMD IS: {:?}", cmd);
    let parsed_command = match Command::from_str(cmd) {
        Ok(command) => command,
        Err(_error) => {
            return Err(Error {})
        }
    };
    let params = parser::cmd_params_from(strparams);
    println!("Comando: {:?}, Cadena: {:?}, Lista de parámetros: {:?}", cmd, strparams, params);
    match parsed_command {
        Command::Pass => {
            return Ok(ServerMessage::Pass(PasswordMessage {
                command: parsed_command,
                password: params[0].to_owned(),
                params,
            }));
        }
        Command::Nick => {
            return Ok(ServerMessage::Nick(NickMessage {
                command: parsed_command,
                nickname: params[0].to_owned(),
                hopcount: params[1].parse::<i32>().unwrap(),
                params,
            }));
        }
        Command::User => {
            return Ok(ServerMessage::User(UserMessage {
                command: parsed_command,
                username: params[0].to_string(),
                hostname: params[1].to_string(),
                servername: params[2].to_string(),
                realname: params[3].to_string(),
                params,
            }))
        }
        Command::Oper => {
            return Ok(ServerMessage::Operator(OperatorMessage {
                command: parsed_command,
                user: params[0].to_string(),
                password: params[1].to_string(),
                params,
            }))
        }
        Command::Quit => {
            return Ok(ServerMessage::Quit(QuitMessage {
                command: parsed_command,
                quit: params[0].to_string(),
                params,
            }));
        }
        Command::Privmsg => {
            let recievers: Vec<&str> = params[0].split(',').collect();
            let recievers: Vec<String> = recievers.iter().map(|param| param.to_string()).collect();
            let text = &params[1..].join(" ");
            return Ok(ServerMessage::PrivMsg(PrivateMessage {
                command: parsed_command,
                recievers,
                text: text.to_string(),
                params,
            }));
        }
        _ => Err(Error {}),
    }
}
