pub mod command;

use self::command::Command;
use crate::{
    dcc::wrap_dcc_message,
    message::{
        channels::{
            invite::InviteMessage, join::JoinMessage, kick::KickMessage, list::ListMessage,
            mode::ModeMessage, names::NamesMessage, part::PartMessage, topic::TopicMessage,
        },
        communication::{
            away_msg::AwayMessage, notice_msg::NoticeMessage, priv_msg::PrivateMessage,
        },
        connection::{
            nick::NickMessage, oper::OperatorMessage, password::PasswordMessage, quit::QuitMessage,
            user::UserMessage,
        },
        info::who::WhoQueryMessage,
        info::{nicknames::NicknamesMessage, whois::WhoIsQueryMessage},
        server::{
            client_information::ClientInfoMsg, server_msg::ServerMsg,
            server_quit::ServerQuitMessage,
        },
        ServerMessage,
    },
    utils::{constants::CRLF, utility_functions::line_ends_with_crlf},
};

use std::{
    collections::HashMap,
    fmt::Error,
    io::{BufRead, BufReader},
    net::TcpStream,
    str,
    str::FromStr,
};

pub fn message_to_write(command: &Command, data: &[String]) -> String {
    let mut line_to_write = format!("{} {}", command, data.join(" "));
    line_to_write.push_str(CRLF);
    line_to_write
}

pub fn cmd_params_from(params: &str) -> Vec<String> {
    let params: Vec<&str> = params.split(' ').collect();
    params.iter().map(|param| param.to_string()).collect()
}

pub fn remove_crlf(buffer: &str) -> &str {
    let mut chars = buffer.chars();
    chars.next_back();
    chars.next_back();
    chars.as_str()
}

fn get_cmd_and_params(buf: String) -> (Option<String>, String, String) {
    let message: Vec<&str> = buf.split(' ').collect();
    let is_broadcast = message[0].contains(':');
    let cmd = if is_broadcast { message[1] } else { message[0] };
    let params = if is_broadcast {
        message[2..].join(" ")
    } else {
        message[1..].join(" ")
    };
    let broadcast_sender = if is_broadcast {
        let sender = message[0];
        Some(sender[1..].to_string())
    } else {
        None
    };
    (broadcast_sender, cmd.to_string(), params)
}

pub fn message_from(reader: &mut BufReader<TcpStream>) -> Result<ServerMessage, Error> {
    let mut buf = String::new();
    match reader.read_line(&mut buf) {
        Ok(data) => {
            if data > 0 && line_ends_with_crlf(buf.as_bytes()) {
                buf.pop(); // remove CR
                buf.pop(); // remove LF
                let message = self::new_message(buf);
                match message {
                    Ok(msg) => return Ok(msg),
                    _ => return Err(Error {}),
                }
            }
        }
        Err(_) => return Err(Error {}),
    }
    Err(Error {})
}

