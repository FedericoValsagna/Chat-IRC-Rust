use crate::client_handler::handler_client::ClientHandler;
use crate::message::connection::user::UserMessage;
use crate::message::Message;

pub fn handle_usermsg(handler: &mut ClientHandler, data: UserMessage) -> bool {
    if let Some(true) = handler.client_connection.is_registered {
        let error = ClientHandler::response_from("ERR_ALREADYREGISTRED");
        println!("{}", error);
        handler.send_response(error);
        return false;
    }
    if UserMessage::validate_params_amount(data.params.to_owned()) {
        let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
        println!("{}", error);
        handler.send_response(error);
        return false;
    }
    handler.client_connection.username = Some(data.username);
    handler.client_connection.hostname = Some(data.hostname);
    handler.client_connection.realname = Some(data.realname);
    handler.client_connection.server = Some(data.servername);
    UserMessage::save_user(handler);
    handler.client_connection.is_registered = Some(true);
    true
}
