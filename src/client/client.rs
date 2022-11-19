//! The client gets connected through TCP to the address assigned by argv
//! It reads lines from stdin and then it sends them via socket
use krusty_krab::message::{Message, ServerMessage};
use krusty_krab::parser::parser_file;
use krusty_krab::utils::utility_functions;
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
        let index = utility_functions::get_space_index(&l);
        run_client(index, l, &mut socket);
    }
    Ok(())
}

fn run_client(index: usize, l: String, socket: &mut TcpStream) {
    let command: String;
    let mut value = "".to_string();
    if index == 0 {
        command = l;
    } else {
        command = utility_functions::command_from_line(&l, index);
        value = utility_functions::value_from_line(&l, index);
    }
    client_run(&command, &value, socket).unwrap();
}

fn client_run(command: &str, value: &str, socket: &mut TcpStream) -> std::io::Result<()> {
    println!(
        "The command is: {:?} and the value is: {:?}",
        command, value
    );
    let message = parser_file::new_message(command, value);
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

fn write_to_socket<T>(msg: T, socket: &mut TcpStream)
where
    T: Message,
{
    if let Err(err) = msg.write_to(socket) {
        println!("Error writing message to socket, {:?}", err);
    }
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
                    println!("recieved {:?}", msg);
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
