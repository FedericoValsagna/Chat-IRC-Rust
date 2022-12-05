use crate::utils::constants::ROOT_PORT;
use std::sync::mpsc;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    thread,
    thread::JoinHandle,
};

/// Struct used for modeling a server connection to our program
///
pub struct Server {
    pub name: String,
    pub port: String,
    pub hopcount: String,
    pub address: String,
    pub is_online: bool,
    pub client_handles: Vec<Option<JoinHandle<()>>>,
    pub sender: Arc<Mutex<mpsc::Sender<String>>>,
    pub receiver: Arc<Mutex<mpsc::Receiver<String>>>,
    pub root_address: String,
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
    pub fn new(name: &str, port: &str, hopcount: &str) -> Server {
        let (sender, receiver) = mpsc::channel();
        let address = format!("0.0.0.0:{}", port);
        let root_address = format!("0.0.0.0:{}", ROOT_PORT);
        Server {
            name: name.to_owned(),
            port: port.to_owned(),
            hopcount: hopcount.to_owned(),
            address,
            is_online: false,
            client_handles: vec![],
            sender: Arc::new(Mutex::new(sender)),
            receiver: Arc::new(Mutex::new(receiver)),
            root_address,
        }
    }

    pub fn read_from_recv(&mut self) {
        let receiver = Arc::clone(&self.receiver);
        let _handle = thread::spawn(move || loop {
            let receiver = receiver.lock().unwrap();
            if let Ok(msg) = receiver.recv() {
                println!("recibi {}", msg);
            }
            // Use self.root_address to send message to root
        });
        self.is_online = true;
    }
}

impl RootServer {
    pub fn new(name: &str, port: &str) -> Option<RootServer> {
        if port != ROOT_PORT {
            return None;
        }
        let root = Server::new(name, ROOT_PORT, "0");
        Some(RootServer {
            servers: HashMap::new(),
            root,
        })
    }

    pub fn add_server(&mut self, port: &str, server: Server) {
        self.servers.insert(port.to_string(), server);
    }
}