pub fn new_message(buf: String) -> Result<ServerMessage, Error> {
    let (broadcast_sender, cmd, strparams) = get_cmd_and_params(buf);
    let is_broadcast = broadcast_sender.is_some();
    let parsed_command = match Command::from_str(&cmd) {
        Ok(command) => command,
        Err(_error) => return Err(Error {}),
    };
    let mut params = self::cmd_params_from(&strparams);
    if params.len() == 1 && params[0].is_empty() {
        params = vec![];
    }
    match parsed_command {
        Command::Pass => Ok(ServerMessage::Pass(PasswordMessage {
            command: parsed_command,
            password: if params.is_empty() {
                "".to_string()
            } else {
                params[0].to_owned()
            },
            params,
            is_broadcast,
            broadcast_sender,
        })),
        Command::Nick => Ok(ServerMessage::Nick(NickMessage {
            command: parsed_command,
            nickname: if params.is_empty() {
                "".to_string()
            } else {
                params[0].to_owned()
            },
            hopcount: if params.is_empty() {
                0
            } else {
                params[1].parse::<i32>().unwrap()
            },
            params,
            is_broadcast,
            broadcast_sender,
        })),
        Command::User => Ok(ServerMessage::User(UserMessage {
            command: parsed_command,
            username: if params.is_empty() {
                "".to_string()
            } else {
                params[0].to_owned()
            },
            hostname: if params.is_empty() {
                "".to_string()
            } else {
                params[1].to_owned()
            },
            servername: if params.is_empty() {
                "".to_string()
            } else {
                params[2].to_owned()
            },
            realname: if params.is_empty() {
                "".to_string()
            } else {
                params[3].to_owned()
            },
            params,
            is_broadcast,
            broadcast_sender,
        })),
        Command::Oper => {
            let user = if params.is_empty() {
                "".to_string()
            } else {
                params[0].to_owned()
            };
            let password = if params.is_empty() {
                "".to_string()
            } else {
                params[1].to_owned()
            };
            Ok(ServerMessage::Operator(OperatorMessage {
                command: parsed_command,
                user,
                password,
                params,
                is_broadcast,
                broadcast_sender,
            }))
        }
        Command::Quit => {
            let quit_text = params[0..].join(" ");
            Ok(ServerMessage::Quit(QuitMessage {
                command: parsed_command,
                quit: Some(quit_text),
                params,
                is_broadcast,
                broadcast_sender,
            }))
        }
        Command::Privmsg => {
            let recievers: Vec<&str> = if params.is_empty() {
                vec![]
            } else {
                params[0].split(',').collect()
            };
            let mut channels = vec![];
            let mut nicknames = vec![];
            recievers.iter().for_each(|param| {
                let param = param.to_string();
                if param.contains('#') {
                    channels.push(param);
                } else {
                    nicknames.push(param);
                }
            });
            let text = &params[1..].join(" ");
            let wrapped_text = wrap_dcc_message(text);
            let text = if wrapped_text.is_some() {
                wrapped_text.as_ref().unwrap()
            } else {
                text
            };
            Ok(ServerMessage::PrivMsg(PrivateMessage {
                command: parsed_command,
                recievers: nicknames,
                channel_receivers: channels,
                text: text.to_string(),
                is_broadcast,
                broadcast_sender,
                params,
            }))
        }
        Command::Join => {
            let mut channels_map = HashMap::new();
            params.iter().for_each(|param| {
                let channel_key_pair: Vec<&str> = param.split(',').collect();
                if channel_key_pair.len() > 1 {
                    channels_map.insert(
                        channel_key_pair[0].to_string(),
                        Some(channel_key_pair[1].to_string()),
                    );
                } else {
                    channels_map.insert(channel_key_pair[0].to_string(), None);
                }
            });
            Ok(ServerMessage::Join(JoinMessage {
                command: parsed_command,
                channels: channels_map,
                params,
                is_broadcast,
                broadcast_sender,
            }))
        }
        Command::Notice => {
            let recievers: Vec<&str> = if params.is_empty() {
                vec![]
            } else {
                params[0].split(',').collect()
            };
            let recievers: Vec<String> = recievers.iter().map(|param| param.to_string()).collect();
            let text = &params[1..].join(" ");
            Ok(ServerMessage::Notice(NoticeMessage {
                command: parsed_command,
                recievers,
                text: text.to_string(),
                params,
                is_broadcast,
                broadcast_sender,
            }))
        }
        Command::Part => {
            let channels: Vec<&str> = params[0].split(',').collect();
            let channels: Vec<String> = channels.iter().map(|param| param.to_string()).collect();
            Ok(ServerMessage::Part(PartMessage {
                command: parsed_command,
                channels,
                params,
                is_broadcast,
                broadcast_sender,
            }))
        }
        Command::List => {
            let channels: Vec<&str> = if params.is_empty() {
                vec![]
            } else {
                params[0].split(',').collect()
            };
            let channels: Vec<String> = channels.iter().map(|param| param.to_string()).collect();
            Ok(ServerMessage::List(ListMessage {
                command: parsed_command,
                channels: Some(channels),
                params,
                is_broadcast,
                broadcast_sender,
            }))
        }
        Command::Invite => {
            let nickname: String = if params.is_empty() {
                "".to_string()
            } else {
                params[0].to_owned()
            };
            let channel: String = if params.is_empty() {
                "".to_string()
            } else {
                params[1].to_owned()
            };
            Ok(ServerMessage::Invite(InviteMessage {
                command: parsed_command,
                nickname,
                channel,
                params,
                is_broadcast,
                broadcast_sender,
            }))
        }
        Command::Names => {
            if !params.is_empty() {
                let channels: Vec<&str> = if params.is_empty() {
                    vec![]
                } else {
                    params[0].split(',').collect()
                };
                let channels = channels.iter().map(|param| param.to_string()).collect();
                return Ok(ServerMessage::Names(NamesMessage {
                    command: parsed_command,
                    channels: Some(channels),
                    params,
                    is_broadcast,
                    broadcast_sender,
                }));
            }
            Ok(ServerMessage::Names(NamesMessage {
                command: parsed_command,
                channels: None,
                params,
                is_broadcast,
                broadcast_sender,
            }))
        }
        Command::Who => {
            if params.len() == 2 {
                let query = &params[0];
                let oper = &params[1];
                let oper_flag = oper == "o";
                Ok(ServerMessage::Who(WhoQueryMessage {
                    command: parsed_command,
                    query: query.to_string(),
                    oper_flag,
                    params,
                    is_broadcast,
                    broadcast_sender,
                }))
            } else if params.len() == 1 {
                Ok(ServerMessage::Who(WhoQueryMessage {
                    command: parsed_command,
                    query: params[0].to_string(),
                    oper_flag: false,
                    params,
                    is_broadcast,
                    broadcast_sender,
                }))
            } else {
                Ok(ServerMessage::Who(WhoQueryMessage {
                    command: parsed_command,
                    query: "".to_string(),
                    oper_flag: false,
                    params,
                    is_broadcast,
                    broadcast_sender,
                }))
            }
        }
        Command::WhoIs => {
            if params.len() > 1 && params[0].contains('!') {
                // If first param has an & then its a server, example: &server nickname1, nickname2
                let nickmasks: Vec<&str> = params[1].split(',').collect();
                let nickmasks: Vec<String> =
                    nickmasks.iter().map(|param| param.to_string()).collect();
                Ok(ServerMessage::WhoIs(WhoIsQueryMessage {
                    command: parsed_command,
                    server: Some(params[0].to_string()),
                    nickmasks: Some(nickmasks),
                    params,
                    is_broadcast,
                    broadcast_sender,
                }))
            } else if !params.is_empty() {
                let nickmasks: Vec<&str> = params[0].split(',').collect();
                let nickmasks: Vec<String> =
                    nickmasks.iter().map(|param| param.to_string()).collect();
                Ok(ServerMessage::WhoIs(WhoIsQueryMessage {
                    command: parsed_command,
                    server: None,
                    nickmasks: Some(nickmasks),
                    params,
                    is_broadcast,
                    broadcast_sender,
                }))
            } else {
                Ok(ServerMessage::WhoIs(WhoIsQueryMessage {
                    command: parsed_command,
                    server: None,
                    nickmasks: None,
                    params,
                    is_broadcast,
                    broadcast_sender,
                }))
            }
        }
        Command::Topic => {
            if params.len() == 1 {
                Ok(ServerMessage::Topic(TopicMessage {
                    command: parsed_command,
                    channel: params[0].to_string(),
                    topic: None,
                    params,
                    is_broadcast,
                    broadcast_sender,
                }))
            } else {
                let topic = &params[1..].join(" ");
                Ok(ServerMessage::Topic(TopicMessage {
                    command: parsed_command,
                    channel: params[0].to_string(),
                    topic: Some(topic.to_string()),
                    params,
                    is_broadcast,
                    broadcast_sender,
                }))
            }
        }
        Command::Nicknames => Ok(ServerMessage::Nicknames(NicknamesMessage {
            command: parsed_command,
            params,
        })),
        Command::Kick => Ok(ServerMessage::Kick(KickMessage {
            command: parsed_command,
            channel: params[0].to_string(),
            user: params[1].to_string(),
            params,
            is_broadcast,
            broadcast_sender,
        })),
        Command::Away => Ok(ServerMessage::Away(AwayMessage {
            command: parsed_command,
            message: if params.is_empty() {
                None
            } else {
                Some(params.join(" "))
            },
            is_broadcast,
            broadcast_sender,
            params,
        })),
        Command::Mode => Ok(ServerMessage::Mode(ModeMessage {
            command: parsed_command,
            name: params[0].to_owned(),
            sub_commands: params[1].to_owned(),
            additional_keyword: if params.len() < 3 {
                None
            } else {
                Some(params[2].to_owned())
            },
            params,
            is_broadcast,
            broadcast_sender,
        })),
        Command::ServerQuit => Ok(ServerMessage::ServerQuit(ServerQuitMessage {
            command: parsed_command,
            server_port: params[0].to_owned(),
            comment: params[1].to_owned(),
            params,
            is_broadcast,
            broadcast_sender,
        })),
        Command::Server => Ok(ServerMessage::Server(ServerMsg {
            command: parsed_command,
            server_port: params[2].to_owned(),
            hop_count: params[1].to_owned(),
            name: params[0].to_owned(),
            params,
        })),
        Command::ClientInfo => Ok(ServerMessage::ClientInfo(ClientInfoMsg {
            command: parsed_command,
            params,
        })),
    }
}

