//! The client gets connected through TCP to the address assigned by argv
//! It reads lines from stdin and then it sends them via socket
use krusty_krab::parser::parser;
use krusty_krab::utils::ServerMessage;
use krusty_krab::utils::{message::Message, utils};
use std::env::args;
use std::io::{self, BufRead, BufReader, Stdin};
use std::net::TcpStream;
use std::str;

static CLIENT_ARGS: usize = 3;

/*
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
        let command = utils::command_from_line(&l, index);
        let value = utils::value_from_line(&l, index);
        client_run(&command, &value, &mut socket).unwrap();
    }
    Ok(())
}
*/

<<<<<<< HEAD


// 
fn send_message(socket:TcpStream, command:&str, value: &str) -> Result<()>{
=======
fn client_run(command: &str, value: &str, socket: &mut TcpStream) -> std::io::Result<()> {
>>>>>>> 0288365374dfc1c8e1b34c8f023a5d63ceb1a5ef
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
            _ => {
                println!("error")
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
fn client_run(address: &str, command: &str, value: &str) -> Result<(TcpStream, Receiver)> {
    let mut socket = TcpStream::connect(address)?;


    match &self.address {
        Some(add) =>{
            let mut socket = TcpStream::connect(add)?;
            // Reads constantly from buffer until connection to server is lost
            // TODO: move this to its own function
            let mut reader = BufReader::new(socket.try_clone().unwrap());

            let (sender, receiver) = glib::MainContext::channel(glib::PRIORITY_DEFAULT);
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
                            sender.send(msg).unwrap();
                        } else {
                            // the server was closed, therefor to socket is broken
                            println!("Connection to the server lost");
                            break;
                        }
                    }
                };
            });
            return Ok(Some(receiver));
        }
        None => {
            return Ok(None);
        }
}
}
