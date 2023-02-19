use crate::{
    client::Client,
    db::dbmanager::DatabaseManager,
    errors::{
        error_res::{ERR_ALREADYREGISTRED, ERR_NEEDMOREPARAMS},
        MessageError,
    },
    logger::Logger,
    message::Message,
    parser::{self, command::Command},
    server::Server,
    threads::signals::Signal,
};
use std::{
    collections::HashMap,
    io::Write,
    sync::{Arc, Mutex},
};
use std::{
    net::TcpStream,
    sync::{mpsc, mpsc::Sender, MutexGuard},
};

use super::password::PasswordMessage;

/// This struct models an operator message in our server.  
/// `command`: a command representing the action to be performed.  
/// `username`: the username to be registred.  
/// `hostname`: the hostname in wich the client wants to connect.  
/// `servername`: the server in which the clients wants to run the program.
/// `realname`: the real name of the user.
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct UserMessage {
    pub command: Command,
    pub username: String,
    pub hostname: String,
    pub servername: String,
    pub realname: String,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for User Message.  
impl Message for UserMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &[String],
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 4;
        params.len() != params_needed
    }
}

pub type ClientInfo = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

impl UserMessage {
    /// This function is in charge of registring the user.  
    pub fn save_registration_data(
        client_info: ClientInfo,
        extra_data: String,
        registered_clients: &Arc<Mutex<HashMap<String, Client>>>,
        msg_data: &UserMessage,
        server: &MutexGuard<Server>,
        socket: &TcpStream,
        logger: &mut Logger,
    ) -> Option<String> {
        let (nickname, hostname, username, realname, password) = client_info;
        let extra_data_splitted = extra_data.split(',').collect::<Vec<&str>>();
        let nick_to_write = if msg_data.is_broadcast {
            Self::attribute_to_write(msg_data.broadcast_sender.as_ref())
        } else {
            Self::attribute_to_write(nickname.as_ref())
        };
        let host_to_write = Self::attribute_to_write(hostname.as_ref());
        let user_to_write = Self::attribute_to_write(username.as_ref());
        let realname_to_write = Self::attribute_to_write(realname.as_ref());
        let pass_to_write = Self::attribute_to_write(password.as_ref());
        let server_to_write = extra_data_splitted[0].to_string();
        let is_registered_to_write = extra_data_splitted[1].to_string();
        let is_operator_to_write = extra_data_splitted[2].replace('\n', "");

        println!("USER INFO: {:?}", pass_to_write);

        let mut data_to_write = Self::registration_data_to_write(
            nick_to_write.clone(),
            host_to_write.clone(),
            user_to_write.clone(),
            realname_to_write.clone(),
            pass_to_write.clone(),
        );

        data_to_write += &extra_data;

        let mut client_socket = None;
        if let Ok(stream) = socket.try_clone() {
            client_socket = Some(stream);
        }
        if client_socket.is_none() {
            // TODO: Add error
            println!("Error cloning socket, cannot register client");
            return None;
        }

        let mut registered_clients = registered_clients.lock().unwrap();

        let new_client = Client {
            nickname: Some(nick_to_write.clone()),
            hostname: Some(host_to_write),
            username: Some(user_to_write),
            realname: Some(realname_to_write),
            password: Some(pass_to_write.clone()),
            server: Some(server_to_write),
            is_registered: Some(is_registered_to_write == "true"),
            is_operator: Some(is_operator_to_write == "true"),
            is_away: false,
            away_msg: None,
            is_invisible: Some(false),
            is_server_notice_receiver: Some(false),
            socket: client_socket,
        };
        let nickname = new_client.nickname.to_owned();
        Self::broadcast_registration(msg_data, server, &nickname.clone().unwrap());
        let pass_msg_data: PasswordMessage = PasswordMessage {
            command: Command::Pass,
            password: pass_to_write.clone(),
            is_broadcast: true,
            broadcast_sender: Some(nick_to_write.clone()),
            params: [pass_to_write].to_vec(),
        };
        if msg_data.servername == server.address {
            Self::broadcast_pass(&pass_msg_data, server, &nickname.unwrap(), logger);
        }
        registered_clients.insert(nick_to_write, new_client);
        Some(data_to_write)
    }

