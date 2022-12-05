//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket
use krusty_krab::channel::ChannelMap;
use krusty_krab::client_handler::client::ClientMap;
use krusty_krab::client_handler::handler_client::{ClientHandler, ClientMessageStatus};
use krusty_krab::errors::error::Error;
use krusty_krab::parser;
use krusty_krab::server::{RootServer, Server};
use krusty_krab::threads::signals::Signal;
use krusty_krab::utils::constants::{ROOT_PORT, ERR_SERVERALREADYCONNECTED, ERR_CONNECTIONTOROOT, CRLF};
use std::collections::HashMap;
use std::env::args;
use std::io::{Read, Write, BufReader, BufRead};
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
    for stream in listener.incoming() {
        println!("New connection received!: {:?}", stream);
        let mut connection: TcpStream = stream?;
        if let Some(mut root_server) = root.take() {
            if !root_server.root.is_online {
                root_server.root.read_from_recv();
            }
            if let Some(server) = spawn_new_child_server(&mut connection) {
                println!("Server connection");
                let port = server.port.to_owned();
                if root_server.servers.contains_key(&port) {
                    connection
                        .write_all(ERR_SERVERALREADYCONNECTED.as_bytes())
                        .unwrap();
                    continue;
                }
                root_server.add_server(&port, server);
            } else {
                if validate_incoming_server_msg(&connection, &mut root_server.servers) {
                    println!("continue...");
                    continue;
                }
                println!("Client connection");
                connect_client(
                    &channels,
                    &clients,
                    &client_satus,
                    connection,
                    &mut root_server.root.client_handles,
                    &root_server.root.sender,
                );
            }
        } else if let Some(mut server) = server.take() {
            if !server.is_online {
                println!("prendi el thread");
                server.read_from_recv();
            }
            println!("Conecto client!");
            connect_client(&channels, &clients, &client_satus, connection, &mut server.client_handles, &server.sender);
        }
    }
    Ok(())
}

fn validate_incoming_server_msg<T: Read>(stream: T, servers: &mut HashMap<String, Server>) -> bool {
    let mut reader = BufReader::new(stream);
    let mut buf = String::new();
    if let Ok(msg) = reader.read_line(&mut buf) {
        println!("MSG: {}", msg);
        if msg > 0 {
            if buf.contains("SQUIT") {
                let params: Vec<&str> = buf.split(' ').collect();
                if let Some(server) = servers.get_mut(params[1]) {
                    let sender = server.sender.lock().unwrap();
                    sender.send(Signal::Terminate).unwrap();
                    return true;
                }
            } else if buf.contains("SERVER") {
                println!("Entre a SERVER if");
                return true;
            }
        }
    }
    false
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

/// Spawns a new server that will be a child of the root server.
/// Returns true if a new child server was spawned.
fn spawn_new_child_server<C: Read>(connection: &mut C) -> Option<Server> {
    println!("entro a spawn_new_child_server");
    let mut reader = BufReader::new(connection);
    let mut buf = String::new();
    if let Ok(msg) = reader.read_line(&mut buf) {
        if msg > 0 {
            println!("leo buffer");
            if !buf.contains("SERVER") {
                return None;
            }
            if let Some(server) = parser::server_from(&buf) {
                return Some(server);
            }
        }
    }
    None
}

fn connect_to_root_server(port: &str) -> Result<(), Error> {
    let address = format!("0.0.0.0:{}", ROOT_PORT);
    match TcpStream::connect(address) {
        Ok(mut socket) => {
            let mut msg = format!("SERVER 1 {}", port);
            msg.push_str(CRLF);
            if let Err(_) = socket.write_all(msg.as_bytes()) {
                return Err(Error {
                    name: ERR_CONNECTIONTOROOT.to_string(),
                    message: "Failed to send connection message to root".to_string()
                });
            }
            Ok(())
        }
        Err(error) => {
            let message = format!("Connecting to root server failed: {}", error);
            Err(Error {
                name: ERR_CONNECTIONTOROOT.to_string(),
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
