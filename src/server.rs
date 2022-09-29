//! Abre un puerto TCP en el puerto asignado por argv.
//! Escribe las lineas recibidas a stdout y las manda mediante el socket.
mod user;
mod error;

use std::io::Read;
use std::env::args;
use std::net::{TcpListener, TcpStream};

use crate::error::AppError;
use crate::user::User;

static SERVER_ARGS: usize = 2;

fn main() -> Result<(), AppError> {
    let argv = args().collect::<Vec<String>>();
    if argv.len() != SERVER_ARGS {
        let message_first_line = String::from("Invalid amount of arguments!");

        let app_name = &argv[0];
        let message_second_line = format!("{:?} <host> <port>", app_name);
        let message = [message_first_line, message_second_line].join("\n");
        
        return Err(AppError{
            name: String::from("InvalidArguments"),
            code: 1,
            message,
        });
    }

    let address = "0.0.0.0:".to_owned() + &argv[1];
    match server_run(&address) {
        Ok(()) => return Ok(()),
        _ => {
            return Err(AppError{
                name: String::from("InvalidPort"),
                code: 1,
                message: String::from("Address couldn't bind. Try a different port!"),
            });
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
