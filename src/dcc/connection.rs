use super::{handler::handle, received_dcc_close, DccTypes};
use crate::{
    errors::{DccError, InternalServerError},
    logger::Logger,
    utils::constants::RPL_NO_NICK,
};
use std::{
    io,
    net::{TcpListener, TcpStream},
    sync::mpsc::{Receiver, Sender},
    thread,
};

/// Listens for a peer connection
pub fn await_peer_connection(
    address: &str,
    dcc_type: DccTypes,
    channel: (Receiver<String>, Sender<String>),
    is_receiving_end: bool,
) -> Result<(), InternalServerError> {
    let mut logger = Logger::new();
    match TcpListener::bind(address) {
        Ok(listener) => {
            thread::spawn(move || {
                let peer_connection = listen_for_peer_connection(listener, &mut logger, &channel.0);
                if accept_new_connection(peer_connection, dcc_type, channel, is_receiving_end).is_err() {
                    println!("Failed to accept incoming dcc connection");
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
    is_receiving_end: bool,
) -> Result<(), InternalServerError> {
    match TcpStream::connect(address) {
        Ok(stream) => {
            // TODO: add graceful shutdown of thread
            thread::spawn(move || handle(stream, dcc_type, channel, is_receiving_end));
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
    is_receiving_end: bool,
) -> Result<(), InternalServerError> {
    match peer_connection {
        Some(stream) => {
            // TODO: add graceful shutdown of thread
            notify_connection_accepted(&channel.1)?;
            thread::spawn(move || {
                handle(stream, dcc_type, channel, is_receiving_end);
            });
            Ok(())
        }
        None => Err(InternalServerError::DccError(
            DccError::ErrDccConnectionFailed,
        )),
    }
}

fn notify_connection_accepted(ui_sender: &Sender<String>) -> Result<(), InternalServerError> {
    // TODO: ver si hayfile_position otra cosa mas del protocolo que podamos mandar
    let notification = String::from("DCC CHAT");
    if ui_sender.send(notification).is_ok() {
        return Ok(());
    }
    println!("Error when trying to send connection accepted notification");
    Err(InternalServerError::DccError(
        DccError::ErrDccConnectionFailed,
    ))
}

fn listen_for_peer_connection(
    listener: TcpListener,
    logger: &mut Logger,
    receiver: &Receiver<String>,
) -> Option<TcpStream> {
    let mut incomming_socket: Option<TcpStream> = None;
    listener
        .set_nonblocking(true)
        .expect("Couldn't set nonblocking for TcpListener to wait for DCC connection");
    for stream in listener.incoming() {
        match stream {
            Ok(socket) => {
                logger.info_log("DCC", RPL_NO_NICK, "New CTC connection received");
                incomming_socket = Some(socket);
                break;
            }
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                if let Ok(message_from_ui) = receiver.try_recv() {
                    if received_dcc_close(&message_from_ui) {
                        logger.info_log(
                            "DCC",
                            RPL_NO_NICK,
                            "DCC connection was not accepted by receiver",
                        );
                        break;
                    }
                }
                continue;
            }
            Err(_) => {
                logger.error_log("DCC", RPL_NO_NICK, "Couldn't establish CTC connection");
                break;
            }
        }
    }
    println!("Listener ended, incoming socket: {:?}", incomming_socket);
    incomming_socket
}
