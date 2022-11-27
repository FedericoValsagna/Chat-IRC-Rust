use std::{
    fs::File,
    io::{ErrorKind, Write},
    sync::{mpsc, Arc, Mutex},
    thread,
};

use crate::{threads::signals::Signal, utils::constants::CRLF};

pub struct Logger {
    log_thread: Option<thread::JoinHandle<()>>,
    pub sender: Arc<Mutex<mpsc::Sender<Signal>>>,
    receiver: Arc<Mutex<mpsc::Receiver<Signal>>>,
}

pub type LoggerSender = Arc<Mutex<mpsc::Sender<Signal>>>;

impl Default for Logger {
    fn default() -> Self {
        Self::new()
    }
}

impl Logger {
    /// Create new instance of Logger
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            log_thread: None,
            sender: Arc::new(Mutex::new(sender)),
            receiver: Arc::new(Mutex::new(receiver)),
        }
    }
    pub fn start_logging(&mut self) {
        println!("Started writing log thread");
        let receiver = Arc::clone(&self.receiver);
        self.log_thread = Some(thread::spawn(move || loop {
            if let Ok(receiver) = receiver.lock() {
                match receiver.recv() {
                    Ok(Signal::DataToLog(data)) => {
                        match File::options().create_new(true).append(true).open("logs") {
                            Ok(file) => {
                                let mut file = file;
                                if let Err(error) = file.write_all(data.as_bytes()) {
                                    println!("Error while writing logs: {:?}", error);
                                    break;
                                }
                            }
                            Err(e) => {
                                if e.kind() == ErrorKind::AlreadyExists {
                                    match File::options().append(true).open("logs") {
                                        Ok(file) => {
                                            let mut file = file;
                                            if let Err(error) = file.write_all(data.as_bytes()) {
                                                println!("Error while writing logs: {:?}", error);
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
                    Ok(Signal::Terminate) => {
                        break;
                    }
                    Err(e) => {
                        println!("Error while writing logs to the database: {:?}", e);
                        break;
                    }
                    _ => {
                        println!("Can't write logs to database");
                    }
                }
            }
        }));
    }

    pub fn stop(&mut self) {
        if let Ok(sender) = self.sender.lock() {
            if let Err(error) = sender.send(Signal::Terminate) {
                println!(
                    "Error while sending terminate signal to db manager: {:?}",
                    error
                );
            }
        }
        if let Some(thread) = self.log_thread.take() {
            if let Err(error) = thread.join() {
                println!("Error while stopping logger: {:?}", error);
            }
        }
        println!("stopped thread");
    }

    pub fn error_log(&mut self, error_msg: &str, log_msg: String) {
        let mut error_msg = error_msg.to_owned();
        if error_msg.ends_with(CRLF) {
            error_msg.pop(); // remove CR
            error_msg.pop(); // remove LF
        }
        let log_to_write = format!("ERROR: {}\n", error_msg);
        if let Ok(sender) = self.sender.lock() {
            match sender.send(Signal::DataToLog(log_to_write)) {
                Ok(_) => println!("{}", log_msg),
                Err(_) => println!("Error when registring log to db"),
            }
        }
    }

    pub fn warn_log(&mut self, mut error_msg: String, log_msg: String) {
        error_msg.pop(); // need to remove the /0 char
        let log_to_write = format!("WARN: {}\n", error_msg);
        if let Ok(sender) = self.sender.lock() {
            match sender.send(Signal::DataToLog(log_to_write)) {
                Ok(_) => println!("{}", log_msg),
                Err(_) => println!("Error when registring log to db"),
            }
        }
    }

    pub fn info_log(&mut self, log_msg: String) {
        let log_to_write = "INFO: OK_REPLY\n".to_string();
        if let Ok(sender) = self.sender.lock() {
            match sender.send(Signal::DataToLog(log_to_write)) {
                Ok(_) => println!("{}", log_msg),
                Err(_) => println!("Error when registring log to db"),
            }
        }
    }

    pub fn neutral_log(&mut self, msg: &str, log_msg: String) {
        let mut msg = msg.to_owned();
        msg.pop();
        let log_to_write = format!("INFO: {}\n", msg);
        if let Ok(sender) = self.sender.lock() {
            match sender.send(Signal::DataToLog(log_to_write)) {
                Ok(_) => println!("{}", log_msg),
                Err(_) => println!("Error when registring log to db"),
            }
        }
    }
}
