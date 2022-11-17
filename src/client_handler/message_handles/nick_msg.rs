use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::message::connection::nick::NickMessage;
use crate::message::Message;

pub fn handle_nickmsg(clients: &ClientMap, handler: &mut ClientHandler, data: NickMessage) -> bool {
    if NickMessage::validate_params_amount(data.params.to_owned()) {
        let error = ClientHandler::response_from("ERR_NONICKNAMEGIVEN");
        println!("{}", error);
        ClientHandler::send_response(handler, error);
        return false;
    };

    if let Some(_pass) = &handler.client_connection.password {
        let nick = data.nickname;
        handler.client_connection.nickname = Some(nick);
        println!(
            "Nuevo nick seteado: {:?}",
            &handler.client_connection.nickname
        );
        let handle_nick = handler.client_connection.nickname.to_owned();
        if let Some(nick) = handle_nick {
            let socket = handler.stream.try_clone().unwrap();
            let mut clients = clients.lock().unwrap();
            clients.insert(nick, socket);
        }
        true
    } else {
        let error = ClientHandler::response_from("ERR_PASSNEEDEDFIRST");
        println!("{}", error);
        ClientHandler::send_response(handler, error);
        false
    }
}
