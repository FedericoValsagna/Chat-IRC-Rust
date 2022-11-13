//! The client gets connected through TCP to the address assigned by argv
//! It reads lines from stdin and then it sends them via socket
use krusty_krab::message::{Message, ServerMessage};
use krusty_krab::parser::parser;
use krusty_krab::utils::utils;
use std::env::args;
use std::io::{self, BufRead, BufReader, Stdin};
use std::net::TcpStream;
use std::str;

static CLIENT_ARGS: usize = 3;

pub fn connect() -> Result<(), ()> {
    let argv = args().collect::<Vec<String>>();
    if argv.len() != CLIENT_ARGS {
        println!("Invalid amount of arguments!");
        let app_name = &argv[0];
        println!("{:?} <host> <port>", app_name);
        return Err(());
    }
    let address = argv[1].clone() + ":" + &argv[2];
    println!("Connecting to {:?}", address);
    let stdin: Stdin = io::stdin();
    let mut socket = TcpStream::connect(address).unwrap();
    for line in stdin.lock().lines() {
        let l = line.unwrap();
        let index = utils::get_space_index(&l);
        run_client(index, l, &mut socket);
    }
    Ok(())
}

fn run_client(index: usize, l: String, socket: &mut TcpStream) {
    let mut command = "".to_string();
    let mut value = "".to_string();
    if index == 0 {
        command = l;
    } else {
        command = utils::command_from_line(&l, index);
        value = utils::value_from_line(&l, index);
    }
    client_run(&command, &value, socket).unwrap();
}

fn client_run(command: &str, value: &str, socket: &mut TcpStream) -> std::io::Result<()> {
    println!(
        "The command is: {:?} and the value is: {:?}",
        command, value
    );
    let message = parser::new_message(command, value);
    match message {
        Ok(msg) => match msg {
            ServerMessage::Operator(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::Nick(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::Pass(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::Quit(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::PrivMsg(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::User(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::Join(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::Notice(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::Part(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::Names(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::List(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::Invite(msg) => {
                msg.write_to(socket).unwrap();
            }
            ServerMessage::Who(msg) => {
                msg.write_to(socket).unwrap();
            }
        },
        _ => {
            println!("error");
        }
    }

    // Reads constantly from buffer until connection to server is lost
    // TODO: move this to its own function
    listen_from(socket);

    Ok(())
}

pub fn listen_from(socket: &mut TcpStream) {
    let mut reader = BufReader::new(socket.try_clone().unwrap());
    std::thread::spawn(move || loop {
        let mut buf = Vec::new();
        match reader.read_until(b'\0', &mut buf) {
            Err(e) => {
                println!("Error while reading from socket!: {}", e);
                break;
            }
            Ok(m) => {
                // if m > 0 i have something to read from the socket
                if m > 0 {
                    let mut msg = str::from_utf8(&buf).unwrap().to_owned();
                    msg.pop();
                    println!("recibi {:?}", msg);
                } else {
                    // the server was closed, therefor to socket is broken
                    // println!("Connection to the server lost");
                    continue;
                }
            }
        };
    });
}

fn main() {
    match connect() {
        Ok(_) => {
            println!("Connected to server!");
        }
        _ => {
            println!("Error connecting!");
        }
    }
}
