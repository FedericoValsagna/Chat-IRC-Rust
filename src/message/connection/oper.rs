use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::utils::constants::{
    ERR_NEEDMOREPARAMS, ERR_NOOPERHOST, ERR_PASSWDMISMATCH, RPL_YOUREOPER,
};
use std::io::Write;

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
    pub fn handle_opermsg(handler: &mut ClientHandler, data: OperatorMessage) {
        if !Self::valid_params(&data) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            handler.logger.error_log(
                &error,
                format!("Logged {} in pasword input", ERR_NEEDMOREPARAMS),
            );
            handler.send_response(error);
        }

        if let Some(false) = handler.client_connection.is_registered {
            let error = ClientHandler::response_from(ERR_NOOPERHOST);
            handler.logger.error_log(
                &error,
                format!("Logged {} in pasword input", ERR_NOOPERHOST),
            );
            handler.send_response(error);
        }
        let user = data.user;
        let pass = data.password;

        if let Some(u) = handler.client_connection.username.to_owned() {
            if user == u && Some(pass) != handler.client_connection.password {
                let error = ClientHandler::response_from(ERR_PASSWDMISMATCH);
                handler.logger.error_log(
                    &error,
                    format!("Logged {} in pasword input", ERR_PASSWDMISMATCH),
                );
                handler.send_response(error);
            } else {
                handler.client_connection.is_operator = Some(true);
                let res = ClientHandler::response_from(RPL_YOUREOPER);
                handler.send_response(res);
                handler
                    .logger
                    .info_log("Logged INFO for operator input".to_string());
            }
        } else {
            let error = ClientHandler::response_from(ERR_NOOPERHOST);
            handler.logger.error_log(
                &error,
                format!("Logged {} in pasword input", ERR_NOOPERHOST),
            );
            handler.send_response(error);
        }
    }

    fn valid_params(data: &OperatorMessage) -> bool {
        !OperatorMessage::validate_params_amount(data.params.to_owned())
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
