//! The client gets connected through TCP to the address assigned by argv
//! It reads lines from stdin and then it sends them via socket
use crate::parser::parser;
use crate::utils::ServerMessage;
use crate::utils::{message::Message, utils};
use std::env::args;
use std::str;
use gtk::glib::{MainContext, self, Receiver};
use std::io::{self, BufRead, Stdin, BufReader};
use std::net::TcpStream;

static CLIENT_ARGS: usize = 3;

// A client is anything connecting to a server that is not another server.
// Client != Server --> isKindOf: Class Name
// Each client is distinguished from other clients by a unique
// nickname having a maximum length of nine (9) characters.
pub struct Client {
    nickname: Option<String>,
    hostname: Option<String>,
    username: Option<String>,
    server: Option<String>,
    address: Option<String>,
    pub receiver: Option<Receiver<String>>,
    socket: Option<TcpStream>,
}

impl Client {
    pub fn new() -> Result<Self, ()> {
        Ok(Self {
            nickname: Some("".to_string()),
            hostname: Some("".to_string()),
            username: Some("".to_string()),
            server: Some("".to_string()),
            address: Some("".to_string()),
            receiver: None,
            socket: None,
        })
    }
}

impl Client {
    pub fn new() -> Result<Self, ()> {
        Ok(Self {
            nickname: Some("".to_string()),
            hostname: Some("".to_string()),
            username: Some("".to_string()),
            server: Some("".to_string()),
            address: Some("".to_string()),
            receiver: None,
            socket: None,
        })
    }



    pub fn client_run(&mut self) -> Result<Option<Receiver<String>>, std::io::Error>{
        
        match &self.address {
            Some(add) =>{
                let mut socket = TcpStream::connect(add)?;

                // Reads constantly from buffer until connection to server is lost
                // TODO: move this to its own function
                let mut reader = BufReader::new(socket.try_clone().unwrap());

                let (sender, receiver) = glib::MainContext::channel(glib::PRIORITY_DEFAULT);
                std::thread::spawn(move || loop {
                    let mut buf = Vec::new();
                    match reader.read_until(b'\0', &mut buf) {
                        Err(e) => {
                            println!("Error while reading from socket!: {}", e);
                            break;
                        }
                        Ok(m) => {
                            // if m > 0 i have something to read from the socket
                            if m > 0 {
                                let mut msg = str::from_utf8(&buf).unwrap().to_owned();
                                msg.pop();

                                println!("recibi {:?}", msg);
                                sender.send(msg).unwrap();
                            } else {
                                // the server was closed, therefor to socket is broken
                                println!("Connection to the server lost");
                                break;
                            }
                        }
                    };
                });
                Ok(Some(receiver))
            }
            None => {
                Ok(None)
            }
        }
    }
    pub fn send_message(&self, command: &str, value: &str) -> Result<(), std::io::Error> {
        match &self.address {
            Some(addr) =>{
                let mut socket = TcpStream::connect(addr)?;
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
                return Ok(());
            }
            None => {
                return Ok(());
            }
        }
    }
    pub fn set_parameters(&mut self,nickname:&String, hostname:&String, username:&String, server:&String, address:&String){  
        self.nickname = Some(nickname.to_string());
        self.hostname = Some(hostname.to_string());
        self.username = Some(username.to_string());
        self.server = Some(server.to_string());
        self.address = Some(address.to_string());
    }
}