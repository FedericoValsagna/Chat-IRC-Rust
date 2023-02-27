//! Run client from terminal. Used for testing
use krusty_krab::message::{Message, ServerMessage};
use krusty_krab::parser;
use krusty_krab::utils::utility_functions::line_ends_with_crlf;
use std::env::args;
use std::io::{self, BufRead, BufReader, ErrorKind, Stdin};
use std::net::TcpStream;

static CLIENT_ARGS: usize = 3;

pub fn connect() {
    let argv = args().collect::<Vec<String>>();
    if argv.len() != CLIENT_ARGS {
        println!("Invalid amount of arguments!");
        let app_name = &argv[0];
        println!("{:?} <host> <port>", app_name);
        return;
    }
    let address = argv[1].clone() + ":" + &argv[2];
    println!("Connecting to {:?}", address);
    let stdin: Stdin = io::stdin();
    let mut socket = TcpStream::connect(address).unwrap();
    for line in stdin.lock().lines() {
        let l = line.unwrap();
        // Check if the socket has been closed
        match socket.peer_addr() {
            Ok(_) => {
                // Socket is still open
                run_client(l, &mut socket);
            }
            Err(error) if error.kind() == ErrorKind::NotConnected => {
                println!(
                    "Socket has been closed, stopped reading from stdin. {}",
                    error
                );
                break;
            }
            Err(error) => {
                println!("Error ocurre with socket: {}", error)
            }
        }
    }
}

fn run_client(line: String, socket: &mut TcpStream) {
    client_run(line, socket).unwrap();
}

fn client_run(line: String, socket: &mut TcpStream) -> std::io::Result<()> {
    let message = parser::new_message(line);
    match message {
        Ok(msg) => match msg {
            ServerMessage::Operator(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Nick(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Pass(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Quit(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::PrivMsg(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::User(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Join(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Notice(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Part(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Names(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::List(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Invite(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Who(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::WhoIs(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Nicknames(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Topic(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Kick(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Away(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Mode(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::ServerQuit(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::Server(msg) => {
                write_to_socket(msg, socket);
            }
            ServerMessage::ClientInfo(msg) => {
                write_to_socket(msg, socket);
            }
        },
        _ => {
            println!("error");
        }
    }

    listen_from(socket);

    Ok(())
}

fn write_to_socket<T>(msg: T, socket: &mut TcpStream)
where
    T: Message,
{
    if let Err(err) = msg.write_to(socket) {
        println!("Error writing message to socket, {:?}", err);
    }
}

// Reads constantly from buffer until connection to server is lost
pub fn listen_from(socket: &mut TcpStream) {
    let mut reader = BufReader::new(socket.try_clone().unwrap());
    std::thread::spawn(move || loop {
        let mut buf = String::new();
        match reader.read_line(&mut buf) {
            Err(e) => {
                println!("Error while reading from socket!: {}", e);
                break;
            }
            Ok(m) => {
                // if m > 0 i have something to read from the socket
                if m > 0 && line_ends_with_crlf(buf.as_bytes()) {
                    buf.pop();
                    buf.pop();
                    println!("Incomming message from server: {:?}", buf);
                } else {
                    // the server was closed, therefore the socket is broken
                    continue;
                }
            }
        };
    });
}

fn main() {
    connect();
}