pub fn message_from_str(message: &str) -> Result<ServerMessage, Error> {
    self::new_message(message.to_string())
}

#[cfg(test)]
mod parser_tests {
    use crate::message::communication::priv_msg::PrivateMessage;
    use crate::message::{connection::password::PasswordMessage, ServerMessage};
    use crate::parser::{command, message_to_write, CRLF};

    use super::{cmd_params_from, new_message};

    #[test]
    fn message_to_write_stream() {
        let cmd = command::Command::Pass;
        let mut params = Vec::<String>::new();
        params.push("secret_password".to_string());

        let str_message = message_to_write(&cmd, &params);
        let mut expected_msg = String::from("PASS secret_password");
        expected_msg.push_str(CRLF);

        assert_eq!(str_message, expected_msg);
    }

    #[test]
    fn params_from_data_string() {
        let nick_params = "mickey_mouse 0";
        let params = cmd_params_from(nick_params);

        assert_eq!(params[0], "mickey_mouse");
        assert_eq!(params[1], "0");
    }

    #[test]
    fn create_new_message() {
        let input = String::from("PASS secret_password");
        let server_message = new_message(input).unwrap();
        let mut params = Vec::<String>::new();
        params.push("secret_password".to_string());
        let expected_message = ServerMessage::Pass(PasswordMessage {
            command: command::Command::Pass,
            password: "secret_password".to_string(),
            params,
            is_broadcast: false,
            broadcast_sender: None,
        });
        assert_eq!(server_message, expected_message);
    }

