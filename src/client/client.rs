//! The client gets connected through TCP to the address assigned by argv
//! It reads lines from stdin and then it sends them via socket
use krusty_krab::parser::parser;
use krusty_krab::utils::ServerMessage;
use krusty_krab::utils::{message::Message, utils};
use std::env::args;
use std::io::{self, BufRead, Stdin, BufReader};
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
    for line in stdin.lock().lines() {
        let l = line.unwrap();
        let index = utils::get_space_index(&l);
        let command = utils::command_from_line(&l, index);
        let value = utils::value_from_line(&l, index);
        client_run(&address, &command, &value).unwrap();
    }
    Ok(())
}

fn client_run(address: &str, command: &str, value: &str) -> std::io::Result<()> {
    let mut socket = TcpStream::connect(address)?;
    println!(
        "The command is: {:?} and the value is: {:?}",
        command, value
    );
    let message = parser::new_message(command, value);
    match message {
        Ok(msg) => match msg {
            ServerMessage::Operator(msg) => {
                msg.write_to(&mut socket).unwrap();
            }
            ServerMessage::Nick(msg) => {
                msg.write_to(&mut socket).unwrap();
            }
            ServerMessage::Pass(msg) => {
                msg.write_to(&mut socket).unwrap();
            }
            ServerMessage::Quit(msg) => {
                msg.write_to(&mut socket).unwrap();
            }
            ServerMessage::PrivMsg(msg) => {
                msg.write_to(&mut socket).unwrap();
            }
            _ => {
                println!("error")
            }
        },
        _ => {
            println!("error");
        }
    }


    let mut reader = BufReader::new(socket.try_clone().unwrap());
    std::thread::spawn(move || loop {
        let mut buf = Vec::new();
        match reader.read_until(b'\0', &mut buf) {
            Err(e) => {
                match e.kind() {
                    io::ErrorKind::WouldBlock => {
                        println!("Would block!");
                        break;
                    }
                    _ => {
                        panic!("got an errror {}", e);
                    }
                }
            }
            Ok(m)=> {
                if m > 0 {
                    // TODO: deserialize message from server and handle the message received
                    let mut msg = str::from_utf8(&buf).unwrap().to_owned();
                    msg.pop();
                    println!("recibi {:?}", msg);
                } else {
                    println!("Connection to the server lost");
                    break;
                }
            }
        }
    });
    println!("finish thread");
    Ok(())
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
