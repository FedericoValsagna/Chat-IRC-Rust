//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket

use krusty_krab::client::client::{self, Client};
use krusty_krab::db::dbmanager::DatabaseManager;
use krusty_krab::errors::error::Error;
use krusty_krab::parser::parser;
use std::env::args;
use std::io::{BufRead, BufReader, Read};
use std::net::{TcpListener, TcpStream};
use std::thread;

static SERVER_ARGS: usize = 2;

// In addition to the nickname, all servers must have the
// following information about all clients: the real name of the host
// that the client is running on, the username of the client on that
// host, and the server to which the client is connected.

pub struct Server {
    nickname: String,
    host_name: String,
    username: String,
    server: String,
}

impl Server {
    pub fn new() -> Result<Self, Error> {
        let argv = args().collect::<Vec<String>>();
        if argv.len() != SERVER_ARGS {
            let message_first_line = String::from("Invalid amount of arguments!");

            let app_name = &argv[0];
            let message_second_line = format!("{:?} <host> <port>", app_name);
            let message = [message_first_line, message_second_line].join("\n");

            return Err(Error {
                name: String::from("InvalidArguments"),
                message,
            });
        }

        let address = "0.0.0.0:".to_owned() + &argv[1];
        match Self::server_run(&address) {
            Ok(()) => {
                return Ok({
                    Server {
                        nickname: "".to_string(),
                        host_name: argv[1].to_owned(),
                        username: "".to_string(),
                        server: "".to_string(),
                    }
                })
            }
            _ => {
                return Err(Error {
                    name: String::from("InvalidPort"),
                    message: String::from("Address couldn't bind. Try a different port!"),
                });
            }
        };
    }

    fn server_run(address: &str) -> std::io::Result<()> {
        // TODO: dbmanager is declared here, we should add a database config
        // and when the server starts all of the config it needs, including
        // this dbmanager, should be instantiated there
        let mut db_manager = DatabaseManager::new();
        let listener = TcpListener::bind(address)?;
        for stream in listener.incoming() {
            let mut client_stream: TcpStream = stream?;
            let mut client = client::Client::new().unwrap();
            client.set_hostname(&"127.0.0.1".to_owned());

            Self::handle_client(&mut client_stream, &mut db_manager, &client).unwrap();
        }
        Ok(())
    }

    fn handle_client(
        stream: &mut dyn Read,
        db_manager: &mut DatabaseManager,
        client: &Client,
    ) -> Result<(), std::io::Error> {
        // Reads constantly from buffer ensuring all messages are from the same client
        let mut reader = BufReader::new(stream);
        thread::spawn(move || loop {
            let mut buf = Vec::new();
            match reader.read_until(b'\0', &mut buf) {
                Err(e) => {
                    println!("Error while reading from socket!: {}", e);
                    break;
                }
                Ok(m) => {
                    // if m > 0 i have something to read from the socket
                    if m > 0 {
                        let message = parser::message_from(stream);
                        db_manager.start();
                        match message {
                            Ok(data) => {
                                match data {
                                    krusty_krab::utils::ServerMessage::Pass(m) => {
                                        // create the instance of client once the password has been provieded
                                        let mut client = client::Client::new().unwrap();
                                        client.set_password(&m.password);
                                        db_manager.write(data);
                                        
                                    }
                                    krusty_krab::utils::ServerMessage::Nick(_) => todo!(),
                                    krusty_krab::utils::ServerMessage::User(_) => todo!(),
                                    krusty_krab::utils::ServerMessage::Operator(_) => todo!(),
                                    krusty_krab::utils::ServerMessage::Quit(_) => todo!(),
                                    krusty_krab::utils::ServerMessage::PrivMsg(_) => todo!(),
                                }
                                // db_manager.write(data);
                            }
                            Err(err) => {
                                println!("An error occured: {}", err);
                            }
                        }
                    } else {
                        // the server was closed, therefore the socket is broken
                        println!("Different client?");
                        break;
                    }
                    db_manager.stop();
                }
            };
        });
        Ok(())
    }
}

fn main() {
    match Server::new() {
        Ok(_) => {}
        Err(e) => {
            println!("Failed starting server: {:?}", e);
        }
    }
}
