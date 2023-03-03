use zip::ZipWriter;
use super::{received_dcc_close, DccTypes};
use crate::{
    errors::{DccError, FileError, InternalServerError},
    parser::remove_crlf,
    utils::constants::CRLF,
};
use std::{
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, Read, Seek, Write},
    net::TcpStream,
    sync::{
        mpsc::{Receiver, Sender},
        Arc, Mutex,
    },
};

const FILE_CHUNK: usize = 1024 * 1024 * 32;

/// Handles a connection between two clients
pub fn handle(
    stream: TcpStream,
    dcc_type: DccTypes,
    channel: (Receiver<String>, Sender<String>),
    is_receiving_end: bool,
) {
    let stream = Arc::new(Mutex::new(stream));
    match dcc_type {
        DccTypes::CHAT => dcc_chat(channel, stream),
        DccTypes::SEND((name, size, position, should_compress)) => {
            std::thread::spawn(move || {
                file_transfer(channel, stream, name, size, position, is_receiving_end, should_compress)
            });
        }
        DccTypes::RESUME((name, size, position, should_compress)) => {
            std::thread::spawn(move || {
                file_transfer(channel, stream, name, size, position, is_receiving_end, should_compress)
            });
        }
        DccTypes::CLOSE => dcc_close(stream),
        _ => {}
    }
}

fn dcc_chat(channel: (Receiver<String>, Sender<String>), stream: Arc<Mutex<TcpStream>>) {
    if let Ok(stream) = stream.lock() {
        listen_to_peer(&stream, channel.1);
        listen_to_ui(&stream, channel.0);
    }
}

fn dcc_close(stream: Arc<Mutex<TcpStream>>) {
    if let Ok(stream) = stream.lock() {
        shutdown_stream(&stream);
    }
}

fn file_transfer(
    channel: (Receiver<String>, Sender<String>),
    stream: Arc<Mutex<TcpStream>>,
    filename: Option<String>,
    size: Option<usize>,
    position: Option<u64>,
    is_receiving_end: bool,
    should_compress: bool,
) -> Result<(), InternalServerError> {
    if let (Some(file_name), Some(size), Ok(mut stream)) = (filename, size, stream.lock()) {
        if is_receiving_end {
            download_file(&file_name, size, position, &stream, channel.1)?;
        } else {
            open_and_send_file(&file_name, position, &mut stream, should_compress)?;
        }
    }
    Ok(())
}

fn shutdown_stream(stream: &TcpStream) {
    if let Err(error) = stream.shutdown(std::net::Shutdown::Both) {
        println!(
            "Error when trying to shutdown peer to peer stream: {:?}",
            error
        );
    }
}

fn open_and_send_file(
    filename: &str,
    position: Option<u64>,
    stream: &mut TcpStream,
    should_compress: bool,
) -> Result<(), InternalServerError> {
    let mut file = if should_compress {
        let x = compress_file(filename)?;
        println!("POS COMPRESS");
        x
    } else {
        open_file(filename, position)?
    };
    send_file(&mut file, stream)?;
    Ok(())
}

fn compress_file(filename: &str) -> Result<File, InternalServerError> {
    println!("ENTRA A COMPRESS FILE");
    let zip_filename = filename.split('.').next().ok_or(InternalServerError::DccError(DccError::ErrCompressingFileFailed));
    let zip_filename = format!("{}.zip", zip_filename?);
    let zipped_file = File::create(&zip_filename);
    if zipped_file.is_err() {
        return Err(InternalServerError::DccError(DccError::ErrCompressingFileFailed));
    }
    let zipped_file = zipped_file.unwrap();
    let mut zip = ZipWriter::new(zipped_file);
    let options = zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Bzip2);
    if zip.start_file(filename, options).is_err() {
        return Err(InternalServerError::DccError(DccError::ErrCompressingFileFailed));
    }

    let mut file_to_compress = open_file(filename, None)?;
    let mut buffer = vec![0; FILE_CHUNK];
    while let Ok(bytes_read) = file_to_compress.read(&mut buffer) {
        if bytes_read < 1 {
            break;
        }
        if zip.write_all(&buffer[..bytes_read]).is_err() {
            return Err(InternalServerError::DccError(DccError::ErrCompressingFileFailed));
        }
        buffer = vec![0; FILE_CHUNK];
    }
    if zip.finish().is_err() {
        println!("ZIP FINISH DA ERR");
        return Err(InternalServerError::DccError(DccError::ErrCompressingFileFailed));
    }
    let zipped_file = File::open(zip_filename);
    if zipped_file.is_err() {
        println!("ZIP FILE IS ERR");
        return Err(InternalServerError::DccError(DccError::ErrCompressingFileFailed));
    }
    println!("Retorna ok");
    Ok(zipped_file.unwrap())
}

