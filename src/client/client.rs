//! The client gets connected through TCP to the address assigned by argv
//! It reads lines from stdin and then it sends them via socket
pub mod user;
use crate::user::User;
use crate::utils::Utils;
use std::env::args;
use std::net::TcpStream;
use std::io::{self, BufRead, stdin, Stdin};


static CLIENT_ARGS: usize = 3;

// A client is anything connecting to a server that is not another server.
// Client != Server --> isKindOf: Class Name
// Each client is distinguished from other clients by a unique
// nickname having a maximum length of nine (9) characters.
pub struct Client {
    nickname: String
}

impl Client {
    fn new(address: &str, stdin: &Stdin) -> Self {
        for line in stdin.lock().lines() {
            let l = line.unwrap();
            let index = utils.get_space_index(&l);
            let command = utils.command_from_line(&l, index);
            let value = utils.value_from_line(&l, index);
            client_run(&address, &command, &value).unwrap();
        }
        Self { nickname: "some_nickname".to_string() }
    }
    
    fn client_run(address: &str, command: &str, value: &str) -> std::io::Result<()> {
        let mut socket = TcpStream::connect(address)?;
        println!("The command is: {:?} and the value is: {:?}", command, value);
        let user: User = User {
            nickname: "naza".to_owned(),
            hostname: "my_hostname".to_owned(),
            username: "naza@gmail.com".to_owned(),
            server: "my_server".to_owned()
        };
        println!("Sending: {:?}", user);
        user.write_to(&mut socket).unwrap();
        Ok(())
    }
}

/// Returns a Result, either a successfull connection or an error
fn main() -> Result<(), ()> {
    let argv = args().collect::<Vec<String>>();
    if argv.len() != CLIENT_ARGS {
        println!("Invalid amount of arguments!");
        let app_name = &argv[0];
        println!("{:?} <host> <port>", app_name);
        return Err(());
    }

    let address = argv[1].clone() + ":" + &argv[2];
    println!("Connecting to {:?}", address);

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let l = line.unwrap();
        let index = get_space_index(&l);
        let command = command_from_line(&l, index);
        let value = value_from_line(&l, index);
        client_run(&address, &command, &value).unwrap();
    }
    Ok(())
}

/// Returns the index which separates the stdin input
fn get_space_index(line: &String) -> usize {
    let bytes = line.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }
    0
}

/// Returns a string which represents the command
fn command_from_line(line: &String, index: usize) -> String {
    line[0..index].to_string()
}

/// Returns a string which represents the command value
fn value_from_line(line: &String, index: usize) -> String {
    line[index+1..].to_string()
}

/// Client run receives an address a command type and a value associated to that command
/// 
/// Returns a Result, either a successfull sending of a socket or an error
fn client_run(address: &str, command: &str, value: &str) -> std::io::Result<()> {
    let mut socket = TcpStream::connect(address)?;
    println!("The command is: {:?} and the value is: {:?}", command, value);
    let user: User = User {
        nickname: "naza".to_owned(),
        hostname: "my_hostname".to_owned(),
        username: "naza@gmail.com".to_owned(),
        server: "my_server".to_owned()
    };
    println!("Sending: {:?}", user);
    user.write_to(&mut socket).unwrap();
    Ok(())
}
