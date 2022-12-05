use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

#[derive(Debug)]
pub struct Client {
    pub nickname: Option<String>,
    pub hostname: Option<String>,
    pub username: Option<String>,
    pub realname: Option<String>,
    pub server: Option<String>,
    pub password: Option<String>,
    pub socket: Option<TcpStream>,
    pub is_registered: Option<bool>,
    pub is_operator: Option<bool>,
    pub is_away: Option<bool>,
    pub is_invisible: Option<bool>,
    pub is_server_notice_receiver: Option<bool>,
}

pub type ClientMap = Arc<Mutex<HashMap<String, TcpStream>>>;

impl Client {
    pub fn client_data_as_str(client: &Client) -> String {
        // TODO: add more info to response (I don't think we should show a clients pass)
        let mut res = String::new();
        if let Some(nick) = &client.nickname {
            let nick = format!("NICK: {},", nick);
            res.push_str(&nick);
        }
        if let Some(name) = &client.realname {
            let name = format!("REALNAME: {},", name);
            res.push_str(&name);
        }
        res.pop(); // get rid of new line that breaks reading res
        res
    }
}
