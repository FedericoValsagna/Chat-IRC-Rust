//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket

use krusty_krab::db::dbmanager::DatabaseManager;
use krusty_krab::errors::error::Error;
use krusty_krab::parser::parser;
use krusty_krab::utils::message::PrivateMessage;
use krusty_krab::utils::user::{Client, ClientPool};
use krusty_krab::utils::ServerMessage;
use std::env::args;
use std::io::Read;
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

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
        // TODO: dbmanager is declared here, we should add a server config
        // and when the server starts all of the config it needs, including
        // this dbmanager, should be instantiated there
        let mut db_manager = DatabaseManager::new();
        let mut client_pool = ClientPool::new();
        let listener = TcpListener::bind(address)?;
        for stream in listener.incoming() {
            println!("New connection received!");
            let mut connection: TcpStream = stream?;
            // Timeout is used to avoid blocking when writing to client
            connection
                .set_read_timeout(Some(Duration::from_millis(100)))
                .expect("error setting timeout");
            let client = Client::new(connection.try_clone().unwrap());
            client_pool.add_client(client);
            // TODO: add multithreading and pass this function to the thread pool
            Self::handle_client(&mut connection, &mut db_manager, &mut client_pool).unwrap();
        }
        Ok(())
    }

    fn handle_client(
        stream: &mut dyn Read,
        db_manager: &mut DatabaseManager,
        clients: &mut ClientPool,
    ) -> std::io::Result<()> {
        db_manager.start();
        // TODO: add loop that reads constantly from stream. See client.rs for reference
        let message = parser::message_from(stream);
        println!("ESTA LLEGANDO UN MENSAJE");
        match message {
            Ok(data) => match data {
                ServerMessage::PrivMsg(data) => {
                    PrivateMessage::send_message(data.recievers, data.text, clients);
                }
                _ => {
                    // TODO: add different msg implementations, use PrivMsg as guide
                    db_manager.write(data);
                }
            },
            Err(err) => {
                println!("An error occured: {}", err);
            }
        }
        // commented because it breaks with privmsg
        //db_manager.stop();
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
