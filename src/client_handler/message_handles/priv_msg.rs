use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::message::communication::priv_msg::PrivateMessage;

pub fn handle_privmsg(clients: &ClientMap, handler: &ClientHandler, data: PrivateMessage) {
    let clients = clients.lock().unwrap();
    PrivateMessage::send_message(
        &handler.client_connection.nickname,
        data.recievers,
        data.text,
        &clients,
    );
}
