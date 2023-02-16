use crate::{client::Client, server::Server};
use std::{collections::{HashMap, hash_map::RandomState}, sync::{mpsc::Sender, Arc, Mutex}};

/// Different signals to send to threads. DataToWrite signal
/// is for sending data to the dbmanager to persist in our file
pub enum Signal {
    DataToWrite(String),
    GetAllClients(Sender<HashMap<String, Client>>),
    DataToLog(String),
    IsRegisteredUser(String, Sender<bool>),
    AmountOfRecords(Sender<i32>),
    GetClientData((Vec<String>, Sender<Vec<Client>>)),
    Terminate,
    ServerSignal(String),
    ServerQuitSignal(String),
    ServerBroadcast((String, String)),
    ClientInfo(Client),
    WritePassword(String, String, Arc<Mutex<Option<HashMap<String, Server, RandomState>>>>),
}
