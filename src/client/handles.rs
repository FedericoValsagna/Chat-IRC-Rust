use super::handler::{ClientHandler, ClientMessageStatus};
use crate::client;
use crate::message::channels::invite::InviteMessage;
use crate::message::channels::join::JoinMessage;
use crate::message::channels::kick::KickMessage;
use crate::message::channels::list::ListMessage;
use crate::message::channels::mode::ModeMessage;
use crate::message::channels::names::NamesMessage;
use crate::message::channels::part::PartMessage;
use crate::message::channels::topic::TopicMessage;
use crate::message::communication::away_msg::AwayMessage;
use crate::message::communication::{notice_msg::NoticeMessage, priv_msg::PrivateMessage};
use crate::message::connection::{
    nick::NickMessage, oper::OperatorMessage, password::PasswordMessage, quit::QuitMessage,
    user::UserMessage,
};
use crate::message::info::nicknames::NicknamesMessage;
use crate::message::info::who::WhoQueryMessage;
use crate::message::info::whois::WhoIsQueryMessage;
use crate::message::server::client_information::ClientInfoMsg;
use crate::message::server::server_msg::ServerMsg;
use crate::message::server::server_quit::ServerQuitMessage;
use crate::utils::constants::{RPL_UMODE, RPL_YOUREOPER};

pub fn handle_away(
    handler: &mut ClientHandler,
    data: AwayMessage,
    clients_data: &ClientMessageStatus,
) {
    let is_away = AwayMessage::handle_awaymsg(
        &data,
        clients_data,
        handler.client.nickname.clone(),
        &handler.server,
    );
    handler.client.is_away = is_away;
}

pub fn handle_kick(handler: &mut ClientHandler, data: KickMessage) {
    KickMessage::handle_kickmsg(
        data,
        &mut handler.logger,
        &handler.client.nickname,
        handler.channels.clone(),
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        &handler.server,
    );
}

pub fn handle_who(handler: &mut ClientHandler, data: WhoQueryMessage) {
    WhoQueryMessage::handle_whomsg(
        &handler.server,
        data,
        &mut handler.logger,
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
    );
}

pub fn handle_quit(handler: &mut ClientHandler, data: QuitMessage) {
    if QuitMessage::handle_quitmsg(
        &data,
        &mut handler.logger,
        handler.client.nickname.clone(),
        &handler.server,
    ) {
        handler.logger.stop();
    }
}

pub fn handle_list(handler: &mut ClientHandler, data: ListMessage) {
    ListMessage::handle_listmsg(
        data,
        &mut handler.logger,
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        handler.channels.clone(),
        handler.client.nickname.clone(),
    );
}

pub fn handle_invite(handler: &mut ClientHandler, data: InviteMessage) {
    InviteMessage::handle_invitemsg(
        data,
        handler.channels.clone(),
        &mut handler.logger,
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        &handler.client.nickname,
        &handler.server,
    );
}

pub fn handle_part(handler: &mut ClientHandler, data: PartMessage) {
    PartMessage::handle_partmsg(
        data,
        handler.channels.clone(),
        &mut handler.logger,
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        &handler.client.nickname,
        &handler.server,
    );
}

pub fn handle_notice(handler: &ClientHandler, data: NoticeMessage) {
    if let Ok(server) = handler.server.lock() {
        NoticeMessage::handle_noticemsg(data, handler.client.nickname.clone(), &server);
    }
}

pub fn handle_nicknames(handler: &mut ClientHandler) {
    if let Ok(server) = handler.server.lock() {
        NicknamesMessage::handle_nicknamesmsg(
            &server.registered_clients,
            &mut handler.logger,
            &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        );
    }
}

pub fn handle_whois(handler: &mut ClientHandler, data: WhoIsQueryMessage) {
    if let Ok(server) = handler.server.lock() {
        WhoIsQueryMessage::handle_whoismsg(
            data,
            &mut handler.logger,
            &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
            server.registered_clients.clone(),
        );
    }
}

