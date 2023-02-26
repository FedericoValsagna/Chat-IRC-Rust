use super::{received_dcc_close, DccTypes};
use crate::{parser::remove_crlf, utils::constants::CRLF, errors::{InternalServerError, FileError}};
use std::{
    io::{BufRead, BufReader, Write, Seek, Read, self},
    net::TcpStream,
    sync::{
        mpsc::{Receiver, Sender},
        Arc, Mutex,
    }, fs::{File, OpenOptions},
};

const FILE_CHUNK: usize = 1024;

/// Handles a connection between two clients
pub fn handle(stream: TcpStream, dcc_type: DccTypes, channel: (Receiver<String>, Sender<String>), is_receiving_end: bool) {
    let stream = Arc::new(Mutex::new(stream));
    match dcc_type {
        DccTypes::CHAT => {
            std::thread::spawn(move || dcc_chat(channel, stream));
        }
        DccTypes::SEND((filename, size)) => {
            std::thread::spawn(move || dcc_send(channel, stream, filename, size, is_receiving_end));
        }
        DccTypes::CLOSE => dcc_close(stream),
        DccTypes::RESUME(_) => {}
    }
}

fn dcc_close(stream: Arc<Mutex<TcpStream>>) {
    if let Ok(stream) = stream.lock() {
        shutdown_stream(&stream);
    }
}

fn shutdown_stream(stream: &TcpStream) {
    if let Err(error) = stream.shutdown(std::net::Shutdown::Both) {
        println!(
            "Error when trying to shutdown peer to peer stream: {:?}",
            error
        );
    }
}

fn dcc_chat(channel: (Receiver<String>, Sender<String>), stream: Arc<Mutex<TcpStream>>) {
    if let Ok(stream) = stream.lock() {
        listen_to_peer(&stream, channel.1);
        listen_to_ui(&stream, channel.0);
    }
}

fn dcc_send(
    channel: (Receiver<String>, Sender<String>),
    stream: Arc<Mutex<TcpStream>>,
    filename: Option<String>,
    size: Option<usize>,
    is_receiving_end: bool,
) -> Result<(), InternalServerError> {
    if let (Some(filename), Some(size), Ok(mut stream)) = (filename, size, stream.lock()) {
        if is_receiving_end {
            download_file(&filename, size, &stream, channel.1)?;
        } else {
            send_file_to_peer(&filename, size, &mut stream)?;
        }
    }
    Ok(())
}

fn send_file_to_peer(filename: &str, size: usize, stream: &mut TcpStream) -> Result<(), InternalServerError> {
    let mut file = open_file(filename, None)?;
    send_file(&mut file, stream)?;
    Ok(())
}

fn send_file(file: &mut File, stream: &mut TcpStream) -> Result<(), InternalServerError> {
    let mut buffer = [0; FILE_CHUNK];
    while let Ok(bytes_read) = file.read(&mut buffer) {
        if bytes_read == 0 {
            break;
        }
        println!("Buffer: {:?}", buffer);
        println!("Buffer: {:?}", &buffer[..bytes_read]);
        if stream.write_all(&buffer[..bytes_read]).is_err() {
            // TODO: add correct error
            println!("Error a la hora de escribir en el socket al leer el archivo");
            return Err(InternalServerError::SystemError(crate::errors::SystemError::ErrLock));
        }
        println!("Send enviado");
    }
    println!("Salio del while de send file");
    Ok(())
}

fn download_file(filename: &str, size: usize, stream: &TcpStream, ui_sender: Sender<String>) -> Result<(), InternalServerError> {
    let mut reader = BufReader::new(stream);
    // let mut buffer: Vec<u8> = Vec::with_capacity(FILE_CHUNK);
    let mut buffer: Vec<u8> = vec![];

    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .append(true)
        .open(filename);

    if file.is_err() {
        return Err(InternalServerError::FileError(FileError::WritingFile));
    }

    let mut file = file.unwrap();

    loop {
        match reader.read_to_end(&mut buffer) {
            Ok(bytes_read) => {
                if bytes_read < 1 {
                    continue;
                }
                println!("Handler Ok: Buffer: {:?}", buffer);
                file.write_all(&buffer).unwrap();
                let download_percentage = bytes_read * 100 / size;
                let download_percentage = format!("{}", download_percentage);
                ui_sender.send(download_percentage).unwrap();
                buffer.clear();
            },
            Err(ref e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                println!("Handler Err: Buffer: {:?}", buffer);
                file.write_all(&buffer).unwrap();
                let download_percentage = buffer.len() * 100 / size;
                let download_percentage = format!("{}", download_percentage);
                ui_sender.send(download_percentage).unwrap();
                buffer.clear();
                break;
            }
            Err(_) => {
                println!("Print 1");
                continue;
            }
        }
    }

    shutdown_stream(stream);

    Ok(())
}

fn open_file(path: &str, position: Option<u64>) -> Result<File, InternalServerError> {
    let file = File::open(path);
    if file.is_err() {
        return Err(InternalServerError::FileError(FileError::OpeningError));
    }
    let mut file = file.unwrap();

    if let Some(position) = position {
        if file.seek(std::io::SeekFrom::Start(position)).is_err() {
            return Err(InternalServerError::FileError(FileError::OpeningError));
        }
    }

    Ok(file)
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

fn read_from_peer(peer: &TcpStream, ui_sender: Sender<String>, ) {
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
