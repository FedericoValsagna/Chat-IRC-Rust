use std::{sync::{Arc, Mutex}, collections::HashMap};

pub struct Channel {
    pub members: Vec<String>,
    pub key: Option<String>,
    pub topic: String,
    pub is_invite_only: bool,
    pub banned_clients: Vec<String>,
}

pub type ChannelMap = Arc<Mutex<HashMap<String, Option<Channel>>>>;

impl Channel {
    pub fn new(key: Option<String>, topic: String, is_invite_only: bool) -> Channel {
        let members = Vec::new();
        let banned_clients = Vec::new();
        Self {
            members,
            key,
            topic,
            is_invite_only,
            banned_clients,
        }
    }

    pub fn remove(&mut self, nick: &str) {
        self.members.retain(|member| member != nick);
    }

    pub fn add(&mut self, nick: &str) {
        self.members.push(nick.to_string());
    }

    pub fn ban(&mut self, nick: &str) {
        self.remove(nick);
        self.banned_clients.push(nick.to_string());
    }

    pub fn contains_member(&self, nick: &str) -> bool {
        for member in &self.members {
            if member == nick {
                return true;
            }
        }
        return false;
    }
}
