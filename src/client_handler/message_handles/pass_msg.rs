use crate::client_handler::handler_client::ClientHandler;
use crate::message::connection::password::PasswordMessage;
use crate::message::Message;

pub fn handle_passmsg(handler: &mut ClientHandler, data: PasswordMessage) -> Option<String> {
    if PasswordMessage::validate_params_amount(data.params.to_owned()) {
        let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
        println!("{}", error);
        ClientHandler::send_response(handler, error);
        return None;
    };

    if let Some(true) = handler.client_connection.is_registered {
        let error = ClientHandler::response_from("ERR_ALREADYREGISTRED");
        println!("{}", error);
        ClientHandler::send_response(handler, error);
        return None;
    };

    Some(data.password)
}
