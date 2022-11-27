use std::sync::mpsc::Sender;
use crate::client_handler::client::Client;

/// Different signals to send to threads. DataToWrite signal
/// is for sending data to the dbmanager to persist in our file
pub enum Signal {
    DataToWrite(String),
    DataToLog(String),
    IsRegisteredUser(String, Sender<bool>),
    AmountOfRecords(Sender<i32>),
    GetClientData((Vec<String>, Sender<Vec<Client>>)),
    Terminate,
}
