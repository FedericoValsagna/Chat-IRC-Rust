use crate::threads::signals::Signal;
use crate::utils::constants::{ROOT_PORT, CRLF};
use std::net::TcpStream;
use std::sync::mpsc;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    thread,
    thread::JoinHandle,
};
use std::io::Write;

/// Struct used for modeling a server connection to our program
///
pub struct Server {
    pub name: String,
    pub port: String,
    pub hopcount: String,
    pub address: String,
    pub is_online: bool,
    pub client_handles: Vec<Option<JoinHandle<()>>>,
    pub sender: Arc<Mutex<mpsc::Sender<Signal>>>,
    pub receiver: Arc<Mutex<mpsc::Receiver<Signal>>>,
    pub root_address: String,
    pub receiver_thread: Option<JoinHandle<()>>,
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
                if thread.join().is_err() {
                    println!("Error closing client thread at server {}", self.name);
                };
            }
        }
        if let Some(thread) = self.receiver_thread.take() {
            if thread.join().is_err() {
                println!("Error while closing receiver thread from {}", self.name);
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
            receiver_thread: None,
        }
    }

    pub fn read_from_recv(&mut self) {
        let receiver = Arc::clone(&self.receiver);
        let root_address = Arc::new(Mutex::new(self.root_address.to_owned()));
        self.receiver_thread = Some(thread::spawn(move || loop {
            let receiver = receiver.lock().unwrap();
            if let Ok(msg) = receiver.recv() {
                match msg {
                    Signal::Terminate => {
                        break;
                    }
                    Signal::DataToWrite(mut data) => {
                        println!("Recibi {}", data);
                        Self::write_to(&root_address, &mut data)
                    }
                    _ => continue
                }
            }
        }));
        self.is_online = true;
    }

    fn write_to(address: &Arc<Mutex<String>>, data: &mut String) {
        let address = address.lock().unwrap();
        let socket = TcpStream::connect(&*address);
        if let Ok(mut stream) = socket {
            data.push_str(CRLF);
            if let Err(error) = stream.write_all(data.as_bytes()) {
                eprintln!("Error sending message to root: {error:?}");
            }
        }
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
