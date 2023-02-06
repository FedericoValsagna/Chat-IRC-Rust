use std::io::{Write, Read, BufReader, BufRead};

use crate::logger::Logger;

pub fn handle<T: Write + Read>(stream: T) {
    let mut reader = BufReader::new(stream);
    let mut logger = Logger::new();
    loop {
        let mut buffer = String::new();
        match reader.read_line(&mut buffer) {
            Ok(bytes_read) => {
                if bytes_read > 0 {
                    read_message(buffer);
                }
            }
            Err(_) => {
                logger.error_log("end of stream");
                break;
            }
        }
    }
}

fn read_message(buffer: String) {
    println!("leí {}", buffer);
}
