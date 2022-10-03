//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket
pub mod user;
mod user_database;

use std::io::Read;
use std::env::args;
use std::net::{TcpListener, TcpStream};
use crate::user::User;
use crate::user_database::UserDatabase;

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

fn handle_client(stream: &mut dyn Read) -> std::io::Result<()> {
    let user = User::read_from(stream);
    match user {
        Ok(data) => {
            let db = UserDatabase::new("users", data);
            db.parse_data()?;
        }
        Err(err) => {
            println!("An error occured: {}", err);
        }
    }
    Ok(())
}
