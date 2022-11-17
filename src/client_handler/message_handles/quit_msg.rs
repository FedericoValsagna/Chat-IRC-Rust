use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::message::connection::quit::QuitMessage;

pub fn handle_quitmsg(clients: &ClientMap, handler: &mut ClientHandler, data: QuitMessage) {
    let mut clients = clients.lock().unwrap();
    QuitMessage::send_message(&handler.client_connection.nickname, data.quit, &clients);
    println!("User has disconnected :(");
    handler.kill_connection(&mut clients);
}
