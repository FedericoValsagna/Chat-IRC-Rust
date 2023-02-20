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
        println!("Joining dcc threads...");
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
    let mut thread_manager = ThreadManager::new();
    let stream = Arc::new(Mutex::new(stream));
    match dcc_type {
        DccTypes::CHAT => {
            let handle = std::thread::spawn(move || dcc_chat(channel, stream, &thread_manager));
            thread_manager.threads.push(Some(handle));
        }
        DccTypes::SEND => {
            let handle = std::thread::spawn(move || dcc_send(channel, stream));
            thread_manager.threads.push(Some(handle));
        }
        DccTypes::CLOSE => dcc_close(thread_manager, stream),
        DccTypes::RESUME => {}
    }
}

fn dcc_close(thread_manager: ThreadManager, stream: Arc<Mutex<TcpStream>>) {
    if let Ok(stream) = stream.lock() {
        if let Errr(error) = stream.shutdown(std::net::Shutdown::Both) {
            println!("Error when trying to shutdown peer to peer stream: {:?}", error);
        }
    }
    drop(thread_manager)
}

fn dcc_chat(channel: (Receiver<String>, Sender<String>), stream: Arc<Mutex<TcpStream>>, thread_manager: &ThreadManager) {
    if let Ok(stream) = stream.lock() {
        listen_to_peer(&stream, channel.1, thread_manager);
        listen_to_ui(&stream, channel.0, thread_manager);
    }
}

fn dcc_send<T: Write + Read>(
    _channel: (Receiver<String>, Sender<String>),
    mut _stream: Arc<Mutex<T>>,
) {
}

fn listen_to_peer(stream: &TcpStream, ui_sender: Sender<String>, thread_manager: &ThreadManager) {
    if let Ok(cloned_stream) = stream.try_clone() {
        let handle = std::thread::spawn(move || {
            read_from_peer(&cloned_stream, ui_sender);
        });
        thread_manager.threads.push(Some(handle));
    }
}

fn listen_to_ui(peer: &TcpStream, ui_receiver: Receiver<String>, thread_manager: &ThreadManager) {
    if let Ok(stream) = peer.try_clone() {
        let handle = std::thread::spawn(move || {
            read_from_ui(stream, ui_receiver);
        });
        thread_manager.threads.push(Some(handle));
    }
}

fn read_from_peer(peer: &TcpStream, ui_sender: Sender<String>) {
    let mut reader = BufReader::new(peer);
    let mut buf = String::new();
    while let Ok(bytes) = reader.read_line(&mut buf) {
        if bytes < 1 {
            break;
        }
        remove_crlf(&buf);
        if let Some(dcc_type) = get_type(&buf) {
            if dcc_type.is_dcc_close() {
                break;
            }
        }
        if ui_sender.send(buf.to_owned()).is_err() {
            break;
        }
    }
}

fn read_from_ui(mut peer: TcpStream, ui_receiver: Receiver<String>) {
    while let Ok(mut peer_message) = ui_receiver.recv() {
        peer_message.push_str(CRLF);
        if peer.write_all(peer_message.as_bytes()).is_err() {
            println!("Error while attempting to write to ui_receiver");
        }
    }
}
