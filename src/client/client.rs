//! The client gets connected through TCP to the address assigned by argv
//! It reads lines from stdin and then it sends them via socket
use crate::parser::parser;
use crate::utils::ServerMessage;
use crate::utils::{message::Message, utils};
use std::env::args;
use std::io::{self, BufRead, Stdin};
use std::net::TcpStream;

static CLIENT_ARGS: usize = 3;

// A client is anything connecting to a server that is not another server.
// Client != Server --> isKindOf: Class Name
// Each client is distinguished from other clients by a unique
// nickname having a maximum length of nine (9) characters.
pub struct Client {
    nickname: String,
    hostname: String,
    username: String,
    server: String,
}

impl Client {
    pub fn new() -> Result<Self, ()> {
        let argv = args().collect::<Vec<String>>();
        if argv.len() != CLIENT_ARGS {
            println!("Invalid amount of arguments!");
            let app_name = &argv[0];
            println!("{:?} <host> <port>", app_name);
            return Err(());
        }
        let address = argv[1].clone() + ":" + &argv[2];
        println!("Connecting to {:?}", address);
        let stdin: Stdin = io::stdin();
        for line in stdin.lock().lines() {
            let l = line.unwrap();
            let index = utils::get_space_index(&l);
            let command = utils::command_from_line(&l, index);
            let value = utils::value_from_line(&l, index);
            Self::client_run(&address, &command, &value).unwrap();
        }
        Ok(Self {
            nickname: "some_nickname".to_string(),
            hostname: "".to_string(),
            username: "".to_string(),
            server: "".to_string(),
        })
    }

    pub fn client_run(address: &str, command: &str, value: &str) -> std::io::Result<()> {
        let mut socket = TcpStream::connect(address)?;
        println!(
            "The command is: {:?} and the value is: {:?}",
            command, value
        );
        let message = parser::new_message(command, value);
        match message {
            Ok(msg) => match msg {
                ServerMessage::Operator(msg) => {
                    msg.write_to(&mut socket).unwrap();
                }
                ServerMessage::Nick(msg) => {
                    msg.write_to(&mut socket).unwrap();
                }
                ServerMessage::Pass(msg) => {
                    msg.write_to(&mut socket).unwrap();
                }
                ServerMessage::Quit(msg) => {
                    msg.write_to(&mut socket).unwrap();
                }
                ServerMessage::PrivMsg(msg) => {
                    msg.write_to(&mut socket).unwrap();
                }
                _ => {
                    println!("error")
                }
            },
            _ => {
                println!("error");
            }
        }
        Ok(())
    }
}

pub fn client_run(address: &str, command: &str, value: &str) -> std::io::Result<()> {
    let mut socket = TcpStream::connect(address)?;
    println!(
        "The command is: {:?} and the value is: {:?}",
        command, value
    );
    let message = parser::new_message(command, value);
    match message {
        Ok(msg) => match msg {
            ServerMessage::Operator(msg) => {
                msg.write_to(&mut socket).unwrap();
            }
            ServerMessage::Nick(msg) => {
                msg.write_to(&mut socket).unwrap();
            }
            ServerMessage::Pass(msg) => {
                msg.write_to(&mut socket).unwrap();
            }
            ServerMessage::Quit(msg) => {
                msg.write_to(&mut socket).unwrap();
            }
            ServerMessage::PrivMsg(msg) => {
                msg.write_to(&mut socket).unwrap();
            }
            _ => {
                println!("error")
            }
        },
        _ => {
            println!("error");
        }
    }
    Ok(())
}
