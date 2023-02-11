pub mod handler;
pub mod handles;
use crate::message::connection::user::UserMessage;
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
    pub is_registered: Option<bool>,
    pub is_operator: Option<bool>,
    pub is_away: bool,
    pub away_msg: Option<String>,
    pub is_invisible: Option<bool>,
    pub is_server_notice_receiver: Option<bool>,
    pub socket: Option<TcpStream>,
}

pub type ClientMap = Arc<Mutex<HashMap<String, Client>>>;

impl Clone for Client {
    fn clone(&self) -> Self {
        let mut socket = None;
        if let Some(stream) = &self.socket {
            if let Ok(s) = stream.try_clone() {
                socket = Some(s);
            }
        }
        Self {
            nickname: self.nickname.clone(),
            hostname: self.hostname.clone(),
            username: self.username.clone(),
            realname: self.realname.clone(),
            server: self.server.clone(),
            password: self.password.clone(),
            is_registered: self.is_registered,
            is_operator: self.is_operator,
            is_away: self.is_away,
            away_msg: self.away_msg.clone(),
            is_invisible: self.is_invisible,
            is_server_notice_receiver: self.is_server_notice_receiver,
            socket,
        }
    }
}

impl Client {
    pub fn new(socket: TcpStream) -> Self {
        Self {
            nickname: None,
            hostname: None,
            username: None,
            realname: None,
            server: None,
            password: None,
            is_registered: Some(false),
            is_operator: Some(false),
            is_away: false,
            away_msg: None,
            is_invisible: Some(false),
            is_server_notice_receiver: Some(false),
            socket: Some(socket),
        }
    }
}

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

pub fn build_client(client: &mut Client, data: &UserMessage, password: Option<String>) {
    // Aca falta la pass (ver si esto es necesario despues de hacer la signal)
    client.username = Some(data.username.to_owned());
    client.hostname = Some(data.hostname.to_owned());
    client.realname = Some(data.realname.to_owned());
    client.server = Some(data.servername.to_owned());
    client.password = password;
    client.is_registered = Some(true);
}
