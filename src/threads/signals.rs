use crate::client_handler::{client::Client, registered_client::RegisteredClient};
use std::{collections::HashMap, sync::mpsc::Sender};

type Port = String;
type Message = String;

/// Different signals to send to threads. DataToWrite signal
/// is for sending data to the dbmanager to persist in our file
pub enum Signal {
    DataToWrite(String),
    GetAllClients(Sender<HashMap<String, RegisteredClient>>),
    DataToLog(String),
    IsRegisteredUser(String, Sender<bool>),
    AmountOfRecords(Sender<i32>),
    GetClientData((Vec<String>, Sender<Vec<Client>>)),
    Terminate,
    ServerSignal(String),
    ServerQuitSignal(String),
    ServerBroadcast((String, String)),
    ClientInfo(RegisteredClient),
}
