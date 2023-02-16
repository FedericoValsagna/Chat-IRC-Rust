use crate::client::Client;
use crate::threads::signals::Signal;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::TcpStream;
use std::sync::Mutex;
use std::sync::{mpsc, Arc};
use std::thread;

use crate::utils::constants::{HEADERS, CRLF};

/// Entity in charge of managing requests to the database
/// `write_thread`: thread dedicated to writing to the database
/// `file_name`: name of the file to write to (WIP, maybe we need more than one file?)
/// `alive`: signal used to stop or start the `write_thread`
pub struct DatabaseManager {
    write_thread: Option<thread::JoinHandle<()>>,
    pub sender: Arc<Mutex<mpsc::Sender<Signal>>>,
    receiver: Arc<Mutex<mpsc::Receiver<Signal>>>,
}

impl Default for DatabaseManager {
    fn default() -> Self {
        Self::new()
    }
}

impl DatabaseManager {
    /// Create new instance of a Databasemanager
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            write_thread: None,
            sender: Arc::new(Mutex::new(sender)),
            receiver: Arc::new(Mutex::new(receiver)),
        }
    }

    /// Spawns a new thread and writes the data to a file
    /// while the thread is still running
    pub fn start_write(&mut self) {
        let receiver = Arc::clone(&self.receiver);
        self.write_thread = Some(thread::spawn(move || loop {
            if let Ok(receiver) = receiver.lock() {
                match receiver.recv() {
                    Ok(Signal::DataToWrite(data)) => {
                        match File::options().create_new(true).append(true).open("users") {
                            Ok(file) => {
                                let mut file = file;
                                let mut headers = HEADERS.to_string();
                                headers = headers + &data.to_string();
                                if let Err(error) = file.write_all(headers.as_bytes()) {
                                    println!("Error while writing to database: {:?}", error);
                                    break;
                                }
                            }
                            Err(e) => {
                                if e.kind() == ErrorKind::AlreadyExists {
                                    match File::options().append(true).open("users") {
                                        Ok(file) => {
                                            let mut file = file;
                                            if let Err(error) = file.write_all(data.as_bytes()) {
                                                println!(
                                                    "Error while writing to database: {:?}",
                                                    error
                                                );
                                                break;
                                            }
                                        }
                                        Err(error) => {
                                            println!(
                                                "Error while opening file to write: {:?}",
                                                error
                                            );
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Ok(Signal::GetAllClients(sender)) => {
                        match File::options().create_new(true).append(true).open("users") {
                            Ok(file) => {
                                let mut file = file;
                                let headers = HEADERS.to_string();

                                // Tal vez se tenga q enviar algo q dice que no hay nada q enviar

                                if let Err(error) = file.write_all(headers.as_bytes()) {
                                    println!("Error while reading database: {:?}", error);
                                    break;
                                }
                            }
                            Err(e) => {
                                if e.kind() == ErrorKind::AlreadyExists {
                                    match File::open("users") {
                                        Ok(file) => {
                                            let reader = BufReader::new(file);
                                            let mut registered_clients_map =
                                                HashMap::<String, Client>::new();
                                            for line in reader.lines().skip(1).flatten() {
                                                let client_parameters =
                                                    line.split(',').collect::<Vec<&str>>();
                                                if client_parameters.len() != 8 {
                                                    continue;
                                                }
                                                let registered_client = Client {
                                                    nickname: Some(
                                                        client_parameters[0].to_string(),
                                                    ),
                                                    hostname: Some(
                                                        client_parameters[1].to_string(),
                                                    ),
                                                    username: Some(
                                                        client_parameters[2].to_string(),
                                                    ),
                                                    realname: Some(
                                                        client_parameters[3].to_string(),
                                                    ),
                                                    password: Some(
                                                        client_parameters[4].to_string(),
                                                    ),
                                                    server: Some(client_parameters[5].to_string()),
                                                    is_registered: Some(
                                                        client_parameters[6] == "true",
                                                    ),
                                                    is_operator: Some(
                                                        client_parameters[7] == "true",
                                                    ),
                                                    is_away: false,
                                                    away_msg: None,
                                                    is_invisible: None,
                                                    is_server_notice_receiver: None,
                                                    socket: None,
                                                };
                                                let nickname =
                                                    registered_client.nickname.to_owned();
                                                registered_clients_map
                                                    .insert(nickname.unwrap(), registered_client);
                                            }
                                            if sender.send(registered_clients_map).is_err() {
                                                println!("Error while creating hashmap of registered clients");
                                            }
                                        }
                                        Err(error) => {
                                            println!(
                                                "Error while opening file to read: {:?}",
                                                error
                                            );
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Ok(Signal::IsRegisteredUser(nick, sender)) => {
                        let is_regstered = Self::client_is_registered(nick);
                        if let Err(err) = sender.send(is_regstered) {
                            println!("Error when sending result from db {:?}", err);
                        }
                    }
                    Ok(Signal::AmountOfRecords(sender)) => {
                        let amount_of_records = Self::amount_of_registries();
                        if let Err(err) = sender.send(amount_of_records) {
                            println!("Error when sending result from db {:?}", err);
                        }
                    }
                    Ok(Signal::GetClientData(data)) => {
                        let clients = Self::get_clients_from(data.0);
                        if let Err(err) = data.1.send(clients) {
                            println!("Error when sending result from db query {:?}", err);
                        }
                    }
                    Ok(Signal::WritePassword(nick, password, connected_servers)) => {
                        let mut modified_rows: Vec<String> = Vec::new();
                        let mut client_register: Vec<&str> = vec![];
                        match File::options()
                            .create(true)
                            .write(true)
                            .append(true)
                            .read(true)
                            .open("users")
                        {
                            Ok(file) => {
                                client_register = update_file_rows(file, nick, password, &mut modified_rows);
                            }
                            Err(error) => {
                                println!(
                                    "File did not exist before password broadcast!: {}",
                                    error
                                );

                            }
                        }
                        write_updated_rows(modified_rows);


                        let mut client_db_info_msg = format!(
                            "CLIINFODB {} {} {} {} {} {} {} {}",
                            client_register[0],
                            client_register[1],
                            client_register[2],
                            client_register[3],
                            client_register[4],
                            client_register[5],
                            client_register[6],
                            client_register[7]
                        );

                        println!("CLIINFODB: {}", client_db_info_msg);

                        let servers = match connected_servers.lock() {
                            Ok(servers) => servers,
                            Err(error) => return println!("Lock has failed with error: {}", error),
                        };

                        println!("Sali del lock");

                        if let Some(servers) = servers.as_ref() {
                            println!("Entre al FOR de la db");
                            for (_, server) in servers {
                                println!("PRE DB WRITE TO");
                                Self::write_to(&server.address, &mut client_db_info_msg);
                                println!("POST DB WRITE TO");
                            }
                        }
                    }
                    Ok(Signal::Terminate) => {
                        break;
                    }
                    Err(e) => {
                        println!("Error while writing to the database: {:?}", e);
                        break;
                    }
                    _ => {
                        println!("Can't write data to database");
                    }
                }
            }
        }));
    }

    /// Send Terminate signal to stop the loop inside the thread
    /// then shutsdown the thread.
    pub fn stop(&mut self) {
        if let Ok(sender) = self.sender.lock() {
            if let Err(error) = sender.send(Signal::Terminate) {
                println!(
                    "Error while sending terminate signal to db manager: {:?}",
                    error
                );
            }
        }
        if let Some(thread) = self.write_thread.take() {
            if let Err(error) = thread.join() {
                println!("Error while stopping db manager: {:?}", error);
            }
        }
    }

    pub fn client_is_registered(nick: String) -> bool {
        let file = match File::open("users") {
            Ok(file) => file,
            Err(_) => {
                return false;
            }
        };

        let reader: BufReader<File> = BufReader::new(file);

        for line in reader.lines() {
            let l = line.unwrap();
            if l.contains(&nick) {
                return true;
            }
        }

        false
    }

    /// Writes a message to a given address. Used for broadcasting messages and
    /// a way for child servers to comunicate to root server.
    /// TODO: See if we can re use previous implementation
    pub fn write_to(address: &str, data: &mut String) {
        let socket = TcpStream::connect(address);
        if let Ok(mut stream) = socket {
            data.push_str(CRLF);
            if let Err(error) = stream.write_all(data.as_bytes()) {
                eprintln!("Error sending message to root: {error:?}");
            }
        }
    }

    pub fn amount_of_registries() -> i32 {
        let file = match File::open("users") {
            Ok(file) => file,
            Err(_) => {
                return 1; // cuando llego aca es porque el archivo todavia no estaba creado
            }
        };

        let reader: BufReader<File> = BufReader::new(file);
        let mut lines_count = 0;

        for _line in reader.lines() {
            lines_count += 1;
        }

        lines_count
    }

    fn get_clients_from(query: Vec<String>) -> Vec<Client> {
        let file = match File::open("users") {
            Ok(file) => file,
            Err(_) => {
                return vec![];
            }
        };
        let mut reader: BufReader<File> = BufReader::new(file);
        let mut res = vec![];
        let mut line = String::new();
        let headers = HEADERS.to_string();
        while let Ok(is_eof) = reader.read_line(&mut line) {
            let v_line: Vec<&str> = line.split('\n').collect();
            if headers == v_line[0] {
                continue;
            }
            if is_eof == 0 {
                break;
            }
            line.pop();
            let data: Vec<&str> = line.split(',').collect();
            let nick = data[0];
            let user = data[2];
            let registry: bool = match data[6] {
                "true" => true,
                "false" => false,
                _ => false,
            };
            let oper: bool = match data[7] {
                "true" => true,
                "false" => false,
                _ => false,
            };
            if query.iter().any(|query_nick| query_nick == nick)
                || query.iter().any(|query_user| query_user == user)
            {
                res.push(Client {
                    nickname: Some(data[0].to_string()),
                    hostname: Some(data[1].to_string()),
                    username: Some(data[2].to_string()),
                    realname: Some(data[3].to_string()),
                    password: Some(data[4].to_string()),
                    server: Some(data[5].to_string()),
                    is_registered: Some(registry),
                    is_operator: Some(oper),
                    is_away: false,
                    away_msg: None,
                    is_invisible: None,
                    is_server_notice_receiver: None,
                    socket: None,
                });
            }
            line = String::new();
        }
        res
    }
}

fn write_updated_rows(modified_rows: Vec<String>)  {
    // Open the file for writing, truncating the contents
    let mut file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open("users")
        .expect("Could not open file for writing");

    // Join the modified rows into a single string with newline characters between each line
    let new_file_content = modified_rows.join("\n");

    if let Err(err) = file.write_all(new_file_content.as_bytes()) {
        println!(
            "Error while attempting to save new file contents in db: {}",
            err
        );
    }
}

fn update_file_rows(file: File, nick: String, password: String, modified_rows: &mut Vec<String>) -> Vec<&str> {
    let reader: BufReader<File> =
        BufReader::new(file.try_clone().unwrap());
    let mut client_register: Vec<&str> = vec![]; 
    for line in reader.lines() {
        let current_line = line.unwrap();
        if current_line.contains(&nick) {
            client_register = current_line.split(",").collect();
            client_register[4] = &password;
            let updated_row = client_register.join(",") + "\n";
            modified_rows.push(updated_row.to_string());
        } else {
            modified_rows.push(current_line.to_string());
        }
    }
    client_register
}
