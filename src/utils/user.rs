use std::net::TcpStream;

/// Entity that holds everything we need from a client
/// the socket is used to send messages from the server
/// to the client
#[derive(Debug)]
pub struct Client {
    pub nickname: Option<String>,
    pub hostname: Option<String>,
    pub username: Option<String>,
    pub server: Option<String>,
    pub password: Option<String>,
    pub socket: Option<TcpStream>,
    pub is_registered: Option<bool>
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
            .find(|client| *client.nickname() == Some(nickname.to_string()))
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
            nickname: None,
            hostname: None,
            username: None,
            server: None,
            password: None,
            socket: Some(socket),
            is_registered: Some(false)
        }
    }

    pub fn nickname(&self) -> &Option<String> {
        &self.nickname
    }

    pub fn socket(&self) -> &Option<TcpStream> {
        &self.socket
    }
}
