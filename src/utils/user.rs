use std::net::TcpStream;

/// Entity that holds everything we need from a client
/// the socket is used to send messages from the server 
/// to the client
#[derive(Debug)]
pub struct Client {
    pub nickname: String,
    pub hostname: String,
    pub username: String,
    pub server: String,
    pub socket: TcpStream,
}

/// The ClientPool serves as a way to save all of the connections 
/// to ower server. This way, if we want to send a message to a 
/// certain client, we can look for that client in the pool.
#[derive(Debug)]
pub struct ClientPool {
    clients: Vec<Client>,
}


impl ClientPool {
    pub fn new() -> Self {
        let clients: Vec<Client> = vec![];
        Self { clients }
    }

    /// Get a client from the pool using its nickame. Returns an Option<&Client>
    pub fn get_client_by_nick(&self, nickname: String) -> Option<&Client> {
        self.clients
            .iter()
            .find(|client| client.nickname() == nickname.to_string())
    }

    /// Adds a client to the pool
    pub fn add_client(&mut self, client: Client) {
        self.clients.push(client)
    }

    /// Returns the client pool
    pub fn get_clients(&self) -> &Vec<Client> {
        &self.clients
    }
}

impl Client {
    pub fn new(socket: TcpStream) -> Self {
        Self {
            nickname: "erne".to_string(),
            hostname: "".to_string(),
            username: "".to_string(),
            server: "".to_string(),
            socket,
        }
    }

    pub fn nickname(&self) -> &str {
        &self.nickname
    }

    pub fn socket(&self) -> &TcpStream {
        &self.socket
    }
}
