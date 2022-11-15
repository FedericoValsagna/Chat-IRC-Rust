use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::sync::Mutex;
use std::sync::{mpsc, Arc};
use std::thread;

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
                    Ok(Signal::IsRegisteredUser(nick, sender)) => {
                        let is_regstered = Self::client_is_registered(nick);
                        if let Err(err) = sender.send(is_regstered) {
                            println!("Error when sending result from db {:?}", err);
                        }
                    }
                    Ok(Signal::AmountOfRecords(sender)) => {
                        let amount_of_records = Self::amount_of_registries();
                        if let Err(err) = sender.send(amount_of_records) {
                            println!("Error when sending result from db {:?}", err);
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

    pub fn client_is_registered(nick: String) -> bool {
        let file = match File::open("users") {
            Ok(file) => file,
            Err(_) => {
                return false;
            }
        };

        let reader: BufReader<File> = BufReader::new(file);

        for line in reader.lines() {
            let l = line.unwrap();
            if l.contains(&nick) {
                return true;
            }
        }

        false
    }

    pub fn amount_of_registries() -> i32 {
        let file = match File::open("users") {
            Ok(file) => file,
            Err(_) => {
                return -1;
            }
        };

        let reader: BufReader<File> = BufReader::new(file);
        let mut lines_count = 0;

        for _line in reader.lines() {
            lines_count += 1;
        }

        lines_count
    }
}
