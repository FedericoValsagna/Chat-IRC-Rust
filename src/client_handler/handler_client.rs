use std::{net::TcpStream, io::Write};

use crate::{db::dbmanager::DatabaseManager, errors::error::Error, utils::user::Client};

pub struct ClientHandler {
    // db: DatabaseManager,
    stream: TcpStream,
    client_connection: Client,
}

impl ClientHandler {
    pub fn new(stream: TcpStream) -> Result<Self, Error> {
        let client_connection = Self::new_connection_from(stream.try_clone().unwrap());

        Ok(Self {
            // db,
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

    pub fn get_password(&self) -> &Option<String> {
        &self.client_connection.password
    }

    pub fn get_nickname(&self) -> &Option<String> {
        &self.client_connection.nickname
    }

    pub fn set_new_pass(&mut self, new_pass: String) {
        self.client_connection.password = Some(new_pass);
    }

    pub fn set_new_nickname(&mut self, new_nick: String) {
        self.client_connection.nickname = Some(new_nick);
    }

    pub fn is_registered(&self) -> &Option<bool> {
        &self.client_connection.is_registered
    }

    pub fn send_response(&mut self, error: String) {
        self.stream.write_all(error.as_bytes()).unwrap()
    }

    fn new_connection_from(stream: TcpStream) -> Client {
        Client {
            nickname: None,
            hostname: None,
            username: None,
            server: None,
            password: None,
            socket: Some(stream),
            is_registered: Some(false)
            
        }
    }
}
