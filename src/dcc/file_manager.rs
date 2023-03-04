use super::handler::FILE_CHUNK;
use crate::errors::{DccError, FileError, InternalServerError};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, Write},
};
use zip::ZipWriter;

/// Recieves the name of the file to compress.
/// Returns the name of the compressed file.
pub fn compress_file(filename: &str) -> Result<String, InternalServerError> {
    let (zip_filename, mut zip) = create_zip_file(filename)?;
    let mut file_to_compress = open_file(filename, None)?;
    let mut buffer = vec![0; FILE_CHUNK];

    while let Ok(bytes_read) = file_to_compress.read(&mut buffer) {
        if bytes_read < 1 {
            break;
        }
        if zip.write_all(&buffer[..bytes_read]).is_err() {
            return Err(InternalServerError::DccError(
                DccError::ErrCompressingFileFailed,
            ));
        }
        buffer.clear();
    }
    if zip.finish().is_err() {
        return Err(InternalServerError::DccError(
            DccError::ErrCompressingFileFailed,
        ));
    }
    let zipped_file = File::open(&zip_filename);
    if zipped_file.is_err() {
        return Err(InternalServerError::DccError(
            DccError::ErrCompressingFileFailed,
        ));
    }
    Ok(zip_filename)
}

/// Opens a file at a given position or at the start of the file.
pub fn open_file(path: &str, position: Option<u64>) -> Result<File, InternalServerError> {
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

/// Opens a file or creates it if it doesn't exist. The file will be opened to append.
pub fn open_file_for_download(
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

/// Receives the name of the file to be zipped and returns the name
/// of the new zip file to be written to
fn create_zip_file(filename: &str) -> Result<(String, ZipWriter<File>), InternalServerError> {
    let zip_filename = filename
        .split('.')
        .next()
        .ok_or(InternalServerError::DccError(
            DccError::ErrCompressingFileFailed,
        ));
    let zip_filename = format!("{}.zip", zip_filename?);
    let zipped_file = File::create(&zip_filename);
    if zipped_file.is_err() {
        return Err(InternalServerError::DccError(
            DccError::ErrCompressingFileFailed,
        ));
    }
    let zipped_file = zipped_file.unwrap();
    let mut zip = ZipWriter::new(zipped_file);
    let options =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Stored);
    if zip.start_file(filename, options).is_err() {
        return Err(InternalServerError::DccError(
            DccError::ErrCompressingFileFailed,
        ));
    }
    Ok((zip_filename, zip))
}
