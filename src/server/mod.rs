use std::{io::{Write, Read}, thread::JoinHandle};

/// 
pub struct Server<S: Write + Read> {
    pub socket: S,
    pub main_socket: S,
    pub port: String,
    pub is_online: bool,
    pub thread: Option<JoinHandle<String>>,
}

// impl<S> Drop for Server<S> {
//     
// }
