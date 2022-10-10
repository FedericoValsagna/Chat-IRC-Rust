use std::io::Write;
use std::thread;
use std::fs::File;
use std::sync::{
    Arc,
    atomic::{
        AtomicBool, Ordering::SeqCst
    }
};

use crate::user::User;

// Should I have a sender and a reciever?
pub struct DatabaseManager {
    write_thread: Option<thread::JoinHandle<()>>,
    file_name: String,
    alive: Arc<AtomicBool>
}

impl DatabaseManager {
    pub fn new(file_name: &str) -> Self {
        Self {
            write_thread: None,
            file_name: file_name.to_string(),
            alive: Arc::new(AtomicBool::new(false))
        }
    }

    pub fn write(&mut self, data: User) {
        let alive = Arc::clone(&self.alive);
        let User { nickname, hostname, username, server } = data;
        let line_to_write = format!("{},{},{},{}\n", nickname, hostname, username, server);
        self.write_thread = Some(thread::spawn(move || {
            while alive.load(SeqCst) {
                let mut file = File::options().append(true).open("users").unwrap();
                file.write_all(line_to_write.as_bytes()).unwrap();
                alive.store(false, SeqCst);
            }
        }));
    }

    pub fn start(&mut self) {
        self.alive.store(true, SeqCst);
    }

    pub fn stop(&mut self) {
        self.write_thread
           .take().expect("error")
           .join().expect("error");
        self.alive.store(false, SeqCst);
    }
}
