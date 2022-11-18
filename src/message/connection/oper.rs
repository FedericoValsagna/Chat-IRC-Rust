use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser::command::Command;
use crate::parser::parser_file;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct OperatorMessage {
    pub command: Command,
    pub user: String,
    pub password: String,
    pub params: Vec<String>,
}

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
        let message = parser_file::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}

impl OperatorMessage {
    pub fn handle_opermsg(handler: &mut ClientHandler, data: OperatorMessage) {
        if OperatorMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            println!("{}", error);
            handler.send_response(error);
        };
        if let Some(false) = handler.client_connection.is_registered {
            let error = ClientHandler::response_from("ERR_NOOPERHOST");
            println!("{}", error);
            handler.send_response(error);
        }

        let user = data.user;
        let pass = data.password;

        if let Some(u) = handler.client_connection.username.to_owned() {
            println!("usuario ingresado: {} - usuario registrado: {}", user, u);
            if user == u && Some(pass) != handler.client_connection.password {
                let error = ClientHandler::response_from("ERR_PASSWDMISMATCH");
                println!("{}", error);
                handler.send_response(error);
            } else {
                handler.client_connection.is_operator = Some(true);
                let res = ClientHandler::response_from("RPL_YOUREOPER");
                handler.send_response(res);
                println!("Nuevo user como oper seteado");
            }
        } else {
            let error = ClientHandler::response_from("ERR_NOOPERHOST");
            println!("{}", error);
            handler.send_response(error);
        }
    }
}
