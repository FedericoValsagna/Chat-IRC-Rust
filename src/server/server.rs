//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket
use krusty_krab::channel::Channel;
use krusty_krab::client_handler::handler_client::ClientHandler;
use krusty_krab::errors::error::Error;
use krusty_krab::threads::thread_pool::ThreadPool;
use std::collections::HashMap;
use std::env::args;
use std::net::{TcpListener, TcpStream};
use std::str;
use std::sync::{Arc, Mutex};

static SERVER_ARGS: usize = 2;

pub fn start() -> Result<(), Error> {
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
    match server_run(&address) {
        Ok(_) => {}
        Err(_) => {}
    }
    Ok(())
}

fn server_run(address: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(address)?;
    let pool = ThreadPool::new(10);
    let map: Arc<Mutex<HashMap<String, TcpStream>>> = Arc::new(Mutex::new(HashMap::new()));
    let channels: Arc<Mutex<HashMap<String, Option<Channel>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    for stream in listener.incoming() {
        println!("New connection received!");
        let connection: TcpStream = stream?;
        let channels = Arc::clone(&channels);
        let mut handler = match ClientHandler::new(connection, channels) {
            Ok(handler) => handler,
            Err(error) => {
                eprintln!("Could not create handler for client, with error: {error:?}");
                continue;
            }
        };

        let map = Arc::clone(&map);
        pool.execute(move || {
            handler.handle(map);
        });
    }
    Ok(())
}

fn main() {
    match start() {
        Ok(_) => {}
        Err(e) => {
            println!("error running server: {:?}", e);
        }
    }
}
