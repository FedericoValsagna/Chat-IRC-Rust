//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket
use krusty_krab::channel::ChannelMap;
use krusty_krab::client_handler::client::ClientMap;
use krusty_krab::client_handler::handler_client::{ClientHandler, ClientMessageStatus};
use krusty_krab::errors::error::Error;
use krusty_krab::parser;
use krusty_krab::server::{RootServer, Server};
use krusty_krab::utils::constants::ROOT_PORT;
use std::collections::HashMap;
use std::env::args;
use std::io::{Read, Write};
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
    if port != ROOT_PORT {
        connect_to_root_server(port)?;
    }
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
    let mut root = RootServer::new("root_server", port);
    let mut server: Option<Server> = None;
    let client_satus: ClientMessageStatus = Arc::new(Mutex::new(HashMap::new()));
    if root.is_none() {
        let name = format!("server_{}", port);
        server = Some(Server::new(&name, port, "1"));
    }
    let mut handles = vec![];
    for stream in listener.incoming() {
        println!("New connection received!: {:?}", stream);
        let mut connection: TcpStream = stream?;
        if let Some(mut root_server) = root.take() {
            if !root_server.root.is_online {
                root_server.root.read_from_recv();
            }
            if let Some(server) = spawn_new_child_server(&mut connection) {
                let port = server.port.to_owned();
                if root_server.servers.contains_key(&port) {
                    connection
                        .write_all("SERVER_CONNECTION FAILED".as_bytes())
                        .unwrap();
                    continue;
                }
                root_server.add_server(&port, server);
                connection
                    .write_all("SERVER_CONNECTION ACCEPTED".as_bytes())
                    .unwrap();
            } else {
                connect_client(
                    &channels,
                    &clients,
                    &client_satus,
                    connection,
                    &mut handles,
                    &root_server.root.sender,
                );
            }
        } else if let Some(mut server) = server.take() {
            server.read_from_recv();
            connect_client(&channels, &clients, &client_satus, connection, &mut handles, &server.sender);
            println!("debug2");
        }
    }
    join_handles(handles);
    Ok(())
}

fn connect_client(
    channels: &ChannelMap,
    clients: &ClientMap,
    client_status: &ClientMessageStatus,
    connection: TcpStream,
    handles: &mut Vec<JoinHandle<()>>,
    server_sender: &Arc<Mutex<Sender<String>>>,
) {
    let channels = Arc::clone(channels);
    let server_sender = Arc::clone(server_sender);
    match ClientHandler::new(connection, channels, server_sender) {
        Ok(handler) => {
            let clients = Arc::clone(clients);
            let client_status = Arc::clone(client_status);
            let mut handler = handler;
            let handle = thread::spawn(move || loop {
                if handler.handle(&clients, &client_status) {
                    break;
                }
            });
            handles.push(handle);
        }
        Err(error) => {
            eprintln!("Could not create handler for client, with error: {error:?}");
        }
    };
}

fn join_handles(handles: Vec<JoinHandle<()>>) {
    for thread in handles {
        if let Err(err) = thread.join() {
            eprintln!("Error joining thread: {err:?}");
        } else {
            println!("closed thread!");
        }
    }
}

/// Spawns a new server that will be a child of the root server.
/// Returns true if a new child server was spawned.
fn spawn_new_child_server<C: Read>(connection: &mut C) -> Option<Server> {
    let mut buf = String::new();
    connection.read_to_string(&mut buf).unwrap();
    if !buf.contains("SERVER 1") {
        return None;
    }
    if let Some(server) = parser::server_from(&buf) {
        return Some(server);
    }
    None
}

fn connect_to_root_server(port: &str) -> Result<(), Error> {
    let address = format!("0.0.0.0:{}", ROOT_PORT);
    match TcpStream::connect(address) {
        Ok(mut socket) => {
            let msg = format!("SERVER 1 {}", port);
            socket.write_all(msg.as_bytes()).unwrap();
            Ok(())
        }
        Err(error) => {
            let message = format!("Connecting server to main server failed: {}", error);
            Err(Error {
                name: "SERVER_CONNECTION_FAILED".to_string(),
                message,
            })
        }
    }
}

fn main() {
    if let Err(e) = start() {
        println!("error running server: {:?}", e);
    }
}
