use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use crate::client_handler::registered_client::RegisteredClient;

pub struct RegisteredClientsMock {
    pub clients: Arc<Mutex<HashMap<String, RegisteredClient>>>,
}

impl RegisteredClientsMock {
    pub fn new() -> RegisteredClientsMock {
        RegisteredClientsMock {
            clients: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn insert(&mut self, k: String, v: RegisteredClient) {
        self.clients.lock().unwrap().insert(k, v);
    }

    pub fn mock_client() -> RegisteredClient {
        RegisteredClient {
            nickname: "mickey_mouse".to_string(),
            hostname: "8081".to_string(),
            username: "mickey_mouse".to_string(),
            realname: "Micheal Mouse".to_string(),
            password: "Goofy123".to_string(),
            server: "8081".to_string(),
            is_registered: true,
            is_operator: false,
        }
    }
}

impl Default for RegisteredClientsMock {
    fn default() -> RegisteredClientsMock {
        Self::new()
    }
}
