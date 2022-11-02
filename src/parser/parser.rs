use std::{
    fmt::Error,
    io::{BufRead, BufReader, Read},
    net::TcpStream,
    str,
    str::FromStr, collections::HashMap,
};

use crate::{parser::parser, utils::message::JoinMessage};
use crate::utils::{
    message::{
        NickMessage, OperatorMessage, PasswordMessage, PrivateMessage, QuitMessage, UserMessage,
    },
    Command, ServerMessage,
};

pub fn message_to_write(command: &Command, data: &Vec<String>) -> String {
    let mut line_to_write = format!("{} {}", command.to_string(), data.join(" "));
    line_to_write.push('\0');
    line_to_write
}

pub fn cmd_params_from(params: &str) -> Vec<String> {
    let params: Vec<&str> = params.split(' ').collect();
    params.iter().map(|param| param.to_string()).collect()
}

pub fn message_from(reader: &mut BufReader<TcpStream>) -> Result<ServerMessage, Error> {
    let mut buf = Vec::<u8>::new();
    match reader.read_until(b'\0', &mut buf) {
        Ok(data) => {
            if data > 0 {
                let mut m = str::from_utf8(&buf).unwrap().to_owned();
                m.pop();
                let split_message: Vec<&str> = m.split(" ").collect();
                let cmd = split_message[0];
                let params = split_message[1..].join(" ");
                let message = self::new_message(cmd, &params);
                match message {
                    Ok(msg) => return Ok(msg),
                    _ => return Err(Error {}),
                }
            }
        }
        Err(_) => return Err(Error {}),
    }
    return Err(Error {});
}

pub fn new_message(cmd: &str, strparams: &str) -> Result<ServerMessage, Error> {
    let parsed_command = match Command::from_str(cmd) {
        Ok(command) => command,
        Err(_error) => return Err(Error {}),
    };
    let params = parser::cmd_params_from(strparams);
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
        Command::Join => {
            // ["#foo,bar", "#foo,bar", "#foo"]
            let mut channels_map = HashMap::new();
            params.iter().for_each(|param| {
                let channel_key_pair: Vec<&str> = param.split(',').collect();
                // ["#foo", "bar"] o ["#foo"]
                if channel_key_pair.len() > 1 {
                    channels_map.insert(channel_key_pair[0].to_string(), Some(channel_key_pair[1].to_string()));
                } else {
                    channels_map.insert(channel_key_pair[0].to_string(), None);
                }
            });
            Ok(ServerMessage::Join(JoinMessage {
                command: parsed_command,
                channels: channels_map,
                params
            }))
        }
        _ => Err(Error {}),
    }
}
