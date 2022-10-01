//! Abre un puerto TCP en el puerto asignado por argv.
//! Escribe las lineas recibidas a stdout y las manda mediante el socket.
mod user;

use std::io::{Read, Write};
use std::fs::File;
use std::env::args;
use std::net::{TcpListener, TcpStream};

use crate::user::User;

static SERVER_ARGS: usize = 2;

fn main() -> Result<(), ()> {
    let argv = args().collect::<Vec<String>>();
    if argv.len() != SERVER_ARGS {
        println!("Invalid amount of arguments!");
        let app_name = &argv[0];
        println!("{:?} <host> <port>", app_name);
        return Err(());
    }

    let address = "0.0.0.0:".to_owned() + &argv[1];
    server_run(&address).unwrap();
    Ok(())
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

fn parse_data(data: User) -> std::io::Result<File> {
    let mut file = File::create("users")?;
    let User { nickname, hostname, username, server } = data;
    let line_to_write = format!("{},{},{},{}", nickname, hostname, username, server);
    file.write_all(line_to_write.as_bytes())?;
    Ok(file)
}

fn handle_client(stream: &mut dyn Read) -> std::io::Result<()> {
    let user = User::read_from(stream);
    match user {
        Ok(data) => {
            parse_data(data)?;
        }
        Err(err) => {
            println!("An error occured: {}", err);
        }
    }
    Ok(())
}
