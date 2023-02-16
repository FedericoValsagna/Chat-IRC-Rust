use super::{DccTypes, get_type};
use crate::parser::remove_crlf;
use gtk::glib::{Receiver, Sender};
use std::{io::{BufRead, BufReader, Read, Write}, thread::JoinHandle, net::TcpStream, sync::{Arc, Mutex}};

struct ThreadManager {
    pub threads: Vec<Option<JoinHandle<()>>>
}

impl ThreadManager {
    fn new () -> ThreadManager {
        ThreadManager {
            threads: vec![]
        }
    }
}

impl Drop for ThreadManager {
    fn drop(&mut self) {
        self.threads
            .iter_mut()
            .for_each(|handle| {
                if let Some(handle) = handle.take() {
                    if let Err(err) = handle.join() {
                        println!("Error while attempting to close thread {:?}", err);
                    }
                }
            })
    }
}

pub fn handle(
    stream: TcpStream,
    dcc_type: DccTypes,
    channel: (Receiver<String>, Sender<String>),
) {
    let mut thread_manager = ThreadManager::new();
    let stream = Arc::new(Mutex::new(stream));
    match dcc_type {
        DccTypes::CHAT => {
            let handle = std::thread::spawn(move || dcc_chat(channel, stream));
            thread_manager.threads.push(Some(handle));
        },
        DccTypes::SEND => {
            let handle = std::thread::spawn(move || dcc_send(channel, stream));
            thread_manager.threads.push(Some(handle));
        },
        DccTypes::CLOSE => {},
        DccTypes::RESUME => {},
    }
}

fn dcc_chat(channel: (Receiver<String>, Sender<String>), stream: Arc<Mutex<TcpStream>>) {
    let socket = Arc::clone(&stream);

    // Ver si esto genera un deadlock
    // Seguro tenga que lockear el socket aca y adentro de los threads pasar un bufreader
    listen_to_peer(stream, channel.1);
    listen_to_ui(socket, channel.0);
}

fn dcc_send<T: Write + Read>(channel: (Receiver<String>, Sender<String>), mut stream: Arc<Mutex<T>>) {}

fn listen_to_peer(stream: Arc<Mutex<TcpStream>>, ui_sender: Sender<String>) {
    std::thread::spawn(move || {
        if let Ok(mut stream) = stream.lock() {
            read_from_stream(&mut stream, ui_sender);
        }
    });
}

fn listen_to_ui(peer: Arc<Mutex<TcpStream>>, ui_receiver: Receiver<String>) {
    std::thread::spawn(move || {
        if let Ok(mut stream) = peer.lock() {
            read_from_ui(&mut stream, ui_receiver);
        }
    });
}

fn read_from_stream(stream: &mut TcpStream, ui_sender: Sender<String>) {
    let mut reader = BufReader::new(stream);
    let mut buf = String::new();
    loop {
        match reader.read_line(&mut buf) {
            Ok(bytes) => {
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
            Err(_) => {
                break;
            }
        }
    }
}

fn read_from_ui(stream: &mut TcpStream, ui_receiver: Receiver<String>) {
    // TODO: fijarme como user el receiver de gtk
    // Si recibo algo de la ui, lo escribo en el stream
}
