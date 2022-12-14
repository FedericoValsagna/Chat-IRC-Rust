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
/// `name`: name of server   
/// `port`: port used to connecting to server  
/// `hopcount`: used to give all servers some internal information on how far away all servers are.  
/// `address`: address of server  
/// `is_online`: flag used to check if a server is online or not  
/// `is_root`: flag used to check whether a server is root or not  
/// `connected_servers`: if server is root, it will contian as HashMap of servers connected to root  
/// `sender`: sending end point for server channel  
/// `receiver`: receiving end poit for server channel  
/// `root_address`: addres of root server  
/// `receiver_thread`: thread that will constantly read from `receiver` and broadcast messages to other servers if its root  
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
    pub root_port: String,
    pub receiver_thread: Option<JoinHandle<()>>,
}

/// Type used for hash map of servers connected to root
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
    /// Creates a new instance of a server. Depending on whether the server si root or not,
    /// it will create the hashmap of servers and set hopcount to zero.
    pub fn new(port: &str, is_root: bool, root_port_option: Option<&String>) -> Server {
        let hopcount = if is_root { 0 } else { 1 };
        let (sender, receiver) = mpsc::channel();
        let address = format!("0.0.0.0:{}", port);
        let root_port: String;
        match root_port_option {
            Some(rp) => {
                root_port = rp.to_string();
            }
            None => {
                root_port = port.to_string();
            }
        }
        let root_address= format!("0.0.0.0:{}", root_port);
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
            root_port,
            receiver_thread: None,
        }
    }

    /// This function will execute the reading thread of the receiver end point
    /// of the server channel. It will handle each server signal.
    pub fn read_from_recv(&mut self) {
        if self.is_online {
            return;
        }
        let receiver = Arc::clone(&self.receiver);
        let servers_connected = Arc::clone(&self.connected_servers);
        let root_address = Arc::new(Mutex::new(self.root_address.to_owned()));
        let root = Arc::new(Mutex::new(self.is_root));
        let root_port = Arc::new(Mutex::new(self.root_port.clone()));
        self.receiver_thread = Some(thread::spawn(move || loop {
            let receiver = receiver.lock().unwrap();
            let mut servers = servers_connected.lock().unwrap();
            let is_root = root.lock().unwrap();
            let root_port = root_port.lock().unwrap();
            if let Ok(msg) = receiver.recv() {
                match msg {
                    Signal::Terminate => {
                        break;
                    }
                    Signal::ServerSignal(mut data) => {
                        if *is_root {
                            Self::register_new_server(&mut servers, &data, &*root_port.as_str());
                            continue;
                        }
                        let root_address = root_address.lock().unwrap();
                        Self::write_to(&root_address, &mut data);
                    }
                    Signal::ServerQuitSignal(mut data) => {
                        if *is_root {
                            Self::remove_server_from_net(&mut servers, &data);
                            continue;
                        }
                        let root_address = root_address.lock().unwrap();
                        Self::write_to(&root_address, &mut data);
                    }
                    Signal::ServerBroadcast(mut data) => {
                        println!("LLEGO AL SERVER ESTA DATA: {}", data);
                        if *is_root {
                            Self::broadcast_message(&mut servers, &mut data);
                            continue;
                        }
                        let root_address = root_address.lock().unwrap();
                        Self::send_broadcast_message_to_root(&mut data, &root_address);
                    }
                    _ => println!("Only server signals are accepted!"),
                }
            }
        }));
        self.is_online = true;
    }

    /// Removes server from the server connection HashMap. Must be root to execute
    fn remove_server_from_net(
        servers: &mut MutexGuard<Option<HashMap<String, Server>>>,
        data: &str,
    ) {
        let data: Vec<&str> = data.split(' ').collect();
        if data.len() < 3 {
            return;
        }
        if let Some(mut servers) = servers.take() {
            servers.retain(|port, _| port != data[1]);
            println!("Removed {} from server: {:?}", data[1], servers.keys());
        }
    }

    /// Registers an incoming server connection to root. Must be root to execute.
    fn register_new_server(servers: &mut MutexGuard<Option<HashMap<String, Server>>>, data: &str, root_port: &str) {
        let params: Vec<&str> = data.split(' ').collect();
        if params.len() < 4 {
            return;
        }
        let port = params[3];
        if let Some(servers_map) = servers.as_mut() {
            if servers_map.contains_key(port) {
                println!("Server already registered");
                return;
            }
            let server = Server::new(port, false, Some(&root_port.to_string()));
            servers_map.insert(port.to_string(), server);
            println!("registered new server: {:?}", servers_map.keys());
        }
    }

    fn send_broadcast_message_to_root(data: &mut String, root_address: &str) {
        let mut broadcast_message = format!("BROADCAST {}", data);
        println!("ENVIO A ROOT: {}", broadcast_message);
        Self::write_to(root_address, &mut broadcast_message);
    }

    fn broadcast_message(
        servers: &mut MutexGuard<Option<HashMap<String, Server>>>,
        data: &mut String,
    ) {
        println!("PRE BROADCAST ROOT: {}", data);
        let data_vec: Vec<&str> = data.split(' ').collect();
        let sender_port = data_vec[3];
        let data = data_vec.join(" ");
        println!("POST BROADCAST ROOT: {}", data);
        if let Some(servers_map) = servers.as_mut() {
            servers_map.iter().for_each(|(_, server)| {
                if sender_port != server.port {
                    let mut data = data.to_owned();
                    Self::write_to(&server.address, &mut data);
                }
            });
        }
    }

    /// Writes a message to a given address. Used for broadcasting messages and
    /// a way for child servers to comunicate to root server.
    fn write_to(address: &str, data: &mut String) {
        let socket = TcpStream::connect(address);
        if let Ok(mut stream) = socket {
            data.push_str(CRLF);
            if let Err(error) = stream.write_all(data.as_bytes()) {
                eprintln!("Error sending message to root: {error:?}");
            }
        }
    }
}
