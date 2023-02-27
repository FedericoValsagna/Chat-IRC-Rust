use std::net::Shutdown;

use super::handler::ClientHandler;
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
use crate::message::Message;
use crate::utils::constants::{RPL_UMODE, RPL_YOUREOPER};

pub fn handle_away(handler: &mut ClientHandler, data: AwayMessage) {
    AwayMessage::handle_awaymsg(&data, handler.client.nickname.clone(), &handler.server);
}

pub fn handle_kick(handler: &mut ClientHandler, data: KickMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    KickMessage::handle_kickmsg(
        &data,
        &mut handler.logger,
        &handler.client.nickname,
        handler.channels.clone(),
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        &handler.server,
        nick_to_log,
    );
}

pub fn handle_who(handler: &mut ClientHandler, data: WhoQueryMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    WhoQueryMessage::handle_whomsg(
        &handler.server,
        &data,
        &mut handler.logger,
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        nick_to_log,
    );
}

pub fn handle_quit(handler: &mut ClientHandler, data: QuitMessage) -> bool {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    if QuitMessage::handle_quitmsg(
        &data,
        &mut handler.logger,
        handler.client.nickname.clone(),
        &handler.server,
        nick_to_log,
    ) {
        let socket = handler.client.socket.as_ref().unwrap();
        if let Err(e) = socket.shutdown(Shutdown::Both) {
            eprintln!(
                "Socket was already closed, error trying to shutdown closed socket: {:?}",
                e
            );
        }
        handler.logger.stop();
        return true;
    }
    false
}

pub fn handle_list(handler: &mut ClientHandler, data: ListMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    ListMessage::handle_listmsg(
        &data,
        &mut handler.logger,
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        handler.channels.clone(),
        handler.client.nickname.clone(),
        nick_to_log,
    );
}

pub fn handle_invite(handler: &mut ClientHandler, data: InviteMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    InviteMessage::handle_invitemsg(
        &data,
        handler.channels.clone(),
        &mut handler.logger,
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        &handler.client.nickname,
        &handler.server,
        nick_to_log,
    );
}

pub fn handle_part(handler: &mut ClientHandler, data: PartMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    PartMessage::handle_partmsg(
        &data,
        handler.channels.clone(),
        &mut handler.logger,
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        &handler.client.nickname,
        &handler.server,
        nick_to_log,
    );
}

pub fn handle_notice(handler: &ClientHandler, data: NoticeMessage) {
    if let Ok(server) = handler.server.lock() {
        NoticeMessage::handle_noticemsg(data, handler.client.nickname.clone(), &server);
    }
}

pub fn handle_nicknames(handler: &mut ClientHandler, data: NicknamesMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    if let Ok(server) = handler.server.lock() {
        NicknamesMessage::handle_nicknamesmsg(
            &server.registered_clients,
            &mut handler.logger,
            &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
            nick_to_log,
        );
    }
}

pub fn handle_whois(handler: &mut ClientHandler, data: WhoIsQueryMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    if let Ok(server) = handler.server.lock() {
        WhoIsQueryMessage::handle_whoismsg(
            &data,
            &mut handler.logger,
            &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
            server.registered_clients.clone(),
            nick_to_log,
        );
    }
}

pub fn handle_privmsg(handler: &mut ClientHandler, data: PrivateMessage) {
    let nick = if data.is_broadcast {
        data.broadcast_sender.clone()
    } else {
        handler.client.nickname.clone()
    };
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    if let Err(error) = PrivateMessage::send_privmsg(
        &data,
        nick,
        &handler.client.socket,
        handler.channels.clone(),
        &handler.server,
    ) {
        handler
            .logger
            .error_log("PRIVMSG", nick_to_log, &(error.to_string() + "\n"))
    } else {
        handler
            .logger
            .info_log("PRIVMSG", nick_to_log, "OK_PRIVMSG");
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
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    if let Err(err) =
        ServerQuitMessage::execute_squit(&data, &server.sender, Some(is_oper), server.is_root)
    {
        let res = ClientHandler::response_from(&err.to_string());
        handler
            .logger
            .error_log("QUIT", nick_to_log, &(err.to_string() + "\n"));
        ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res);
    }
}

pub fn handle_mode_msg(handler: &mut ClientHandler, data: ModeMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    match ModeMessage::execute_modemsg(
        &data,
        handler.client.nickname.clone(),
        handler.channels.clone(),
        &handler.server,
    ) {
        Ok(Some((is_invisible, is_server_notice, is_oper))) => {
            handler.client.is_invisible = is_invisible;
            handler.client.is_server_notice_receiver = is_server_notice;
            handler.client.is_operator = is_oper;
            handler.logger.info_log("MODE", nick_to_log, RPL_UMODE);
        }
        Ok(None) => {
            handler.logger.info_log("MODE", nick_to_log, RPL_UMODE);
        }
        Err(res) => {
            let response = ClientHandler::response_from(&res.to_string());
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), response);
            handler
                .logger
                .error_log("MODE", nick_to_log, &(res.to_string() + "\n"));
        }
    }
}

