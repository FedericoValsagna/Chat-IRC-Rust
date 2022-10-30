use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::sync::{
    atomic::{AtomicBool, Ordering::SeqCst},
    Arc,
};
use std::thread;

use crate::errors::error::Error;
use crate::utils::{Message, ServerMessage};

/// Entity in charge of managing requests to the database
/// `write_thread`: thread dedicated to writing to the database
/// `file_name`: name of the file to write to (WIP, maybe we need more than one file?)
/// `alive`: signal used to stop or start the `write_thread`
pub struct DatabaseManager {
    write_thread: Option<thread::JoinHandle<()>>,
    alive: Arc<AtomicBool>,
}

impl DatabaseManager {
    /// Create new instance of a Databasemanager
    pub fn new() -> Self {
        Self {
            write_thread: None,
            alive: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Spawns a new thread and writes the data to a file
    /// while the thread is still running
    pub fn write(&mut self, message: ServerMessage) {
        let alive = Arc::clone(&self.alive);
        let mut line_to_write: String = "".to_string();
        // TODO: this match condition could be refactored, maybe in each condition we would
        // want to write something different
        match message {
            ServerMessage::Operator(msg) => {
                line_to_write = format!(
                    "{},{}\n",
                    msg.get_command_type(),
                    msg.get_params().join(" ")
                );
            }
            ServerMessage::Nick(msg) => {
                line_to_write = format!(
                    "{},{}\n",
                    msg.get_command_type(),
                    msg.get_params().join(" ")
                );
            }
            ServerMessage::Pass(msg) => {
                line_to_write = format!(
                    "{},{}\n",
                    msg.get_command_type(),
                    msg.get_params().join(" ")
                );
            }
            ServerMessage::User(msg) => {
                line_to_write = format!(
                    "{},{}\n",
                    msg.get_command_type(),
                    msg.get_params().join(" ")
                );
            }
            ServerMessage::Quit(msg) => {
                line_to_write = format!(
                    "{},{}\n",
                    msg.get_command_type(),
                    msg.get_params().join(" ")
                );
            }
            ServerMessage::PrivMsg(msg) => {
                line_to_write = format!(
                    "{},{}\n",
                    msg.get_command_type(),
                    msg.get_params().join(" ")
                );
            }
            _ => {}
        }
        println!("SE RECIVIO EL COMANDO: {:?}", line_to_write);
        self.write_thread = Some(thread::spawn(move || {
            while alive.load(SeqCst) {
                let f = File::options().create_new(true).append(true).open("users");
                match f {
                    Ok(file) => {
                        let mut file = file;
                        file.write_all(line_to_write.as_bytes()).unwrap();
                    }
                    Err(e) => {
                        if e.kind() == ErrorKind::AlreadyExists {
                            // TODO: remove these unwraps
                            let mut file = File::options().append(true).open("users").unwrap();
                            file.write_all(line_to_write.as_bytes()).unwrap();
                        }
                    }
                }
                alive.store(false, SeqCst);
            }
        }));
    }

    /// Sets the `alive` flag to true and lets the
    /// thread write in the file.
    pub fn start(&mut self) {
        self.alive.store(true, SeqCst);
    }

    /// Stops the thread and sets the `alive` flag to false
    pub fn stop(&mut self) {
        // TODO: implement better error handling
        let error = Error {
            name: "StoppingThreadError".to_string(),
            message: "Error while trying to stop thread".to_string(),
        };
        self.write_thread
            .take()
            .expect(&error.message)
            .join()
            .expect(&error.message);
        self.alive.store(false, SeqCst);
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

        return false;
    }
}
