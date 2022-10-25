//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket

use krusty_krab::db::dbmanager::DatabaseManager;
use krusty_krab::errors::error::Error;
use krusty_krab::parser::parser;
use krusty_krab::utils::Message;
use std::env::args;
use std::io::Read;
use std::net::{TcpListener, TcpStream};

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
                        nickname: "nickname".to_string(),
                        host_name: "hostname".to_string(),
                        username: "username".to_string(),
                        server: "server".to_string(),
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
            let connection: TcpStream = stream?;
            let mut client_stream: TcpStream = connection;
            Self::handle_client(&mut client_stream, &mut db_manager).unwrap();
        }
        Ok(())
    }

    fn handle_client(
        stream: &mut dyn Read,
        db_manager: &mut DatabaseManager,
    ) -> std::io::Result<()> {
        let message = parser::message_from(stream);
        db_manager.start();
        match message {
            Ok(data) => {
                let cmd = data.get_cmd();
                let v = data.get_value();
                println!("el valor es: {}", v.to_owned());
                match cmd {
                    krusty_krab::utils::Command::Pass => {
                        let val_exists = db_manager.value_exists(v.to_owned());
                        if val_exists {
                            return Err(Error {
                                name: String::from("ERR_ALREADYREGISTRED"),
                                message: "ERR_ALREADYREGISTRED".to_string(),
                            });
                        }
                        if v.trim().is_empty() {
                            println!("el valor es vacio? {}", v.trim().is_empty());
                            return Err(Error {
                                name: String::from("ERR_NEEDMOREPARAMS"),
                                message: "ERR_NEEDMOREPARAMS".to_string(),
                            });
                        }
                        db_manager.write(data);
                    },
                    krusty_krab::utils::Command::Nick => todo!(),
                    krusty_krab::utils::Command::User => todo!(),
                    krusty_krab::utils::Command::Server => todo!(),
                    krusty_krab::utils::Command::Oper => todo!(),
                    krusty_krab::utils::Command::Quit => todo!(),             
                }
                // db_manager.write(data);
            }
            Err(err) => {
                println!("An error occured: {}", err);
            }
        }
        db_manager.stop();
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
