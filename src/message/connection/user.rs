use crate::{
    client_handler::handler_client::ClientHandler,
    message::Message,
    parser::{self, command::Command},
    threads::signals::Signal,
};
use std::io::Write;
use std::sync::{mpsc, mpsc::Sender, MutexGuard};

#[derive(PartialEq, Eq, Debug)]
pub struct UserMessage {
    pub command: Command,
    pub username: String,
    pub hostname: String,
    pub servername: String,
    pub realname: String,
    pub params: Vec<String>,
}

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
    pub fn save_user(handler: &mut ClientHandler) {
        let mut nick_to_write = "";
        let mut pass_to_write = "";
        let mut name_to_write = "";
        if let Some(nick) = &handler.client_connection.nickname {
            nick_to_write = nick;
        };
        if let Some(pass) = &handler.client_connection.password {
            pass_to_write = pass;
        };
        if let Some(name) = &handler.client_connection.realname {
            name_to_write = name;
        };
        let data_to_write = format!("{},{},{}\n", nick_to_write, pass_to_write, name_to_write);
        if let Ok(sender) = handler.db.sender.lock() {
            if let Err(err) = sender.send(Signal::DataToWrite(data_to_write)) {
                eprintln!("Error sending data to dbmanager: {err:?}");
            }

            // The line below will set as oper user to the first registered user.
            let nick = handler.client_connection.nickname.as_ref().unwrap();
            if Self::is_registered_user(nick.to_string(), &sender)
                && Self::amount_of_registered_users(&sender) == 1
            {
                handler.client_connection.is_operator = Some(true);
                handler
                    .logger
                    .info_log("New user set as operator".to_string());
            } else {
                handler.logger.error_log(
                    "Error when requesting data from database",
                    "Logged ERROR for user input".to_string(),
                );
            }
        }
    }

    pub fn is_registered_user(nick: String, db_sender: &MutexGuard<Sender<Signal>>) -> bool {
        let (sender, receiver) = mpsc::channel();
        if let Err(_err) = db_sender.send(Signal::IsRegisteredUser(nick, sender)) {}
        if let Ok(is_registered) = receiver.recv() {
            return is_registered;
        }
        false
    }

    pub fn amount_of_registered_users(db_sender: &MutexGuard<Sender<Signal>>) -> i32 {
        let (sender, receiver) = mpsc::channel();
        if let Err(_err) = db_sender.send(Signal::AmountOfRecords(sender)) {}
        if let Ok(amount_records) = receiver.recv() {
            return amount_records;
        }
        -1
    }

    pub fn handle_usermsg(handler: &mut ClientHandler, data: UserMessage) -> bool {
        if let Some(true) = handler.client_connection.is_registered {
            let error = ClientHandler::response_from("ERR_ALREADYREGISTRED");
            handler
                .logger
                .error_log(&error, "Logged ERROR for user input".to_string());
            handler.send_response(error);
            return false;
        }
        if UserMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            handler
                .logger
                .error_log(&error, "Logged ERROR for user input".to_string());
            handler.send_response(error);
            return false;
        }
        handler.client_connection.username = Some(data.username);
        handler.client_connection.hostname = Some(data.hostname);
        handler.client_connection.realname = Some(data.realname);
        handler.client_connection.server = Some(data.servername);
        UserMessage::save_user(handler);
        handler.client_connection.is_registered = Some(true);
        handler
            .logger
            .info_log("Logged INFO for user input".to_string());
        true
    }
}
