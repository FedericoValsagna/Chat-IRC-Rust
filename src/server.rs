//! Abre un puerto TCP en el puerto asignado por argv.
//! Escribe las lineas recibidas a stdout y las manda mediante el socket.
mod user;

use std::io::Read;
use std::env::args;
use std::net::{TcpListener, TcpStream};

use crate::user::User;

static SERVER_ARGS: usize = 2;

fn main() -> Result<(), ServerError> {
    let argv = args().collect::<Vec<String>>();
    if argv.len() != SERVER_ARGS {
        println!("Invalid amount of arguments!");
        let app_name = &argv[0];
        println!("{:?} <host> <port>", app_name);
        return Err(ServerError::InvalidArguments);
    }

    let address = "0.0.0.0:".to_owned() + &argv[1];
    match server_run(&address) {
        Ok(()) => return Ok(()),
        _ => {
            println!("Address couldn't bind. Try a different port!");
            return Err(ServerError::InvalidPort);
        }
    };
}

fn server_run(address: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(address)?;
    for stream in listener.incoming() {
        let connection: TcpStream = stream?;
        let mut client_stream: TcpStream = connection;
        handle_client(&mut client_stream)?;
    }
    Ok(())
}

fn handle_client(stream: &mut dyn Read) -> std::io::Result<()> {
    let user = User::read_from(stream);
    println!("Received {:?}", user);
    Ok(())
}


#[derive(Debug, PartialEq, Eq)]
pub enum ServerError {
    InvalidArguments,
    InvalidPort,
}
