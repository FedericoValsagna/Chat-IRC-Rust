use std::{
    collections::HashMap,
    io::{self, Write},
    sync::{Arc, Mutex},
};

use crate::client::Client;

pub mod registered_clients_mock;

pub struct MockTcpStream {
    pub write_data: Vec<u8>,
    pub read_data: Vec<u8>,
}

pub struct ClientMapMock {
    pub clients: Arc<Mutex<HashMap<String, Client>>>,
}

impl Write for MockTcpStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_data.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.write_data.flush()
    }
}

impl Default for MockTcpStream {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for ClientMapMock {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientMapMock {
    pub fn new() -> ClientMapMock {
        ClientMapMock {
            clients: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn insert(&mut self, k: String, v: Client) {
        self.clients.lock().unwrap().insert(k, v);
    }
}

impl MockTcpStream {
    pub fn new() -> MockTcpStream {
        MockTcpStream {
            write_data: Vec::new(),
            read_data: Vec::new(),
        }
    }
}
