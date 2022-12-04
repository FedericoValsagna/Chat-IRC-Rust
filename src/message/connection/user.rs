use crate::{
    client_handler::handler_client::ClientHandler,
    message::Message,
    parser::{self, command::Command},
    threads::signals::Signal,
    utils::constants::{ERR_ALREADYREGISTRED, ERR_NEEDMOREPARAMS},
};
use std::io::Write;
use std::sync::{mpsc, mpsc::Sender, MutexGuard};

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

impl UserMessage {
    /// This function is in charge of registring the user.  
    pub fn save_user(handler: &mut ClientHandler) {
        let mut nick_to_write = "";
        let mut host_to_write = "";
        let mut user_to_write = "";
        let mut realname_to_write = "";
        let mut server_to_write = "";
        let mut pass_to_write = "";
        let mut is_registred_to_write = "";
        let mut is_oper_to_write = "";

        if let Some(nick) = &handler.client_connection.nickname {
            nick_to_write = nick;
        };
        if let Some(pass) = &handler.client_connection.password {
            pass_to_write = pass;
        };
        if let Some(name) = &handler.client_connection.username {
            user_to_write = name;
        };
        if let Some(name) = &handler.client_connection.realname {
            realname_to_write = name;
        };
        if let Some(name) = &handler.client_connection.hostname {
            host_to_write = name;
        };
        if let Some(name) = &handler.client_connection.server {
            server_to_write = name;
        };
        if let Some(name) = &handler.client_connection.is_registered {
            let registry: &str = match name {
                true => "true",
                false => "false",
            };
            is_registred_to_write = registry;
        };
        if let Some(name) = &handler.client_connection.is_operator {
            let oper: &str = match name {
                true => "true",
                false => "false",
            };
            is_oper_to_write = oper;
        };
        let data_to_write = format!(
            "{},{},{},{},{},{},{},{}\n",
            nick_to_write,
            host_to_write,
            user_to_write,
            realname_to_write,
            server_to_write,
            pass_to_write,
            is_registred_to_write,
            is_oper_to_write
        );
        if let Ok(sender) = handler.db.sender.lock() {
            if let Err(err) = sender.send(Signal::DataToWrite(data_to_write)) {
                eprintln!("Error sending data to dbmanager: {err:?}");
            }
        }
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
    pub fn handle_usermsg(handler: &mut ClientHandler, data: UserMessage) -> bool {
        if !Self::valid_params(&data) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            handler.logger.error_log(
                &error,
                format!("Logged {} in pasword input", ERR_NEEDMOREPARAMS),
            );
            handler.send_response(error);
            return false;
        }

        if Self::handle_already_registred(handler.client_connection.is_registered) {
            let error = ClientHandler::response_from(ERR_ALREADYREGISTRED);
            handler.logger.error_log(
                &error,
                format!("Logged {} in pasword input", ERR_ALREADYREGISTRED),
            );
            handler.send_response(error);
            return false;
        }

        // The line below will set as oper user to the first registered user.
        if let Ok(sender) = handler.db.sender.lock() {
            if Self::amount_of_registered_users(&sender) == 1 {
                handler.client_connection.is_operator = Some(true);
                handler
                    .logger
                    .info_log("New user set as operator".to_string());
            } else {
                handler.logger.error_log(
                    "Error when requesting data from database",
                    "Logged ERROR for user input".to_string(),
                );
                return false;
            }
        }

        handler.client_connection.username = Some(data.username);
        handler.client_connection.hostname = Some(data.hostname);
        handler.client_connection.realname = Some(data.realname);
        handler.client_connection.server = Some(data.servername);
        handler.client_connection.is_registered = Some(true);

        UserMessage::save_user(handler);

        handler
            .logger
            .info_log("Logged INFO for user input".to_string());
        true
    }

    fn handle_already_registred(is_registred: Option<bool>) -> bool {
        is_registred.unwrap()
    }

    fn valid_params(data: &UserMessage) -> bool {
        !UserMessage::validate_params_amount(data.params.to_owned())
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
