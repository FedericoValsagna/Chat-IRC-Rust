use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::sync::Mutex;
use std::sync::{mpsc, Arc};
use std::thread;

use crate::client_handler::handler_client::Client;
use crate::errors::error::Error;
use crate::logger::LoggerSender;
use crate::threads::signals::Signal;

/// Entity in charge of managing requests to the database
/// `write_thread`: thread dedicated to writing to the database
/// `file_name`: name of the file to write to (WIP, maybe we need more than one file?)
/// `alive`: signal used to stop or start the `write_thread`
pub struct DatabaseManager {
    write_thread: Option<thread::JoinHandle<()>>,
    pub sender: Arc<Mutex<mpsc::Sender<Signal>>>,
    receiver: Arc<Mutex<mpsc::Receiver<Signal>>>,
    pub sender_logger: Arc<Mutex<mpsc::Sender<Signal>>>,
}

impl DatabaseManager {
    /// Create new instance of a Databasemanager
    pub fn new(sender_logger: LoggerSender) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            write_thread: None,
            sender: Arc::new(Mutex::new(sender)),
            receiver: Arc::new(Mutex::new(receiver)),
            sender_logger,
        }
    }

    /// Spawns a new thread and writes the data to a file
    /// while the thread is still running
    pub fn start_write(&mut self) -> Result<(), Error> {
        let logger = self.sender_logger.lock().unwrap();
        logger.send(Signal::DataToLog("INFO: Started writing db thread\n".to_string())).unwrap();
        let receiver = Arc::clone(&self.receiver);
        let logger = Arc::clone(&self.sender_logger);
        self.write_thread = Some(thread::spawn(move || loop {
            if let Ok(receiver) = receiver.lock() {
                let logger_sender = logger.lock().unwrap();
                match receiver.recv() {
                    Ok(Signal::DataToWrite(data)) => {
                        match File::options().create_new(true).append(true).open("users") {
                            Ok(file) => {
                                let mut file = file;
                                if let Err(_error) = file.write_all(data.as_bytes()) {
                                    logger_sender.send(Signal::DataToLog(
                                        "ERROR: Error while writing to database\n".to_string(),
                                    )).unwrap();
                                    break;
                                }
                            }
                            Err(e) => {
                                if e.kind() == ErrorKind::AlreadyExists {
                                    match File::options().append(true).open("users") {
                                        Ok(file) => {
                                            let mut file = file;
                                            if let Err(_error) = file.write_all(data.as_bytes()) {
                                                logger_sender.send(Signal::DataToLog(
                                                    "ERROR: Error while writing to database\n".to_string(),
                                                )).unwrap();
                                                break;
                                            }
                                        }
                                        Err(_error) => {
                                            logger_sender.send(Signal::DataToLog(
                                                "ERROR: Error while opening file to write\n".to_string(),
                                            )).unwrap();
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Ok(Signal::IsRegisteredUser(nick, sender)) => {
                        let is_regstered = Self::client_is_registered(nick);
                        if let Err(_err) = sender.send(is_regstered) {
                            logger_sender.send(Signal::DataToLog(
                                "ERROR: Error when sending result from db\n".to_string(),
                            )).unwrap();
                        }
                    }
                    Ok(Signal::AmountOfRecords(sender)) => {
                        let amount_of_records = Self::amount_of_registries();
                        if let Err(_err) = sender.send(amount_of_records) {
                            logger_sender.send(Signal::DataToLog(
                                "ERROR: Error when sending result from db\n".to_string(),
                            )).unwrap();
                        }
                    }
                    Ok(Signal::GetClientData(data)) => {
                        let clients = Self::get_clients_from(data.0);
                        if let Err(_err) = data.1.send(clients) {
                            logger_sender.send(Signal::DataToLog(
                                "ERROR: Error when sending result from db query\n".to_string(),
                            )).unwrap();
                        }
                    }
                    Ok(Signal::Terminate) => {
                        break;
                    }
                    Err(_e) => {
                        logger_sender.send(Signal::DataToLog(
                            "ERROR: Error while writing to the database\n".to_string(),
                        )).unwrap();
                        break;
                    }
                    _ => {
                        logger_sender.send(Signal::DataToLog(
                            "ERROR: Can't write data to database\n".to_string(),
                        )).unwrap();
                    }
                }
            }
        }));
        Ok(())
    }

    /// Send Terminate signal to stop the loop inside the thread
    /// then shutsdown the thread.
    pub fn stop(&mut self) {
        let logger = Arc::clone(&self.sender_logger);
        let logger_sender = logger.lock().unwrap();
        if let Ok(sender) = self.sender.lock() {
            if let Err(_error) = sender.send(Signal::Terminate) {
                logger_sender.send(Signal::DataToLog(
                    "ERROR: Error while sending terminate signal to db manager\n".to_string(),
                )).unwrap();
            }
        }
        if let Some(thread) = self.write_thread.take() {
            if let Err(_error) = thread.join() {
                logger_sender.send(Signal::DataToLog(
                    "ERROR: Error while stopping db manager\n".to_string(),
                )).unwrap();
            }
        }
        logger_sender.send(Signal::DataToLog(
            "ERROR: Stopped db thread\n".to_string(),
        )).unwrap();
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

    fn get_clients_from(query: Vec<String>) -> Vec<Client> {
        let file = match File::open("users") {
            Ok(file) => file,
            Err(_) => {
                return vec![];
            }
        };
        let mut reader: BufReader<File> = BufReader::new(file);
        let mut res = vec![];
        let mut line = String::new();
        while let Ok(is_eof) = reader.read_line(&mut line) {
            if is_eof == 0 {
                break;
            }
            let data: Vec<&str> = line.split(',').collect();
            let nick = data[0];
            if query.iter().any(|query_nick| query_nick == nick) {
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
            line = String::new();
        }
        res
    }
}
