use crate::client_handler::handler_client::ClientHandler;
use crate::message::connection::oper::OperatorMessage;
use crate::message::Message;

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
