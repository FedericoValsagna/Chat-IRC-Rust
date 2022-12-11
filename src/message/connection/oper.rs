use crate::client_handler::handler_client::ClientHandler;
use crate::errors::error_res::{ERR_NEEDMOREPARAMS, ERR_NOOPERHOST, ERR_PASSWDMISMATCH};
use crate::logger::Logger;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::threads::signals::Signal;
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{mpsc, MutexGuard};

/// This struct models an operator message in our server.  
/// `command`: a command representing the action to be performed.  
/// `user`: the user to be provided operator priviligies.  
/// `password`: the password of the sender.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct OperatorMessage {
    pub command: Command,
    pub user: String,
    pub password: String,
    pub params: Vec<String>,
}

/// This is the common trait for Operator Message.  
impl Message for OperatorMessage {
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
        let params_needed = 2;
        params.len() != params_needed
    }
}

impl OperatorMessage {
    /// This function is in charge of processing the operator message with returning a response.  
    pub fn handle_opermsg(
        logger: &mut Logger,
        data: OperatorMessage,
        is_operator: Option<bool>,
        password: Option<String>,
        db_sender: MutexGuard<Sender<Signal>>,
    ) -> Result<Option<bool>, String> {
        if !Self::valid_params(&data) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            Self::log_need_more_params(logger, &error);
            return Err(error);
        }
        println!("Soy: {:?} y le quiero dar oper al user: {}", is_operator, data.user);
        if let Some(false) = is_operator {
            let error = ClientHandler::response_from(ERR_NOOPERHOST);
            Self::log_no_oper_host(logger, &error);
            return Err(error);
        }
        let user = data.user;
        let own_pass = data.password;

        if Some(own_pass) != password {
            let error = ClientHandler::response_from(ERR_PASSWDMISMATCH);
            Self::log_pass_mismatch(logger, &error);
            Err(error)
        } else {
            let (sender, receiver) = mpsc::channel();
            let v = vec![user];
            if let Err(err) = db_sender.send(Signal::GetClientData((v, sender))) {
                println!("Error when requesting data from database {:?}", err);
            }
            if let Ok(mut result) = receiver.recv() {
                println!("EL RESULT ES: {:?}", result);
                if !result.is_empty() {
                    result[0].is_operator = Some(true);
                    Self::log_saved_oper(logger);
                    return Ok(Some(true));
                }
            }
            Ok(Some(false))
        }
    }

    fn valid_params(data: &OperatorMessage) -> bool {
        !OperatorMessage::validate_params_amount(data.params.to_owned())
    }

    fn log_saved_oper(logger: &mut Logger) {
        logger.info_log("Logged INFO for operator input".to_string());
    }

    fn log_pass_mismatch(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} in pasword input", ERR_PASSWDMISMATCH),
        );
    }

    fn log_no_oper_host(logger: &mut Logger, error: &str) {
        logger.error_log(error, format!("Logged {} in pasword input", ERR_NOOPERHOST));
    }

    fn log_need_more_params(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} in pasword input", ERR_NEEDMOREPARAMS),
        );
    }
}
#[cfg(test)]
mod password_tests {
    use crate::parser::command;

    use super::OperatorMessage;

    #[test]
    fn test_valid_amount_of_params() {
        let oper_data: OperatorMessage = OperatorMessage {
            command: command::Command::Oper,
            user: "mickey_mouse".to_string(),
            password: "secret_pass".to_string(),
            params: vec!["mickey_mouse".to_string(), "secret_pass".to_string()],
        };

        let are_params_valid = OperatorMessage::valid_params(&oper_data);

        assert!(are_params_valid)
    }

    #[test]
    fn test_invalid_amount_of_params() {
        let oper_data: OperatorMessage = OperatorMessage {
            command: command::Command::Oper,
            user: "mickey_mouse".to_string(),
            password: "secret_pass".to_string(),
            params: vec!["mickey_mouse".to_string()],
        };

        let are_params_valid = OperatorMessage::valid_params(&oper_data);

        assert!(!are_params_valid)
    }
}
