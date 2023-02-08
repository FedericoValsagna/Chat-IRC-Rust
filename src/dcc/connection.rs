use std::{net::{TcpStream, TcpListener}, io::{BufReader, BufRead}};
use crate::{parser, message::ServerMessage, logger::Logger, utils::utility_functions::line_ends_with_crlf};

use super::{handler, is_dcc_msg};

pub fn open_ctc_connection(privmsg_params: &Vec<String>) {
    // TODO: find safe way of indexing vector
    let address = build_address(privmsg_params);
    let mut logger = Logger::new();
    match TcpListener::bind(address) {
        Ok(listener) => {
            std::thread::spawn(move || {
                let mut incomming_socket: Option<TcpStream> = None;
                for stream in listener.incoming() {
                    logger.info_log("New CTC connection received");
                    match stream {
                        Ok(socket) => {
                            incomming_socket = Some(socket);
                            break;
                        }
                        Err(_) => {
                            logger.error_log("Couldn't establish CTC connection");
                        }
                    }
                }
                if let Some(peer_connection) = incomming_socket {
                    handler::handle(peer_connection);
                }
            });
        }
        Err(error) => {
            println!("{:?}", error);
        }
    }
}

pub fn check_for_ctc_connection(buffer: String) {
    let server_message = parser::new_message(buffer);
    match server_message {
        Ok(message) => {
            match message {
                ServerMessage::PrivMsg(data) => {
                    if !is_dcc_msg(&data.text) {
                        return;
                    }
                    let ip = &data.params[4];
                    let mut port = data.params[5].to_owned();
                    port.pop();
                    port.pop();
                    let address = format!("{}:{}", ip, port);
                    if let Ok(mut stream) = TcpStream::connect(address) {
                        listen_from(&mut stream);
                    }
                }
                _ => {
                    println!("No es un privmsg");
                }
            }
        }
        Err(_) => {
            // add logger
            println!("error at checking for connection");
        }
    }
}

// Reads constantly from buffer until connection to server is lost
pub fn listen_from(socket: &mut TcpStream) {
    let mut reader = BufReader::new(socket.try_clone().unwrap());
    std::thread::spawn(move || loop {
        let mut buf = String::new();
        match reader.read_line(&mut buf) {
            Err(e) => {
                println!("Error while reading from socket!: {}", e);
                break;
            }
            Ok(m) => {
                // if m > 0 i have something to read from the socket
                if m > 0 && line_ends_with_crlf(buf.as_bytes()) {
                    buf.pop();
                    buf.pop();
                    println!("recibi {:?}", buf);
                    check_for_ctc_connection(buf);
                } else {
                    // the server was closed, therefore the socket is broken
                    continue;
                }
            }
        };
    });
}

fn build_address(privmsg_params: &Vec<String>) -> String {
    let ip = &privmsg_params[4];
    let port = &privmsg_params[5];
    format!("{}:{}", ip, port)
}

#[cfg(test)]
mod dcc_connection_tests {
    use super::*;

    #[test]
    fn test_build_address_from_message_params() {
        let params = vec![
            "Eugene".to_string(),
            "DCC".to_string(),
            "CHAT".to_string(),
            "chat".to_string(),
            "127.0.0.1".to_string(),
            "3000".to_string()
        ];
        let expected_address = "127.0.0.1:3000".to_string();

        assert_eq!(build_address(&params), expected_address);
    }
}
