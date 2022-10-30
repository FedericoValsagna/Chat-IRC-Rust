use gtk::glib::{self, Receiver};

use crate::parser::parser;
use crate::utils::ServerMessage;
use crate::utils::{message::Message};
use std::str;
use std::io::{BufRead, BufReader};
use std::net::TcpStream;
/// Entity that holds everything we need from a client
/// the socket is used to send messages from the server
/// to the client
#[derive(Debug)]
pub struct Client {
    pub nickname: Option<String>,
    pub hostname: Option<String>,
    pub username: Option<String>,
    pub server: Option<String>,
    pub socket: Option<TcpStream>,
    pub address: Option<String>,
    receiver: Option<Receiver<String>>,
}

/// The ClientPool serves as a way to save all of the connections
/// to ower server. This way, if we want to send a message to a
/// certain client, we can look for that client in the pool.
#[derive(Debug)]
pub struct ClientPool {
    clients: Vec<Client>,
}

impl ClientPool {
    pub fn new() -> Self {
        let clients: Vec<Client> = vec![];
        Self { clients }
    }

    /// Get a client from the pool using its nickame. Returns an Option<&Client>
    pub fn get_client_by_nick(&self, nickname: String) -> Option<&Client> {
        self.clients
            .iter()
            .find(|client| client.nickname().unwrap() == nickname.to_string())
    }

    /// Adds a client to the pool
    pub fn add_client(&mut self, client: Client) {
        println!("Se está agregando un cliente");
        self.clients.push(client)
    }

    /// Returns the client pool
    pub fn get_clients(&self) -> &Vec<Client> {
        &self.clients
    }
    pub fn get_amount_of_clients(&self) -> usize{
        self.clients.len()
    }
}

impl Client {
    pub fn new(socket: TcpStream) -> Self {
        Self {
            nickname: Some("Erne".to_string()),
            hostname: None,
            username: None,
            server: None,
            socket: Some(socket),
            receiver: None,
            address: None,
        }
    }

    pub fn set_nickname(&mut self, nickname:String){
        self.nickname = Some(nickname);
    }

    pub fn nickname(&self) -> Option<&str> {
        match &self.nickname{
            Some(nick) => {
                Some(nick)
            }

            None => {
                None
            }
        }
    }

    pub fn socket(&self) -> Option<&TcpStream> {
        match &self.socket{
            Some(socket) => {
                Some(socket)
            }
            None => {
                None
            }
        }
    }
    pub fn new_socketless() -> Result<Self, ()> {
        Ok(Self {
            nickname: None,
            hostname: None,
            username: None,
            server: None,
            address: None,
            receiver: None,
            socket: None,
        })
    }

    pub fn client_run(&mut self) -> Result<Option<Receiver<String>>, std::io::Error>{
        
        match &self.address {
            Some(add) =>{
                let mut socket = TcpStream::connect(add)?;

                // Reads constantly from buffer until connection to server is lost
                // TODO: move this to its own function
                let mut reader = BufReader::new(socket.try_clone().unwrap());

                let (sender, receiver) = glib::MainContext::channel(glib::PRIORITY_DEFAULT);
                std::thread::spawn(move || loop {
                    let mut buf = Vec::new();
                    match reader.read_until(b'\0', &mut buf) {
                        Err(e) => {
                            println!("Error while reading from socket!: {}", e);
                            break;
                        }
                        Ok(m) => {
                            // if m > 0 i have something to read from the socket
                            if m > 0 {
                                let mut msg = str::from_utf8(&buf).unwrap().to_owned();
                                msg.pop();

                                println!("recibi {:?}", msg);
                                sender.send(msg).unwrap();
                            } else {
                                // the server was closed, therefor to socket is broken
                                println!("Connection to the server lost");
                                break;
                            }
                        }
                    };
                });
                return Ok(Some(receiver));
            }
            None => {
                return Ok(None);
            }
        }
    }
    pub fn send_message(&self, command: &str, value: &str) -> Result<(), std::io::Error> {
        match &self.address {
            Some(addr) =>{
                let mut socket = TcpStream::connect(addr)?;
                println!(
                    "The command is: {:?} and the value is: {:?}",
                    command, value
                );
                let message = parser::new_message(command, value);
                match message {
                    Ok(msg) => match msg {
                        ServerMessage::Operator(msg) => {
                            msg.write_to(&mut socket).unwrap();
                        }
                        ServerMessage::Nick(msg) => {
                            msg.write_to(&mut socket).unwrap();
                        }
                        ServerMessage::Pass(msg) => {
                            msg.write_to(&mut socket).unwrap();
                        }
                        ServerMessage::User(msg) => {
                            msg.write_to(&mut socket).unwrap();
                        }
                        ServerMessage::Quit(msg) => {
                            msg.write_to(&mut socket).unwrap();
                        }
                        ServerMessage::PrivMsg(msg) => {
                            msg.write_to(&mut socket).unwrap();
                        }
                        _ => {
                            println!("error")
                        }
                    },
                    _ => {
                        println!("error");
                    }
                }
                return Ok(());
            }
            None => {
                return Ok(());
            }
        }
    }
    pub fn set_parameters(&mut self,nickname:&String, hostname:&String, username:&String, server:&String, address:&String){  
        self.nickname = Some(nickname.to_string());
        self.hostname = Some(hostname.to_string());
        self.username = Some(username.to_string());
        self.server = Some(server.to_string());
        self.address = Some(address.to_string());
    }

    pub fn login(&self, username:String, nickname:String, password:String, hostname:String, server:String) -> std::io::Result<()>{
        
        //
        // Send Pass message
        //
        let message_parameters = format!("{}", password);
        match self.send_message("PASS", &message_parameters){
            Ok(_) => {
    
            }
            Err(error) => {
                return Err(error);
            }
        }
    
        //
        // Send Nick message
        //
        let message_parameters = format!("{} {}", nickname, 0);     //Verificar que esté correcto que hardcodee un 0 en el hopcount
        match self.send_message("NICK", &message_parameters){
            Ok(_) => {
    
            }
            Err(error) => {
                return Err(error);
            }
        }
    
        //
        // Send User message
        //
        let message_parameters = format!("{} {} {} {}", username, hostname, server, username);  //TODO: Aparentemente hay que poner un realname tmb (Ahora mismo estoy poniendo el username 2 veces)
        match self.send_message("USER", &message_parameters){
            Ok(_) => {
    
            }
            Err(error) =>{
                return Err(error);
            }
        };
        Ok(())
    }
}
