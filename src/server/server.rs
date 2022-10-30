//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket
use krusty_krab::client_handler::handler_client::ClientHandler;
use krusty_krab::db::dbmanager::DatabaseManager;
use krusty_krab::errors::error::Error;
use krusty_krab::parser::parser;
use krusty_krab::threads::thread_pool::ThreadPool;
use krusty_krab::utils::message::PrivateMessage;
use krusty_krab::utils::{Message, ServerMessage};
use std::collections::HashMap;
use std::env::args;
use std::net::{TcpListener, TcpStream};
use std::str;
use std::sync::{Arc, Mutex};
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
        let listener = TcpListener::bind(address)?;
        let pool = ThreadPool::new(10);
        let map: Arc<Mutex<HashMap<String, TcpStream>>> = Arc::new(Mutex::new(HashMap::new()));
        for stream in listener.incoming() {
            println!("New connection received!");
            let connection: TcpStream = stream?;
            // Timeout is used to avoid blocking when writing to client
            connection
                .set_read_timeout(Some(Duration::from_millis(100)))
                .expect("error setting timeout");
            let mut handler = match ClientHandler::new(connection) {
                Ok(handler) => handler,
                Err(error) => {
                    eprintln!("Could not create handler for client, with error: {error:?}");
                    continue;
                }
            };

            let map = Arc::clone(&map);
            pool.execute(move || {
                handler.handle(map);
            })
        }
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