    #[test]
    fn create_private_message() {
        let input = String::from("PRIVMSG Eugene Hello World!");
        let privmsg = new_message(input).unwrap();
        let recievers = vec!["Eugene".to_string()];
        let expected_message = ServerMessage::PrivMsg(PrivateMessage {
            command: command::Command::Privmsg,
            recievers,
            channel_receivers: vec![],
            text: "Hello World!".to_string(),
            is_broadcast: false,
            broadcast_sender: None,
            params: vec![
                "Eugene".to_string(),
                "Hello".to_string(),
                "World!".to_string(),
            ],
        });

        assert_eq!(privmsg, expected_message);
    }

    #[test]
    fn create_dcc_message() {
        let input = String::from("PRIVMSG Eugene DCC CHAT chat 127.0.0.1 3000");
        let privmsg = new_message(input).unwrap();
        let recievers = vec!["Eugene".to_string()];
        let expected_message = ServerMessage::PrivMsg(PrivateMessage {
            command: command::Command::Privmsg,
            recievers,
            channel_receivers: vec![],
            text: "^ADCC CHAT chat 127.0.0.1 3000^A".to_string(),
            is_broadcast: false,
            broadcast_sender: None,
            params: vec![
                "Eugene".to_string(),
                "DCC".to_string(),
                "CHAT".to_string(),
                "chat".to_string(),
                "127.0.0.1".to_string(),
                "3000".to_string(),
            ],
        });

        assert_eq!(privmsg, expected_message);
    }
}
