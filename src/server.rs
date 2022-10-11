//! The server opens up a TCP port in the assigned port by argv
//! It reads lines received through stdout and sends them through the socket
pub mod user;
mod user_database;
mod dbmanager;
mod error;

use std::io::Read;
use std::env::args;
use std::net::{TcpListener, TcpStream};
use crate::error::Error;
use crate::user::User;
use crate::dbmanager::DatabaseManager;

static SERVER_ARGS: usize = 2;

fn main() -> Result<(), Error> {
    let argv = args().collect::<Vec<String>>();
    if argv.len() != SERVER_ARGS {
        let message_first_line = String::from("Invalid amount of arguments!");

        let app_name = &argv[0];
        let message_second_line = format!("{:?} <host> <port>", app_name);
        let message = [message_first_line, message_second_line].join("\n");
        
        return Err(Error{
            name: String::from("InvalidArguments"),
            message,
        });
    }

    let address = "0.0.0.0:".to_owned() + &argv[1];
    match server_run(&address) {
        Ok(()) => return Ok(()),
        _ => {
            return Err(Error{
                name: String::from("InvalidPort"),
                message: String::from("Address couldn't bind. Try a different port!"),
            });
        }
    };
}

fn server_run(address: &str) -> std::io::Result<()> {
    // TODO: dbmanager is declared here, we should add a database config
    // and when the server starts all of the config it needs, including
    // this dbmanager, should be instantiated there
    let mut db_manager = DatabaseManager::new("users");
    let listener = TcpListener::bind(address)?;
    for stream in listener.incoming() {
        let connection: TcpStream = stream?;
        let mut client_stream: TcpStream = connection;
        handle_client(&mut client_stream, &mut db_manager)?;
    }
    Ok(())
}

fn handle_client(stream: &mut dyn Read, db_manager: &mut DatabaseManager) -> std::io::Result<()> {
    let user = User::read_from(stream);
    db_manager.start();
    match user {
        Ok(data) => {
            db_manager.write(data);
        }
        Err(err) => {
            println!("An error occured: {}", err);
        }
    }
    db_manager.stop();
    Ok(())
}