pub fn handle_privmsg(
    handler: &mut ClientHandler,
    data: PrivateMessage,
    clients_data: &ClientMessageStatus,
) {
    let nick = if data.is_broadcast {
        data.broadcast_sender.clone()
    } else {
        handler.client.nickname.clone()
    };
    if let Err(error) = PrivateMessage::send_privmsg(
        data,
        clients_data,
        nick,
        handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        handler.channels.clone(),
        &handler.server,
    ) {
        handler.logger.error_log(&error.name, error.message)
    } else {
        handler.logger.info_log("OK_PRIVMSG".to_string());
    }
}

pub fn handle_server_quit(handler: &mut ClientHandler, data: ServerQuitMessage) {
    let server = handler.server.lock().unwrap();
    let registred_clients = server.registered_clients.lock().unwrap();
    let mut is_oper = false;
    let nick = if data.is_broadcast {
        &data.broadcast_sender
    } else {
        &handler.client.nickname
    };
    if let Some(client_nick) = nick {
        if let Some(client) = registred_clients.get(client_nick) {
            is_oper = client.is_operator.is_some();
        }
    }
    if let Err(err) =
        ServerQuitMessage::execute_squit(data, &server.sender, Some(is_oper), server.is_root)
    {
        let res = ClientHandler::response_from(&err.name);
        handler.logger.error_log(&err.name.to_string(), err.message);
        ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res);
    }
}

pub fn handle_mode_msg(handler: &mut ClientHandler, data: ModeMessage) {
    match ModeMessage::execute_modemsg(
        data,
        handler.client.nickname.clone(),
        handler.channels.clone(),
        &handler.server,
    ) {
        Ok(Some((is_invisible, is_server_notice, is_oper))) => {
            handler.client.is_invisible = is_invisible;
            handler.client.is_server_notice_receiver = is_server_notice;
            handler.client.is_operator = is_oper;
            handler.logger.info_log(RPL_UMODE.to_string());
        }
        Ok(None) => {
            handler.logger.info_log(RPL_UMODE.to_string());
        }
        Err(res) => {
            let response = ClientHandler::response_from(&res.name.clone());
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), response);
            handler.logger.error_log(&res.name, res.message);
        }
    }
}

pub fn handle_server_msg(handler: &mut ClientHandler, data: ServerMsg) {
    let server = handler.server.lock().unwrap();
    if let Err(err) =
        ServerMsg::execute_server(&server, &data.name, &data.hop_count, &data.server_port)
    {
        handler.logger.error_log(&err.name.to_string(), err.message);
    }
}

pub fn handle_client_info_msg(handler: &mut ClientHandler, data: ClientInfoMsg) {
    let server = handler.server.lock().unwrap();
    if let Err(err) = ClientInfoMsg::execute_client_information(&server.sender, data) {
        handler.logger.error_log(&err.name.to_string(), err.message);
    } else {
        handler
            .logger
            .info_log("Client information succesfully loaded".to_string());
    }
}

pub fn handle_topic_msg(handler: &mut ClientHandler, data: TopicMessage) {
    match TopicMessage::execute_topicmsg(
        data,
        handler.client.nickname.clone(),
        handler.channels.clone(),
        &handler.server,
    ) {
        Err(error) => {
            let res_msg = ClientHandler::response_from(&error.name);
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res_msg);
            handler.logger.error_log(&error.name, error.message);
        }
        Ok(res) => {
            let res_msg = ClientHandler::response_from(&res);
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res_msg);
            let log = format!("TOPIC_RES: {:?}", res);
            handler.logger.info_log(log);
        }
    }
}

pub fn handle_names_msg(handler: &mut ClientHandler, data: NamesMessage) {
    match NamesMessage::execute_namesmsg(
        data,
        handler.channels.clone(),
        handler.client.nickname.clone().as_ref(),
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        &mut handler.logger,
    ) {
        Ok(_) => handler
            .logger
            .info_log("Logged INFO for Names Message".to_string()),
        Err(error) => {
            let res_msg = ClientHandler::response_from(&error.name);
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res_msg);
            handler.logger.error_log(&error.name, error.message);
        }
    };
}

