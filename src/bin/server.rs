//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket
use krusty_krab::channel::ChannelMap;
use krusty_krab::client_handler::client::ClientMap;
use krusty_krab::client_handler::handler_client::{ClientHandler, ClientMessageStatus};
use krusty_krab::errors::error::Error;
use krusty_krab::server::Server;
use krusty_krab::threads::signals::Signal;
use std::collections::HashMap;
use std::env::args;
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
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
    let port = &argv[1];
    let address = "0.0.0.0:".to_owned() + port;
    if let Err(e) = server_run(&address, port) {
        let message = format!("Error running server: {:?}", e);
        return Err(Error {
            name: String::from("RunningServerError"),
            message,
        });
    }
    Ok(())
}

fn server_run(address: &str, port: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(address)?;
    let clients: ClientMap = Arc::new(Mutex::new(HashMap::new()));
    let channels: ChannelMap = Arc::new(Mutex::new(HashMap::new()));
    let mut server = Server::new(port);
    let client_satus: ClientMessageStatus = Arc::new(Mutex::new(HashMap::new()));
    for stream in listener.incoming() {
        println!("New connection received!: {:?}", stream);
        let connection: TcpStream = stream?;
        server.read_from_recv();
        connect_client(
            &channels,
            &clients,
            &client_satus,
            connection,
            &mut server.client_handles,
            &server.sender,
        );
    }
    Ok(())
}

fn connect_client(
    channels: &ChannelMap,
    clients: &ClientMap,
    client_status: &ClientMessageStatus,
    connection: TcpStream,
    handles: &mut Vec<Option<JoinHandle<()>>>,
    server_sender: &Arc<Mutex<Sender<Signal>>>,
) {
    let channels = Arc::clone(channels);
    let server_sender = Arc::clone(server_sender);
    match ClientHandler::new(connection, channels, server_sender) {
        Ok(handler) => {
            let clients = Arc::clone(clients);
            let client_status = Arc::clone(client_status);
            let mut handler = handler;
            let handle = Some(thread::spawn(move || loop {
                if handler.handle(&clients, &client_status) {
                    break;
                }
            }));
            handles.push(handle);
        }
        Err(error) => {
            eprintln!("Could not create handler for client, with error: {error:?}");
        }
    };
}

fn main() {
    if let Err(e) = start() {
        eprintln!("error running server: {e:?}");
    }
}
