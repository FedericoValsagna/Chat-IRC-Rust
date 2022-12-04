//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket
use krusty_krab::channel::ChannelMap;
use krusty_krab::client_handler::handler_client::{ClientHandler, ClientMap, ClientMessageStatus};
use krusty_krab::errors::error::Error;
use std::collections::HashMap;
use std::env::args;
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::{str, thread};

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
    if let Err(e) = server_run(&address) {
        let message = format!("Error running server: {:?}", e);
        return Err(Error {
            name: String::from("RunningServerError"),
            message,
        });
    }
    Ok(())
}

fn server_run(address: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(address)?;
    let map: ClientMap = Arc::new(Mutex::new(HashMap::new()));
    let map_data: ClientMessageStatus = Arc::new(Mutex::new(HashMap::new()));
    let channels: ChannelMap = Arc::new(Mutex::new(HashMap::new()));
    for stream in listener.incoming() {
        println!("New connection received!");
        let connection: TcpStream = stream?;
        let channels = Arc::clone(&channels);
        match ClientHandler::new(connection, channels) {
            Ok(handler) => {
                let map = Arc::clone(&map);
                let map_data = Arc::clone(&map_data);
                let mut handler = handler;
                thread::spawn(move || loop {
                    if !handler.handle(&map, &map_data) {
                        break;
                    }
                });
            }
            Err(error) => {
                eprintln!("Could not create handler for client, with error: {error:?}");
            }
        };
    }
    Ok(())
}

fn main() {
    if let Err(e) = start() {
        println!("error running server: {:?}", e);
    }
}
