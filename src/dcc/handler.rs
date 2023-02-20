use super::{get_type, DccTypes};
use crate::{parser::remove_crlf, utils::constants::CRLF};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    sync::{
        mpsc::{Receiver, Sender},
        Arc, Mutex,
    },
    thread::JoinHandle,
};

struct ThreadManager {
    pub threads: Vec<Option<JoinHandle<()>>>,
}

impl ThreadManager {
    fn new() -> ThreadManager {
        ThreadManager { threads: vec![] }
    }
}

impl Drop for ThreadManager {
    fn drop(&mut self) {
        self.threads.iter_mut().for_each(|handle| {
            if let Some(handle) = handle.take() {
                if let Err(err) = handle.join() {
                    println!("Error while attempting to close thread {:?}", err);
                }
            }
        })
    }
}

/// Handles a connection between two clients
pub fn handle(stream: TcpStream, dcc_type: DccTypes, channel: (Receiver<String>, Sender<String>)) {
    let _thread_manager = Arc::new(Mutex::new(ThreadManager::new()));
    let stream = Arc::new(Mutex::new(stream));
    match dcc_type {
        DccTypes::CHAT => {
            std::thread::spawn(move || dcc_chat(channel, stream));
        }
        DccTypes::SEND => {
            std::thread::spawn(move || dcc_send(channel, stream));
        }
        DccTypes::CLOSE => dcc_close(stream),
        DccTypes::RESUME => {}
    }
}

fn dcc_close(stream: Arc<Mutex<TcpStream>>) {
    if let Ok(stream) = stream.lock() {
        shutdown_stream(&stream);
    }
}

fn shutdown_stream(stream: &TcpStream) {
    if let Err(error) = stream.shutdown(std::net::Shutdown::Both) {
        println!("Error when trying to shutdown peer to peer stream: {:?}", error);
    }
}

fn dcc_chat(channel: (Receiver<String>, Sender<String>), stream: Arc<Mutex<TcpStream>>) {
    if let Ok(stream) = stream.lock() {
        listen_to_peer(&stream, channel.1);
        listen_to_ui(&stream, channel.0);
    }
}

fn dcc_send<T: Write + Read>(
    _channel: (Receiver<String>, Sender<String>),
    mut _stream: Arc<Mutex<T>>,
) {
}

fn listen_to_peer(stream: &TcpStream, ui_sender: Sender<String>) {
    if let Ok(cloned_stream) = stream.try_clone() {
        std::thread::spawn(move || {
            read_from_peer(&cloned_stream, ui_sender);
        });
    }
}

fn listen_to_ui(peer: &TcpStream, ui_receiver: Receiver<String>) {
    if let Ok(stream) = peer.try_clone() {
        std::thread::spawn(move || {
            read_from_ui(stream, ui_receiver);
        });
    }
}

fn read_from_peer(peer: &TcpStream, ui_sender: Sender<String>) {
    let mut reader = BufReader::new(peer);
    let mut buf = String::new();
    while let Ok(bytes) = reader.read_line(&mut buf) {
        if bytes < 1 {
            break;
        }
        buf = remove_crlf(&buf).to_string();
        if ui_sender.send(buf.to_owned()).is_err() || received_dcc_close(&buf) {
            shutdown_stream(peer);
            break;
        }
        buf.clear();
    }
}

fn read_from_ui(mut peer: TcpStream, ui_receiver: Receiver<String>) {
    while let Ok(mut peer_message) = ui_receiver.recv() {
        peer_message.push_str(CRLF);
        if peer.write_all(peer_message.as_bytes()).is_err() {
            println!("Writing to peer failed, connection must have been closed.");
            break;
        }
        remove_crlf(&peer_message);
        if received_dcc_close(&peer_message) {
            break;
        }
    }
}

fn received_dcc_close(msg: &str) -> bool {
    if let Some(dcc_type) = get_type(msg) {
        return dcc_type.is_dcc_close();
    }
    false
}