pub fn handle_oper_msg(handler: &mut ClientHandler, data: OperatorMessage) {
    let server = handler.server.lock().unwrap();
    let mut clients = server.registered_clients.lock().unwrap();
    let mut is_user_oper = false;
    if let Some(nick) = &handler.client.nickname {
        let registred_client = clients.get(nick);
        if let Some(client) = registred_client {
            is_user_oper = client.is_operator.is_some()
        }
    }
    let client_data = (
        // Oper ahora mismo no funciona xq se toma la data del client handler en vez de db y no están los cambios como para modificar el clienthandler
        Some(is_user_oper),
        handler.client.password.clone(),
        &handler.client.nickname,
    );
    match OperatorMessage::execute_opermsg(
        &mut handler.logger,
        &data,
        &mut clients,
        &server,
        client_data,
    ) {
        Ok(_) => {
            if data.is_broadcast {
                if let Some(client) = clients.get(&data.user) {
                    if let Some(socket) = &client.socket {
                        ClientHandler::send_response(
                            socket,
                            ClientHandler::response_from(RPL_YOUREOPER),
                        );
                    }
                }
            } else {
                ClientHandler::send_response(
                    handler.client.socket.as_ref().unwrap(),
                    ClientHandler::response_from(RPL_YOUREOPER),
                );
            }
        }
        Err(res) => ClientHandler::send_response(handler.client.socket.as_ref().unwrap(), res),
    }
}

pub fn handle_usermsg(handler: &mut ClientHandler, data: UserMessage) {
    let server = handler.server.clone();
    let server = server.lock().unwrap();
    match UserMessage::execute_usermsg(
        &mut handler.logger,
        &data,
        handler.client.is_registered,
        server.database.as_ref(),
        &server.registered_clients,
    ) {
        Ok(is_oper) => {
            handler.client.is_operator = is_oper;
            client::build_client(&mut handler.client, &data);
            let extra_data = UserMessage::save_extra_info_data(
                handler.client.is_registered,
                handler.client.is_operator,
                handler.client.server.clone(),
            );
            let client_info = (
                handler.client.nickname.clone(),
                handler.client.hostname.clone(),
                handler.client.username.clone(),
                handler.client.realname.clone(),
                handler.client.password.clone(),
            );
            let data_to_write = UserMessage::save_registration_data(
                client_info,
                extra_data,
                &server.registered_clients,
                &data,
                &server,
                handler.client.socket.as_ref().unwrap(),
            );
            UserMessage::register_client_to_db(server.database.as_ref(), data_to_write);
            let msg = ClientHandler::response_from("RPL_USEROK");
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), msg);
            handler
                .logger
                .info_log("Logged INFO for user input".to_string());
        }
        Err(res) => {
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res);
        }
    }
}

pub fn handle_nick_msg(handler: &mut ClientHandler, data: NickMessage) {
    match NickMessage::execute_nickmsg(
        &handler.server,
        &mut handler.logger,
        &data,
        handler.client.password.clone(),
    ) {
        Ok(nick) => {
            handler.client.nickname = nick;
            let reply = ClientHandler::response_from("RPL_NICKOK");
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), reply);
        }
        Err(res) => {
            // TODO: see if i need to check if its a broadcast or not
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res);
        }
    }
}

pub fn handle_pass_msg(handler: &mut ClientHandler, data: PasswordMessage) {
    match PasswordMessage::execute_passmsg(&mut handler.logger, &data, handler.client.is_registered)
    {
        Ok(res) => {
            handler.client.password = Some(res);
            let reply = ClientHandler::response_from("RPL_PASSOK");
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), reply);
            handler
                .logger
                .info_log("Logged INFO for pasword input".to_string());
        }
        Err(err) => {
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), err.name);
        }
    }
}

pub fn handle_join_msg(handler: &mut ClientHandler, data: JoinMessage) {
    if let Some(res) = JoinMessage::execute_joinmsg(
        &mut handler.channels,
        &handler.client.nickname,
        data,
        &handler.server,
    ) {
        handler
            .logger
            .info_log("Logged INFO for join input".to_string());
        ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res);
    }
}
