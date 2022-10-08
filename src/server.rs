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
use crate::user_database::UserDatabase;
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
    let listener = TcpListener::bind(address)?;
    let db_manager = DatabaseManager::new("users");
    for stream in listener.incoming() {
        let connection: TcpStream = stream?;
        let mut client_stream: TcpStream = connection;
        handle_client(&mut client_stream)?;
    }
    Ok(())
}

fn handle_client(stream: &mut dyn Read) -> std::io::Result<()> {
    let user = User::read_from(stream);
    let mut db_manager = DatabaseManager::new("users");
    match user {
        Ok(data) => {
            // let db = UserDatabase::new("users", data);
            // db.parse_data()?;
            db_manager.start();
            db_manager.write(data);
            db_manager.stop();
        }
        Err(err) => {
            println!("An error occured: {}", err);
        }
    }
    Ok(())
}
