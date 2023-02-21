use super::{
    handler::{self, handle},
    DccTypes,
};
use crate::{
    errors::{DccError, InternalServerError},
    logger::Logger,
};
use std::{
    net::{TcpListener, TcpStream},
    thread,
    sync::mpsc::{Sender, Receiver}
};

/// Listens for a peer connection
pub fn await_peer_connection(
    address: &str,
    dcc_type: DccTypes,
    channel: (Receiver<String>, Sender<String>),
) -> Result<(), InternalServerError> {
    let mut logger = Logger::new();
    match TcpListener::bind(address) {
        Ok(listener) => {
            let _handle = thread::spawn(move || {
                let peer_connection = listen_for_peer_connection(listener, &mut logger);
                if accept_new_connection(peer_connection, dcc_type, channel).is_err() {
                    println!("Failed to accept new connection");
                };
            });
            Ok(())
        }
        Err(_) => Err(InternalServerError::DccError(
            DccError::ErrOpeningConnectionFailed,
        )),
    }
}

/// Connects current client to peer address
pub fn connect_to_peer(
    address: &str,
    dcc_type: DccTypes,
    channel: (Receiver<String>, Sender<String>),
) -> Result<(), InternalServerError> {
    match TcpStream::connect(address) {
        Ok(stream) => {
            // TODO: add graceful shutdown of thread
            let _handle = thread::spawn(move || handle(stream, dcc_type, channel));
            Ok(())
        }
        Err(_) => Err(InternalServerError::DccError(
            DccError::ErrDccConnectionFailed,
        )),
    }
}

fn accept_new_connection(
    peer_connection: Option<TcpStream>,
    dcc_type: DccTypes,
    channel: (Receiver<String>, Sender<String>),
) -> Result<(), InternalServerError> {
    match peer_connection {
        Some(stream) => {
            // TODO: add graceful shutdown of thread
            notify_connection_accepted(&channel.1)?;
            let _handle = thread::spawn(move || {
                handler::handle(stream, dcc_type, channel);
            });
            Ok(())
        }
        None => Err(InternalServerError::DccError(
            DccError::ErrDccConnectionFailed
        )),
    }
}

fn notify_connection_accepted(ui_sender: &Sender<String>) -> Result<(), InternalServerError> {
    // TODO: ver si hay otra cosa mas del protocolo que podamos mandar
    let notification = String::from("DCC CHAT");
    if ui_sender.send(notification).is_ok() {
        return Ok(());
    }
    println!("Error when trying to send connection accepted notification");
    Err(InternalServerError::DccError(DccError::ErrDccConnectionFailed))
}

fn listen_for_peer_connection(listener: TcpListener, logger: &mut Logger) -> Option<TcpStream> {
    let mut incomming_socket: Option<TcpStream> = None;
    println!("Starting listening of connection");
    for stream in listener.incoming() {
        // TODO: agregar manera de saber si no se acepto la conexion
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
    println!("Listener ended, incoming socket: {:?}", incomming_socket);
    incomming_socket
}