pub fn handle_server_msg(handler: &mut ClientHandler, data: ServerMsg) {
    let server = handler.server.lock().unwrap();
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    if let Err(err) =
        ServerMsg::execute_server(&server, &data.name, &data.hop_count, &data.server_port)
    {
        handler
            .logger
            .error_log("SERVER", nick_to_log, &(err.to_string() + "\n"));
    }
}

pub fn handle_client_info_msg(handler: &mut ClientHandler, data: ClientInfoMsg) {
    let server = handler.server.lock().unwrap();
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    if let Err(err) = ClientInfoMsg::execute_client_information(&server.sender, &data) {
        handler
            .logger
            .error_log("CLIENT INFO", nick_to_log, &err.to_string());
    } else {
        handler
            .logger
            .info_log("CLIINFO", nick_to_log, "CLIINFO_OK");
    }
}

pub fn handle_topic_msg(handler: &mut ClientHandler, data: TopicMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    match TopicMessage::execute_topicmsg(
        &data,
        handler.client.nickname.clone(),
        handler.channels.clone(),
        &handler.server,
    ) {
        Err(error) => {
            let res_msg = ClientHandler::response_from(&error.to_string());
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res_msg);
            handler
                .logger
                .error_log("TOPIC", nick_to_log, &(error.to_string() + "\n"));
        }
        Ok(res) => {
            let res_msg = ClientHandler::response_from(&res);
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res_msg);
            let log = format!("TOPIC_RES: {:?}", res);
            handler.logger.info_log("TOPIC", nick_to_log, &log);
        }
    }
}

pub fn handle_names_msg(handler: &mut ClientHandler, data: NamesMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    match NamesMessage::execute_namesmsg(
        &data,
        handler.channels.clone(),
        handler.client.nickname.clone().as_ref(),
        &mut handler.client.socket.as_ref().unwrap().try_clone().unwrap(),
        &mut handler.logger,
        nick_to_log,
    ) {
        Ok(_) => handler.logger.info_log("NAMES", nick_to_log, "NAMES_OK"),
        Err(error) => {
            let res_msg = ClientHandler::response_from(&error.to_string());
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res_msg);
            handler
                .logger
                .error_log("NAMES", nick_to_log, &(error.to_string() + "\n"));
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
        Some(is_user_oper),
        handler.client.password.clone(),
        &handler.client.nickname,
    );
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    match OperatorMessage::execute_opermsg(
        &mut handler.logger,
        &data,
        &mut clients,
        &server,
        client_data,
        nick_to_log,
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
        Err(res) => {
            ClientHandler::send_response(handler.client.socket.as_ref().unwrap(), res.to_string())
        }
    }
}

pub fn handle_usermsg(handler: &mut ClientHandler, data: UserMessage) {
    let server = handler.server.clone();
    let server = server.lock().unwrap();
    let nick = handler.client.nickname.clone();
    let nick_to_log = data.get_nickname_or_no_nick_reply(&nick);
    match UserMessage::execute_usermsg(
        &mut handler.logger,
        &data,
        handler.client.is_registered,
        server.database.as_ref(),
        &server.registered_clients,
        nick_to_log,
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
            handler.logger.info_log("USER", nick_to_log, "RPL_USEROK");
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
        Ok((nick, reply)) => {
            if let Some(nickname) = nick.as_ref() {
                handler.client.nickname = Some(nickname.to_string());
                let server = handler.server.lock().unwrap();
                if let Some(client) = server.registered_clients.lock().unwrap().get_mut(nickname) {
                    if let Some(socket) = &handler.client.socket {
                        client.socket = Some(socket.try_clone().unwrap());
                    }
                };
            }
            let reply = ClientHandler::response_from(&reply);
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), reply);
        }
        Err(res) => {
            // TODO: see if i need to check if its a broadcast or not
            ClientHandler::send_response(
                &mut handler.client.socket.as_ref().unwrap(),
                res.to_string(),
            );
        }
    }
}

pub fn handle_pass_msg(handler: &mut ClientHandler, data: PasswordMessage) {
    let server = handler.server.lock().unwrap();
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    match PasswordMessage::execute_passmsg(
        &mut handler.logger,
        &data,
        handler.client.is_registered,
        &server,
    ) {
        Ok(res) => {
            handler.client.password = Some(res);
            let reply = ClientHandler::response_from("RPL_PASSOK");
            ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), reply);
            handler.logger.info_log("PASS", nick_to_log, "RPL_PASSOK");
        }
        Err(err) => {
            ClientHandler::send_response(
                &mut handler.client.socket.as_ref().unwrap(),
                err.to_string(),
            );
        }
    }
}

pub fn handle_join_msg(handler: &mut ClientHandler, data: JoinMessage) {
    let nick_to_log = data.get_nickname_or_no_nick_reply(&handler.client.nickname);
    if let Some(res) = JoinMessage::execute_joinmsg(
        &mut handler.channels,
        &handler.client.nickname,
        &data,
        &handler.server,
    ) {
        handler.logger.info_log("JOIN", nick_to_log, "JOIN_OK");
        ClientHandler::send_response(&mut handler.client.socket.as_ref().unwrap(), res);
    }
}