fn send_file(file: &mut File, stream: &mut TcpStream) -> Result<(), InternalServerError> {
    let mut buffer = vec![0; FILE_CHUNK];
    while let Ok(bytes_read) = file.read(&mut buffer) {
        if bytes_read == 0 {
            break;
        }
        if stream.write_all(&buffer[..bytes_read]).is_err() {
            return Err(InternalServerError::DccError(
                DccError::ErrWritingToPeerFailed,
            ));
        }
    }
    Ok(())
}

fn download_file(
    filename: &str,
    size: usize,
    position: Option<u64>,
    stream: &TcpStream,
    ui_sender: Sender<String>,
) -> Result<(), InternalServerError> {
    let mut reader = BufReader::new(stream);
    let mut buffer = vec![0; FILE_CHUNK];
    let mut bytes_count = 0;
    let mut file = open_file_for_download(filename, &mut bytes_count, position)?;
    loop {
        match reader.read(&mut buffer) {
            Ok(bytes_read) => {
                if bytes_read < 1 {
                    break;
                }
                if file.write_all(&buffer[..bytes_read]).is_err() {
                    break;
                }
                bytes_count += bytes_read;
                let download_percentage = bytes_count * 100 / size;
                if ui_sender.send(format!("{}", download_percentage)).is_err() {
                    return Err(InternalServerError::DccError(
                        DccError::ErrWritingToUiChannelFailed,
                    ));
                }
                // let mut condicion_de_corte = false;
                // for character in buffer {
                //     if character == 97 {
                //         println!("Encuenta la a");
                //         condicion_de_corte = true;
                //     }
                // }
                // if condicion_de_corte {
                //     println!("CORTA!");
                //     break;
                // }
                buffer = vec![0; FILE_CHUNK];
            }
            Err(e) => {
                println!("Error while downloading file: {:?}", e);
                break;
            }
        }
    }
    notify_ui_to_resume_download(bytes_count, size, &ui_sender)?;
    shutdown_stream(stream);
    Ok(())
}

fn open_file_for_download(
    filename: &str,
    bytes_count: &mut usize,
    position: Option<u64>,
) -> Result<File, InternalServerError> {
    let file = OpenOptions::new().create(true).append(true).open(filename);
    if file.is_err() {
        return Err(InternalServerError::FileError(FileError::OpeningError));
    }
    let mut file = file.unwrap();
    if let Some(position) = position {
        if file.seek(std::io::SeekFrom::Start(position)).is_err() {
            return Err(InternalServerError::FileError(FileError::OpeningError));
        }
        *bytes_count += position as usize;
    }
    Ok(file)
}

fn notify_ui_to_resume_download(
    bytes_count: usize,
    file_size: usize,
    ui_sender: &Sender<String>,
) -> Result<(), InternalServerError> {
    if bytes_count < file_size {
        println!("File was not completely downloaded");
        if let Err(error) = ui_sender.send("DCC RESUME".to_string()) {
            println!("Error while writing to ui sender {:?}", error);
            return Err(InternalServerError::DccError(
                DccError::ErrWritingToUiChannelFailed,
            ));
        }
    }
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