    pub fn register_client_to_db(db: Option<&DatabaseManager>, data_to_write: Option<String>) {
        if let Some(db) = db {
            if let Ok(sender) = db.sender.lock() {
                println!("DATA TO WRITE AT ROOT: {:?}", data_to_write);
                if let Some(data) = data_to_write {
                    if let Err(err) = sender.send(Signal::DataToWrite(data)) {
                        eprintln!("Error sending data to dbmanager: {err:?}");
                    }
                }
            }
        }
    }

    fn broadcast_registration(
        msg_data: &UserMessage,
        server: &MutexGuard<Server>,
        client_nick: &str,
    ) {
        if !msg_data.is_broadcast || server.is_root {
            let msg = Self::build_message_to_broadcast(msg_data, client_nick);
            Self::send_signal(&server.sender, msg);
        }
    }

    fn broadcast_pass(
        msg_data: &PasswordMessage,
        server: &MutexGuard<Server>,
        client_nick: &str,
        logger: &mut Logger,
    ) {
        if msg_data.is_broadcast || server.is_root {
            let msg = Self::build_pass_to_broadcast(msg_data, client_nick, logger);
            Self::send_signal(&server.sender, msg);
        }
    }

    fn send_signal(sender: &Arc<Mutex<Sender<Signal>>>, msg: (String, String)) {
        if let Ok(sender) = sender.lock() {
            if sender.send(Signal::ServerBroadcast(msg)).is_err() {
                println!("Error while sending broadcast to server at user registration");
            }
        }
    }

    fn build_pass_to_broadcast(
        msg_data: &PasswordMessage,
        client_nick: &str,
        logger: &mut Logger,
    ) -> (String, String) {
        let nick;
        if let Some(sender_nick) = &msg_data.broadcast_sender {
            nick = sender_nick.to_owned();
        } else {
            nick = client_nick.to_owned();
        }
        let msg = format!(
            ":{} {} {}",
            nick,
            msg_data.command,
            msg_data.params.join(" ")
        );
        logger.info_log(&format!("Mensaje a broadcastear: {}", msg));
        (nick, msg)
    }

    fn build_message_to_broadcast(msg_data: &UserMessage, client_nick: &str) -> (String, String) {
        let nick;
        if let Some(sender_nick) = &msg_data.broadcast_sender {
            nick = sender_nick.to_owned();
        } else {
            nick = client_nick.to_owned();
        }
        let msg = format!(
            ":{} {} {}",
            nick,
            msg_data.command,
            msg_data.params.join(" ")
        );
        println!("Mensaje a broadcastear: {}", msg);
        (nick, msg)
    }

    pub fn save_extra_info_data(
        is_registred: Option<bool>,
        is_operator: Option<bool>,
        server: Option<String>,
    ) -> String {
        let server_to_write = Self::attribute_to_write(server.as_ref());
        let is_registred_to_write = Self::bool_attribute_to_write(is_registred);
        let is_oper_to_write = Self::bool_attribute_to_write(is_operator);

        let data_to_write = format!(
            "{},{},{}\n",
            server_to_write, is_registred_to_write, is_oper_to_write
        );
        data_to_write
    }

    /// This function returns a boolean indicating if the user is registred.  
    pub fn is_registered_user(nick: String, db_sender: &MutexGuard<Sender<Signal>>) -> bool {
        let (sender, receiver) = mpsc::channel();
        if let Err(_err) = db_sender.send(Signal::IsRegisteredUser(nick, sender)) {}
        if let Ok(is_registered) = receiver.recv() {
            return is_registered;
        }
        false
    }

