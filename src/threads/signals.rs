use crate::client::Client;
use std::{collections::HashMap, sync::mpsc::Sender};

/// Different signals to send to threads. DataToWrite signal
/// is for sending data to the dbmanager to persist in our file
pub enum Signal {
    DataToWrite(String),
    GetAllClients(Sender<HashMap<String, Client>>),
    DataToLog(String),
    IsRegisteredUser(String, String, Sender<bool>),
    AmountOfRecords(Sender<i32>),
    GetClientData((Vec<String>, Sender<Vec<Client>>)),
    Terminate,
    ServerSignal(String),
    ServerQuitSignal(String),
    ServerBroadcast((String, String)),
    ClientInfo(Client),
    WritePassword(String, String),
}
