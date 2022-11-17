use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::message::communication::notice_msg::NoticeMessage;

pub fn handle_noticemsg(clients: &ClientMap, handler: &ClientHandler, data: NoticeMessage) {
    let clients = clients.lock().unwrap();
    NoticeMessage::send_message(
        &handler.client_connection.nickname,
        data.recievers,
        data.text,
        &clients,
    );
}
