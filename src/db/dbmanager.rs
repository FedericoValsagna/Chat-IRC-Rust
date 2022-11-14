use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::sync::Mutex;
use std::sync::{mpsc, Arc};
use std::thread;

use crate::client_handler::handler_client::Client;
use crate::threads::thread_pool::Signal;

/// Entity in charge of managing requests to the database
/// `write_thread`: thread dedicated to writing to the database
/// `file_name`: name of the file to write to (WIP, maybe we need more than one file?)
/// `alive`: signal used to stop or start the `write_thread`
pub struct DatabaseManager {
    write_thread: Option<thread::JoinHandle<()>>,
    pub sender: Arc<Mutex<mpsc::Sender<Signal>>>,
    receiver: Arc<Mutex<mpsc::Receiver<Signal>>>,
}

impl DatabaseManager {
    /// Create new instance of a Databasemanager
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            write_thread: None,
            sender: Arc::new(Mutex::new(sender)),
            receiver: Arc::new(Mutex::new(receiver)),
        }
    }

    /// Spawns a new thread and writes the data to a file
    /// while the thread is still running
    pub fn start_write(&mut self) {
        println!("Started writing thread");
        let receiver = Arc::clone(&self.receiver);
        self.write_thread = Some(thread::spawn(move || loop {
            if let Ok(receiver) = receiver.lock() {
                match receiver.recv() {
                    Ok(Signal::DataToWrite(data)) => {
                        match File::options().create_new(true).append(true).open("users") {
                            Ok(file) => {
                                let mut file = file;
                                if let Err(error) = file.write_all(data.as_bytes()) {
                                    println!("Error while writing to database: {:?}", error);
                                    break;
                                }
                            }
                            Err(e) => {
                                if e.kind() == ErrorKind::AlreadyExists {
                                    match File::options().append(true).open("users") {
                                        Ok(file) => {
                                            let mut file = file;
                                            if let Err(error) = file.write_all(data.as_bytes()) {
                                                println!(
                                                    "Error while writing to database: {:?}",
                                                    error
                                                );
                                                break;
                                            }
                                        }
                                        Err(error) => {
                                            println!(
                                                "Error while opening file to write: {:?}",
                                                error
                                            );
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Ok(Signal::GetData(data)) => {
                        println!("llegue a get data del db");
                        let clients = Self::get_clients_from(data.0);
                        println!("CLIENTS DE LA DB: {:?}", clients);
                        if let Err(err) = data.1.send(clients) {
                            println!("Error when sending result from db query {:?}", err);
                        }
                    }
                    Ok(Signal::Terminate) => {
                        break;
                    }
                    Err(e) => {
                        println!("Error while writing to the database: {:?}", e);
                        break;
                    }
                    _ => {
                        println!("Can't write data to database");
                    }
                }
            }
        }));
    }

    /// Send Terminate signal to stop the loop inside the thread
    /// then shutsdown the thread.
    pub fn stop(&mut self) {
        if let Ok(sender) = self.sender.lock() {
            if let Err(error) = sender.send(Signal::Terminate) {
                println!(
                    "Error while sending terminate signal to db manager: {:?}",
                    error
                );
            }
        }
        if let Some(thread) = self.write_thread.take() {
            if let Err(error) = thread.join() {
                println!("Error while stopping db manager: {:?}", error);
            }
        }
        println!("stopped thread");
    }

    pub fn value_exists(&mut self, value: String) -> bool {
        let file = match File::open("users") {
            Ok(file) => file,
            Err(_) => {
                return false;
            }
        };

        let reader: BufReader<File> = BufReader::new(file);

        for line in reader.lines() {
            let l = line.unwrap();
            if l.contains(&value) {
                return true;
            }
        }

        false
    }

    fn get_clients_from(query: Vec<String>) -> Vec<Client> {
        let file = match File::open("users") {
            Ok(file) => file,
            Err(_) => {
                return vec![];
            }
        };
        let reader: BufReader<File> = BufReader::new(file);
        let mut res = vec![];
        println!("QUERY: {:?}", query);

        for line in reader.lines() {
            if let Ok(user_data) = line {
                let data: Vec<&str> = user_data.split(',').collect();
                let nick = data[0].to_string();
                println!("NICK DATA FROM DB: {}", nick);
                // FIXME: for some reason it never goes into this if
                if query.iter().any(|query_nick| query_nick == &nick) {
                    println!("ENTRE AL IF");
                    res.push(Client {
                        nickname: Some(data[0].to_string()),
                        hostname: None,
                        username: None,
                        realname: Some(data[2].to_string()),
                        server: None,
                        password: Some(data[1].to_string()),
                        socket: None,
                        is_registered: None,
                        is_operator: None,
                    });
                }
            }
        }

        println!("arme vector de clientes en db manager");
        res
    }
}
