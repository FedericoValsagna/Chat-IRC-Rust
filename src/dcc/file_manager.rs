use super::handler::FILE_CHUNK;
use crate::errors::{DccError, FileError, InternalServerError};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, Write},
    path::PathBuf,
};
use zip::{write::FileOptions, ZipWriter};

/// Recieves the name of the file to compress.
/// Returns the name of the compressed file.
pub fn compress_file(filename: &str) -> Result<String, InternalServerError> {
    let options = FileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let (zip_filename, mut zip) = create_zip_file(filename, &options)?;
    let mut path_buffer = PathBuf::new();
    path_buffer.push(filename);
    if walk_directories(filename, &path_buffer, &mut zip, &options).is_err() {
        return Err(InternalServerError::DccError(
            DccError::ErrCompressingFileFailed,
        ));
    }
    if zip.finish().is_err() {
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
fn create_zip_file(
    filename: &str,
    options: &FileOptions,
) -> Result<(String, ZipWriter<File>), InternalServerError> {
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
    if zip.start_file(filename, *options).is_err() {
        return Err(InternalServerError::DccError(
            DccError::ErrCompressingFileFailed,
        ));
    }
    Ok((zip_filename, zip))
}

fn walk_directories(
    origin_path: &str,
    path: &PathBuf,
    zip: &mut ZipWriter<File>,
    options: &FileOptions,
) -> io::Result<()> {
    let dir_walker = fs::read_dir(&path)?;
    for entry in dir_walker {
        let entry = entry?;
        let abs_path = entry
            .path()
            .into_os_string()
            .into_string()
            .unwrap_or_else(|_| "".to_string());
        let mut rel_path = abs_path.split(origin_path);
        rel_path.next();
        let path_to_compress = rel_path.next().unwrap_or("");
        let metadata = entry.metadata()?;
        if metadata.is_dir() {
            zip.add_directory(path_to_compress, *options)?;
            walk_directories(origin_path, &entry.path(), zip, options)?;
        } else if metadata.is_file() {
            write_file_to_zip(&abs_path, path_to_compress, zip, options)?;
        }
    }
    Ok(())
}

fn write_file_to_zip(file_path: &str, path_to_compress: &str, zip: &mut ZipWriter<File>, options: &FileOptions) -> io::Result<()> {
    let mut buffer = vec![0; FILE_CHUNK];
    let mut file = File::open(file_path)?;
    while let Ok(bytes_read) = file.read(&mut buffer) {
        if bytes_read < 1 {
            break;
        }
        zip.start_file(path_to_compress, *options)?;
        zip.write_all(&buffer[..bytes_read])?;
        buffer = vec![0; FILE_CHUNK];
    }
    Ok(())
}
