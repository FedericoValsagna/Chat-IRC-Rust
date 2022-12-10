use crate::threads::signals::Signal;
use crate::utils::constants::{CRLF, ROOT_PORT};
use std::io::Write;
use std::net::TcpStream;
use std::sync::{mpsc, MutexGuard};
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
    pub hopcount: i32,
    pub address: String,
    pub is_online: bool,
    pub is_root: bool,
    pub connected_servers: ServerConnections,
    pub sender: Arc<Mutex<mpsc::Sender<Signal>>>,
    pub receiver: Arc<Mutex<mpsc::Receiver<Signal>>>,
    pub root_address: String,
    pub receiver_thread: Option<JoinHandle<()>>,
}

pub type ServerConnections = Arc<Mutex<Option<HashMap<String, Server>>>>;

/// Implement Drop trait for server. This way, when the server
/// is dropped, the server thread will be closed
impl Drop for Server {
    fn drop(&mut self) {
        println!("Droping server {}...", self.port);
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
    pub fn new(port: &str) -> Server {
        let is_root = port == ROOT_PORT;
        let hopcount = if is_root { 0 } else { 1 };
        let (sender, receiver) = mpsc::channel();
        let address = format!("0.0.0.0:{}", port);
        let root_address = format!("0.0.0.0:{}", ROOT_PORT);
        let connected_servers = if is_root { Some(HashMap::new()) } else { None };
        let connected_servers = Arc::new(Mutex::new(connected_servers));
        let name = format!("server_{}", port);
        Server {
            name,
            port: port.to_owned(),
            hopcount,
            address,
            is_online: false,
            is_root,
            connected_servers,
            sender: Arc::new(Mutex::new(sender)),
            receiver: Arc::new(Mutex::new(receiver)),
            root_address,
            receiver_thread: None,
        }
    }

    pub fn read_from_recv(&mut self) {
        if self.is_online {
            return;
        }
        let receiver = Arc::clone(&self.receiver);
        let servers_connected = Arc::clone(&self.connected_servers);
        let root_address = Arc::new(Mutex::new(self.root_address.to_owned()));
        let root = Arc::new(Mutex::new(self.is_root));
        println!("INICIALIZO THREAD READ RCV");
        self.receiver_thread = Some(thread::spawn(move || loop {
            let receiver = receiver.lock().unwrap();
            let mut servers = servers_connected.lock().unwrap();
            let is_root = root.lock().unwrap();
            if let Ok(msg) = receiver.recv() {
                match msg {
                    Signal::Terminate => {
                        break;
                    }
                    Signal::ServerSignal(mut data) => {
                        println!("Recibi {}", data);
                        if *is_root {
                            println!("Registro nuevo server...");
                            Self::register_new_server(&mut servers, &data);
                        } else {
                            let root_address = root_address.lock().unwrap();
                            Self::write_to(&root_address, &mut data);
                        }
                    }
                    Signal::ServerQuitSignal(data) => {
                        Self::remove_server_from_net(&mut servers, &data, *is_root);
                    }
                    _ => println!("Only server signals are accepted!"),
                }
            }
        }));
        self.is_online = true;
    }

    fn remove_server_from_net(
        servers: &mut MutexGuard<Option<HashMap<String, Server>>>,
        data: &str,
        is_root: bool,
    ) {
        if !is_root {
            println!("Must be root server to execute quit server");
            return;
        }
        let data: Vec<&str> = data.split(' ').collect();
        if data.len() < 2 {
            return;
        }
        if let Some(mut servers) = servers.take() {
            servers.retain(|port, _| port != data[1]);
        }
    }

    fn register_new_server(servers: &mut MutexGuard<Option<HashMap<String, Server>>>, data: &str) {
        let params: Vec<&str> = data.split(' ').collect();
        if params.len() < 4 {
            return;
        }
        let port = params[3];
        if let Some(mut servers_map) = servers.take() {
            if servers_map.contains_key(port) {
                println!("Server already registered");
                return;
            }
            let server = Server::new(port);
            servers_map.insert(port.to_string(), server);
            println!("Registre nuevo server: {:?}", servers_map.keys());
        } else {
            println!("no servers map");
        }
    }

    fn write_to(address: &str, data: &mut String) {
        println!("entre al write to");
        let socket = TcpStream::connect(address);
        if let Ok(mut stream) = socket {
            data.push_str(CRLF);
            if let Err(error) = stream.write_all(data.as_bytes()) {
                eprintln!("Error sending message to root: {error:?}");
            }
        }
    }
}
