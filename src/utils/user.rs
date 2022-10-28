use std::net::TcpStream;

#[derive(Debug)]
pub struct Client {
    pub nickname: String,
    pub hostname: String,
    pub username: String,
    pub server: String,
    pub socket: TcpStream,
}

#[derive(Debug)]
pub struct ClientPool {
    clients: Vec<Client>,
}

impl ClientPool {
    pub fn new() -> Self {
        let clients: Vec<Client> = vec![];
        Self { clients }
    }

    pub fn get_client_by_nick(&self, nickname: String) -> Option<&Client> {
        self.clients
            .iter()
            .find(|client| client.nickname() == nickname.to_string())
    }

    pub fn add_client(&mut self, client: Client) {
        self.clients.push(client)
    }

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
