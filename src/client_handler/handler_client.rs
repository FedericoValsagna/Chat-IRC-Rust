use std::{net::TcpStream};

use crate::{db::dbmanager::DatabaseManager, errors::error::Error, utils::user::Client};

pub struct ClientHandler {
    db: DatabaseManager,
    stream: TcpStream,
    client_connection: Client,
}

impl ClientHandler {
    pub fn new(db: DatabaseManager, stream: TcpStream) -> Result<Self, Error> {
        let client_connection = Self::new_connection_from(stream.try_clone().unwrap());

        Ok(Self {
            db,
            stream,
            client_connection,
        })
    }

    pub fn get_stream(&self) -> TcpStream {
        self.stream.try_clone().unwrap()
    }

    pub fn get_client(&self) -> &Client {
        &self.client_connection
    }

    fn new_connection_from(stream: TcpStream) -> Client {
        Client {
            nickname: None,
            hostname: None,
            username: None,
            server: None,
            password: None,
            socket: Some(stream),
            
        }
    }
}
