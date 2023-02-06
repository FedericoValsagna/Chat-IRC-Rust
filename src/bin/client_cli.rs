//! Run client from terminal. Used for testing
use krusty_krab::dcc::is_dcc_msg;
use krusty_krab::logger::Logger;
use krusty_krab::message::{Message, ServerMessage};
use krusty_krab::parser;
use krusty_krab::utils::utility_functions::line_ends_with_crlf;
use std::env::args;
use std::io::{self, BufRead, BufReader, Stdin};
use std::net::{TcpStream, TcpListener};
use std::thread::JoinHandle;
use krusty_krab::dcc::handler;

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
        run_client(l, &mut socket);
    }
}

fn run_client(l: String, socket: &mut TcpStream) {
    client_run(l, socket).unwrap();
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
                if is_dcc_msg(&msg.text) {
                    open_ctc_connection(&msg.params);
                }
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
                    println!("recibi {:?}", buf);
                    check_for_ctc_connection(buf);
                } else {
                    // the server was closed, therefore the socket is broken
                    continue;
                }
            }
        };
    });
}

fn check_for_ctc_connection(buffer: String) {
    let server_message = parser::new_message(buffer);
    println!("server_message {:?}", server_message);
    match server_message {
        Ok(message) => {
            match message {
                ServerMessage::PrivMsg(data) => {
                    if !is_dcc_msg(&data.text) {
                        println!("no es un mensaje dcc");
                        return;
                    }
                    let ip = &data.params[4];
                    let mut port = data.params[5].to_owned();
                    port.pop();
                    port.pop();
                    let address = format!("{}:{}", ip, port);
                    if let Err(error) = TcpStream::connect(address) {
                        println!("error connecting to client {:?}", error);
                    }
                }
                _ => {
                    println!("No es un privmsg");
                }
            }
        }
        Err(_) => {
            // add logger
            println!("error at checking for connection");
        }
    }
}

fn open_ctc_connection(privmsg_params: &Vec<String>) {
    let ip = &privmsg_params[4];
    let port = &privmsg_params[5];
    println!("PORT AT SENDER: {}", port);
    let address = format!("{}:{}", ip, port);
    let mut logger = Logger::new();
    let mut handles: Vec<JoinHandle<()>> = vec![];
    match TcpListener::bind(address) {
        Ok(listener) => {
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    logger.info_log("New CTC connection received");
                    match stream {
                        Ok(socket) => {
                            let handle = std::thread::spawn(|| {
                                handler::handle(socket);
                            });
                            // handles.push(handle);
                        }
                        Err(_) => {
                            logger.error_log("Couldn't establish CTC connection");
                        }
                    }
                }

            });
        }
        Err(error) => {
            println!("{:?}", error);
        }
    }
}

fn main() {
    connect();
}
