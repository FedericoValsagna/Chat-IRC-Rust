use crate::client_handler::registered_client::RegisteredClient;
use crate::db::dbmanager::DatabaseManager;
use crate::errors::error::Error;
use crate::threads::signals::Signal;
use crate::utils::constants::CRLF;
use std::collections::hash_map::RandomState;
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
    pub receiver_thread: Option<JoinHandle<()>>,
    pub database: Option<DatabaseManager>,
    pub registered_clients: Arc<Mutex<HashMap<String, RegisteredClient>>>,
    pub socket: Option<TcpStream>,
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
    pub fn new(port: &str, is_root: bool, root_address: Option<String>) -> Result<Server, Error> {
        let hopcount = if is_root { 0 } else { 1 };
        let (sender, receiver) = mpsc::channel();
        let address = format!("0.0.0.0:{}", port);
        let root_address = match root_address {
            Some(root_address) => root_address,
            None => address.to_owned(),
        };
        let connected_servers = if is_root { Some(HashMap::new()) } else { None };
        let connected_servers = Arc::new(Mutex::new(connected_servers));
        let name = format!("server_{}", port);
        let database: Option<DatabaseManager>;
        let mut registered_clients: HashMap<String, RegisteredClient> =
            HashMap::<String, RegisteredClient>::new();
        if is_root {
            let mut db = DatabaseManager::new();
            db.start_write();
            match db.sender.lock() {
                Ok(db_sender) => {
                    let (sender, receiver) = mpsc::channel();
                    if db_sender.send(Signal::GetAllClients(sender)).is_err() {
                        return Err(Error {
                            name: "Error while sending signal to the db".to_string(),
                            message: "Error while sending signal to the db".to_string(),
                        });
                    }
                    if let Ok(result) = receiver.recv() {
                        registered_clients = result;
                    }
                }
                Err(_) => {
                    return Err(Error {
                        name: "Error while matching db sender".to_string(),
                        message: "Error while matching db sender".to_string(),
                    })
                }
            }

            database = Some(db);
        } else {
            database = None;
        }
        Ok(Server {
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
            database,
            registered_clients: Arc::new(Mutex::new(registered_clients)),
            socket: None,
        })
    }

    /// This function will execute the reading thread of the receiver end point
    /// of the server channel. It will handle each server signal.
    pub fn read_from_recv(&mut self) {
        if self.is_online {
            return;
        }
        let receiver = Arc::clone(&self.receiver);
        let servers_connected = Arc::clone(&self.connected_servers);
        let root_address = self.root_address.clone();
        let root_address = Arc::new(Mutex::new(root_address));
        let root = Arc::new(Mutex::new(self.is_root));
        let registered_clients = Arc::clone(&self.registered_clients);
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
                        let registered_clients = registered_clients.lock().unwrap();
                        let root_address = root_address.lock().unwrap();
                        if *is_root {
                            Self::register_new_server(&mut servers, &data);
                            Self::send_database_info(servers, registered_clients, &data);
                            continue;
                        }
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
                        println!("LLEGO AL SERVER ESTA DATA: {:?}", data);
                        if *is_root {
                            let clients = registered_clients.lock().unwrap();
                            Self::broadcast_message(&mut servers, data, clients);
                            continue;
                        }
                        let root_address = root_address.lock().unwrap();
                        Self::write_to(&root_address, &mut data.1);
                    }
                    Signal::ClientInfo(client) => {
                        let mut registered_clients = registered_clients.lock().unwrap();
                        registered_clients.insert(client.nickname.clone(), client);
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
    fn register_new_server(servers: &mut MutexGuard<Option<HashMap<String, Server>>>, data: &str) {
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
            let server = Server::new(port, false, None);
            if let Ok(server) = server {
                servers_map.insert(port.to_string(), server);
                println!("registered new server: {:?}", servers_map.keys());
            }
        }
    }

    fn send_database_info(
        servers: MutexGuard<Option<HashMap<String, Server, RandomState>>>,
        registered_clients: MutexGuard<HashMap<String, RegisteredClient>>,
        data: &str,
    ) {
        let params: Vec<&str> = data.split(' ').collect();
        if params.len() < 4 {
            return;
        }
        let server_name = params[3];
        if let Some(servers_map) = servers.as_ref() {
            let server = servers_map.get(server_name).unwrap();
            for client in registered_clients.values() {
                let mut client_db_info_msg = format!(
                    "CLIINFODB {} {} {} {} {} {} {} {}",
                    client.nickname,
                    client.hostname,
                    client.username,
                    client.realname,
                    client.password,
                    client.server,
                    client.is_registered,
                    client.is_operator
                );
                Self::write_to(&server.address, &mut client_db_info_msg);
            }
        }
    }

    fn broadcast_message(
        servers: &mut MutexGuard<Option<HashMap<String, Server>>>,
        data: (String, String),
        clients: MutexGuard<HashMap<String, RegisteredClient>>,
    ) {
        let (sender, mut msg) = data;
        let sender_port = Self::get_sender_port(sender, &msg, clients);
        if let Some(servers_map) = servers.as_mut() {
            servers_map.iter_mut().for_each(|(_, server)| {
                if let Some(sender_port) = &sender_port {
                    if server.socket.is_none() && sender_port != &server.port {
                        server.socket = Self::write_to(&server.address, &mut msg);
                    } else if let Some(mut socket) = server.socket.take() {
                        if sender_port != &server.port {
                            msg.push_str(CRLF);
                            socket.write_all(msg.as_bytes()).unwrap();
                        }
                    }

                } else if let Some(mut socket) = server.socket.take() {
                    msg.push_str(CRLF);
                    socket.write_all(msg.as_bytes()).unwrap();
                }
            });
        }
    }

    fn get_sender_port(
        sender: String,
        msg: &String,
        clients: MutexGuard<HashMap<String, RegisteredClient>>,
    ) -> Option<String> {
        let client_sender = clients.get(&sender);
        if Self::is_password_msg(msg) {
            // Port will be sent if password
            return Some(sender);
        }
        if let Some(sender) = client_sender {
            return Some(sender.server.to_owned());
        }
        None
    }

    fn is_password_msg(msg: &String) -> bool {
        let params: Vec<&str> = msg.split(" ").collect();
        let command = params[1];
        command == "PASS"
    }

    /// Writes a message to a given address. Used for broadcasting messages and
    /// a way for child servers to comunicate to root server.
    pub fn write_to(address: &str, data: &mut String) -> Option<TcpStream> {
        let socket = TcpStream::connect(address);
        if let Ok(mut stream) = socket {
            data.push_str(CRLF);
            if let Err(error) = stream.write_all(data.as_bytes()) {
                eprintln!("Error sending message to root: {error:?}");
                return None;
            }
            return Some(stream);
        }
        None
    }
}
