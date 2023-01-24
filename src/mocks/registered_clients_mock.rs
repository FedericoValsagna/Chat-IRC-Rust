use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use crate::client::Client;


pub struct RegisteredClientsMock {
    pub clients: Arc<Mutex<HashMap<String, Client>>>,
}

impl RegisteredClientsMock {
    pub fn new() -> RegisteredClientsMock {
        RegisteredClientsMock {
            clients: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn insert(&mut self, k: String, v: Client) {
        self.clients.lock().unwrap().insert(k, v);
    }

    pub fn mock_client() -> Client {
        Client {
            nickname: Some("mickey_mouse".to_string()),
            hostname: Some("8081".to_string()),
            username: Some("mickey_mouse".to_string()),
            realname: Some("Micheal Mouse".to_string()),
            password: Some("Goofy123".to_string()),
            server: Some("8081".to_string()),
            is_registered: Some(true),
            is_operator: Some(false),
            is_away: Some(false),
            is_invisible: Some(false),
            is_server_notice_receiver: Some(false),
        }
    }
}

impl Default for RegisteredClientsMock {
    fn default() -> RegisteredClientsMock {
        Self::new()
    }
}
