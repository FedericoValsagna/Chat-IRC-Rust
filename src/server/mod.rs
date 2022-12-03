use std::{thread::JoinHandle, collections::HashMap};

use crate::utils::constants::ROOT_PORT;
use std::sync::mpsc;

/// Struct used for modeling a server connection to our program
///
pub struct Server {
    pub name: String,
    pub port: String,
    pub hopcount: String,
    pub is_online: bool,
    pub client_handles: Vec<Option<JoinHandle<()>>>,
    pub sender: mpsc::Sender<String>,
    pub receiver: mpsc::Receiver<String>,
    pub root_sender: Option<mpsc::Sender<String>>,
    // pub message_listener: Option<JoinHandle<()>>,
    // pub message_sender: Option<JoinHandle<()>>,
}

pub struct RootServer {
    pub servers: HashMap<String, Server>,
    pub root: Server,
}

pub trait ServerConnection {}
impl ServerConnection for Server {}
impl ServerConnection for RootServer {}

/// Implement Drop trait for server. This way, when the server
/// is dropped, the server thread will be closed
impl Drop for Server {
    fn drop(&mut self) {
        for thread in self.client_handles.iter_mut() {
            if let Some(thread) = thread.take() {
                if thread.join().is_ok() {
                    println!("Server at port {} closed!", self.port);
                };
            }
        }
        self.is_online = false;
    } 
}

impl Server {
    /// Creates an instance of a new server. Spawns a channel to communicate
    /// between servers.
    pub fn new(name: &str, port: &str, hopcount: &str, root_sender: Option<mpsc::Sender<String>>) -> Server {
        let (sender, receiver) = mpsc::channel();
        Server {
            name: name.to_owned(),
            port: port.to_owned(),
            hopcount: hopcount.to_owned(),
            is_online: true,
            client_handles: vec![],
            sender,
            receiver,
            root_sender,
        }
    }
}

impl RootServer {
    /// If the port given is the root port, then a RootServer will be created.
    /// Otherwise, just a server.
    pub fn new(name: &str, port: &str) -> Option<RootServer> {
        if port != ROOT_PORT {
            return None;
        }
        let root = Server::new(name, ROOT_PORT, "0", None);
        Some(RootServer {
            servers: HashMap::new(),
            root,
        })
    } 

    pub fn add_server(&mut self, port: &str, server: Server) {
        self.servers.insert(port.to_string(), server);
    }
}
