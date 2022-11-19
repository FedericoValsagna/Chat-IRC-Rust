use crate::client_handler::handler_client::Client;
use crate::threads::worker::Job;
use std::sync::mpsc::Sender;

/// Different signals to send to threads. DataToWrite signal
/// is for sending data to the dbmanager to persist in our file
pub enum Signal {
    Job(Job),
    DataToWrite(String),
    IsRegisteredUser(String, Sender<bool>),
    AmountOfRecords(Sender<i32>),
    GetClientData((Vec<String>, Sender<Vec<Client>>)),
    Terminate,
}