    /// This function returns a number indicating the amount of users registred in the db.
    pub fn amount_of_registered_users(db_sender: &MutexGuard<Sender<Signal>>) -> i32 {
        let (sender, receiver) = mpsc::channel();
        if let Err(_err) = db_sender.send(Signal::AmountOfRecords(sender)) {}
        if let Ok(amount_records) = receiver.recv() {
            return amount_records;
        }
        -1
    }

    /// This function is in charge of processing the User Message.
    pub fn execute_usermsg(
        logger: &mut Logger,
        data: &UserMessage,
        is_registered: Option<bool>,
        db: Option<&DatabaseManager>,
        registered_clients: &Arc<Mutex<HashMap<String, Client>>>,
    ) -> Result<Option<bool>, String> {
        let mut is_operator = Some(false);
        if !Self::valid_params(data) {
            logger.error_log(ERR_NEEDMOREPARAMS);
            return Err(MessageError::ErrNeedmoreparams.to_string());
        }

        if Self::handle_already_registred(is_registered) {
            logger.error_log(ERR_ALREADYREGISTRED);
            return Err(MessageError::ErrAlreadyregistred.to_string());
        }

        // The line below will set as oper user to the first registered user.
        if let Some(db) = db {
            println!("Entra en la db");
            if let Ok(sender) = db.sender.lock() {
                if Self::amount_of_registered_users(&sender) == 1 {
                    is_operator = Some(true);
                    logger.info_log("New user set as operator");
                } else {
                    Self::log_no_oper_priv_given(logger);
                }
            }
        }

        let registered_clients = registered_clients.lock().unwrap();

        if registered_clients.is_empty() {
            is_operator = Some(true);
            logger.info_log("New user set as operator");
        } else {
            Self::log_no_oper_priv_given(logger);
        }

        println!("OPERMODE: {:?}", is_operator);
        Ok(is_operator)
    }

    fn handle_already_registred(is_registred: Option<bool>) -> bool {
        is_registred.unwrap()
    }

    fn valid_params(data: &UserMessage) -> bool {
        !UserMessage::validate_params_amount(data.params.to_owned())
    }

    fn registration_data_to_write(
        nick_to_write: String,
        host_to_write: String,
        user_to_write: String,
        realname_to_write: String,
        pass_to_write: String,
    ) -> String {
        let data_to_write = format!(
            "{},{},{},{},{},",
            nick_to_write, host_to_write, user_to_write, realname_to_write, pass_to_write
        );
        data_to_write
    }

    fn bool_attribute_to_write(is_true: Option<bool>) -> String {
        if let Some(att) = is_true {
            match att {
                true => "true".to_string(),
                false => "false".to_string(),
            }
        } else {
            "false".to_string()
        }
    }

    fn attribute_to_write(attribute: Option<&String>) -> String {
        if let Some(att) = attribute {
            return att.to_string();
        };
        "".to_string()
    }

    fn log_no_oper_priv_given(logger: &mut Logger) {
        logger.info_log("Logged INFO for user input");
    }
}
#[cfg(test)]
mod user_tests {
    use crate::parser::command;

    use super::UserMessage;

    #[test]
    fn test_valid_amount_of_params() {
        let user_data: UserMessage = UserMessage {
            command: command::Command::User,
            username: "mickey_mouse".to_string(),
            hostname: "127.0.0.1".to_string(),
            servername: "server01".to_string(),
            realname: "john_doe".to_string(),
            params: vec![
                "mickey_mouse".to_string(),
                "127.0.0.1".to_string(),
                "server01".to_string(),
                "john_doe".to_string(),
            ],
            is_broadcast: false,
            broadcast_sender: None,
        };

        let are_params_valid = UserMessage::valid_params(&user_data);

        assert!(are_params_valid)
    }

    #[test]
    fn test_user_already_registred() {
        UserMessage::handle_already_registred(Some(false));

        assert!(!UserMessage::handle_already_registred(Some(false)))
    }
}
