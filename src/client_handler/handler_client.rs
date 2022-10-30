use std::{net::TcpStream, io::Write, collections::HashMap};

use crate::{db::dbmanager::DatabaseManager, errors::error::Error};

pub struct Client {
    pub nickname: Option<String>,
    pub hostname: Option<String>,
    pub username: Option<String>,
    pub server: Option<String>,
    pub password: Option<String>,
    pub socket: Option<TcpStream>,
    pub is_registered: Option<bool>
}

pub struct ClientHandler {
    // db: DatabaseManager,
    clients: HashMap<String, TcpStream>,
    stream: TcpStream,
    client_connection: Client,
}

impl ClientHandler {
    pub fn new(stream: TcpStream) -> Result<Self, Error> {
        let client_connection = Self::new_connection_from(stream.try_clone().unwrap());
        let clients = HashMap::new();

        Ok(Self {
            // db,
            clients,
            stream,
            client_connection,
        })
    }

    pub fn get_stream(&self) -> TcpStream {
        self.stream.try_clone().unwrap()
    }

    pub fn get_clients(&mut self) -> &mut HashMap<String, TcpStream> {
        &mut self.clients
    }

    pub fn get_client_socket_by_nick(&self, nick: &str) -> Option<&TcpStream> {
        self.clients.get(nick)
    }

    pub fn get_client(&self) -> &Client {
        &self.client_connection
    }

    pub fn get_password(&self) -> &Option<String> {
        &self.client_connection.password
    }

    pub fn get_nickname(&mut self) -> &Option<String> {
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

    pub fn register_client(&mut self) {
        self.client_connection.is_registered = Some(true);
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
