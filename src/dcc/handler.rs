use super::DccTypes;
use crate::{logger::Logger, parser::remove_crlf, utils::constants::CRLF};
use std::{
    io::{BufRead, BufReader, Read, Write},
    sync::mpsc::{Receiver, Sender},
};

pub fn handle<T: Write + Read>(
    mut stream: T,
    dcc_type: DccTypes,
    channel: (Receiver<String>, Sender<String>),
) {
    // Used for testing
    let mut msg = String::from("HOLA PEER");
    msg.push_str(CRLF);
    stream.write_all(msg.as_bytes()).unwrap();

    let mut reader = BufReader::new(stream);
    let mut logger = Logger::new();
    loop {
        let mut buffer = String::new();
        match reader.read_line(&mut buffer) {
            Ok(bytes_read) => if bytes_read > 0 && should_close_connection(&buffer) {},
            Err(_) => {
                logger.error_log("end of stream");
                break;
            }
        }
    }
}

fn should_close_connection(buffer: &str) -> bool {
    remove_crlf(buffer) == "DCC CLOSE"
}
