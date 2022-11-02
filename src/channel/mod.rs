pub struct Channel {
    pub members: Vec<String>,
    pub key: Option<String>,
    pub topic: String,
    pub is_invite_only: bool,
}

impl Channel {
    pub fn new(key: Option<String>, topic: String, is_invite_only: bool) -> Channel {
        let members = Vec::new();
        Self {
            members,
            key,
            topic,
            is_invite_only,
        }
    }

    pub fn remove(&mut self, nick: &str) {
        self.members.retain(|member| member != nick);
    }

    pub fn add(&mut self, nick: &str) {
        self.members.push(nick.to_string());
    }
}
