use std::io::Write;
use std::mem::swap;
use std::thread;
use std::net::TcpStream;
use std::fs::File;

use crate::user::User;

pub struct DatabaseManager {
    write_thread: Option<thread::JoinHandle<()>>,
    file_name: String,
    alive: bool
}

impl DatabaseManager {
    pub fn new(file_name: &str) -> Self {
        Self {
            write_thread: None,
            file_name: file_name.to_string(),
            alive: true
        }
    }

    pub fn write(&mut self, data: User) -> Result<Option<thread::JoinHandle<()>>, _> {
        self.write_thread = Some(thread::spawn(|| {
            loop {
                let file = File::options().append(true).open("users")?;
                //let User { nickname, hostname, username, server } = data;
                //let line_to_write = format!("{},{},{},{}", nickname, hostname, username, server);
                //let line_to_write = format!("erne,pepe,erne,2");
                file.write_all("erne,pepe,erne,2".to_string().as_bytes());
            }
        }));
        Ok(self.write_thread)
    }

    pub fn close(&mut self) {
        self.alive = false;
        let mut handle = None;
        swap(&mut handle, &mut self.write_thread);
        handle
            .expect("error")
            .join();
    }
}
