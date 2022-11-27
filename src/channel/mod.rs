use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

/// This sturct models a channel in our server.  
/// `members`: a list of nicknames of clients who ar part of the channel  
/// `key`: a password used to join a channel. It is option for channels to have keys.  
/// `topic`: the subject of the channel.  
/// `is_invite_only`: flag to set that the only way to join the channel is through and invitation.  
/// `banned_clients`: list of clients who where banned from the channel.  
#[derive(Debug)]
pub struct Channel {
    pub members: Vec<String>,
    pub key: Option<String>,
    pub topic: String,
    pub is_invite_only: bool,
    pub is_private: bool,
    pub is_secret: bool,
    pub is_topic_settable_only_for_opers: bool,
    pub is_moderated: bool,
    pub user_limit: i32,
    pub banned_clients: Vec<String>,
    pub operators: HashSet<String>,
    pub moderated_speak_permission_clients: HashSet<String>,
    pub pending_invited_members: HashSet<String>,
}

/// Type used to pass a channel map to the Client Handler
pub type ChannelMap = Arc<Mutex<HashMap<String, Option<Channel>>>>;

impl Channel {
    /// Creates an instance of a channel
    pub fn new(key: Option<String>, initial_member: &String) -> Channel {
        let mut members = Vec::new();
        let mut operators = HashSet::<String>::new();
        let topic = "".to_string();
        let banned_clients = Vec::new();
        let moderated_speak_permission_clients = HashSet::<String>::new();
        let pending_invited_members = HashSet::<String>::new();

        members.push(initial_member.to_string());
        operators.insert(initial_member.to_string());

        Self {
            members,
            key,
            topic,
            is_invite_only: false,
            is_private: false,
            is_secret: false,
            is_topic_settable_only_for_opers: false,
            is_moderated: false,
            user_limit: 10,
            banned_clients,
            operators,
            moderated_speak_permission_clients,
            pending_invited_members,
        }
    }

    /// Removes a member from a channel
    pub fn remove(&mut self, nick: &str) {
        self.members.retain(|member| member != nick);
    }

    /// Adds a new member to the channel
    pub fn add(&mut self, nick: &str) {
        self.members.push(nick.to_string());
    }

    /// Removes member from channel and adds it to the banned list
    pub fn ban(&mut self, nick: &str) {
        self.remove(nick);
        self.banned_clients.push(nick.to_string());
    }
}

#[cfg(test)]
mod channel_tests {
    use super::*;

    // There can't be an empty channel because a channel is creates when the first member joins

    // #[test]
    // fn create_empty_channel() {
    //     let new_channel = Channel::new(None, "#test_channel".to_string(), false);
    //     assert!(new_channel.members.is_empty());
    //     assert_eq!("#test_channel".to_string(), new_channel.topic);
    //     assert_eq!(None, new_channel.key);
    //     assert!(!new_channel.is_invite_only);
    // }

    #[test]
    fn add_member_to_channel() {
        let member1 = "test_member".to_string();
        let mut new_channel = Channel::new(None, &member1);
        let member2 = "test_member_2";
        new_channel.add(member2);
        assert!(new_channel.members.len() == 2);
        assert_eq!(member1, new_channel.members[0]);
        assert_eq!(member2, new_channel.members[1]);
    }

    #[test]
    fn remove_member_from_channel() {
        let member1 = "test_member".to_string();
        let mut new_channel = Channel::new(None, &member1);
        let member2 = "test_member_2";
        new_channel.add(member2);
        assert!(new_channel.members.len() == 2);
        assert_eq!(member1, new_channel.members[0]);
        assert_eq!(member2, new_channel.members[1]);
        new_channel.remove(member2);
        assert!(new_channel.members.len() == 1);
    }

    #[test]
    fn ban_member_from_channel() {
        let member1 = "test_member".to_string();
        let mut new_channel = Channel::new(None, &member1);
        let member2 = "test_member_2";
        new_channel.add(member2);
        assert!(new_channel.members.len() == 2);
        assert_eq!(member1, new_channel.members[0]);
        assert_eq!(member2, new_channel.members[1]);
        new_channel.ban(member2);
        assert!(new_channel.members.len() == 1);
        assert!(new_channel.banned_clients.len() == 1);
        assert_eq!(member2, new_channel.banned_clients[0]);
    }
}
