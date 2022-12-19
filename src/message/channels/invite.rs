use crate::channel::ChannelMap;
use crate::client_handler::client::ClientMap;
use crate::client_handler::handler_client::ClientHandler;
use crate::errors::error_res::{
    ERR_CHANOPRIVSNEEDED, ERR_NEEDMOREPARAMS, ERR_NOSUCHNICK, ERR_NOTONCHANNEL, ERR_USERONCHANNEL,
};
use crate::logger::Logger;
use crate::parser;
use crate::parser::command::Command;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::utils::constants::RPL_INVITING;
use crate::{channel::Channel, message::Message};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};

/// This struct models an Invite operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `nickname`: the user to be invited.  
/// `channel`: the channel in which the user will be invited.  
/// `params`: the params of the given message  
#[derive(PartialEq, Eq, Debug)]
pub struct InviteMessage {
    pub command: Command,
    pub nickname: String,
    pub channel: String,
    pub params: Vec<String>,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
}

/// This is the common trait for Invite Message.  
impl Message for InviteMessage {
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
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        let params_needed = 2;
        params.len() != params_needed
    }
}

impl InviteMessage {
    /// This function is in charge of processing the invite mesasage.  
    pub fn handle_invitemsg(
        clients: &ClientMap,
        data: InviteMessage,
        channels: ChannelMap,
        logger: &mut Logger,
        stream: &mut TcpStream,
        nickname: &Option<String>,
        server: &Arc<Mutex<Server>>,
    ) {
        let mut channels_lock = channels.lock().unwrap();
        let mut server = server.lock().unwrap();
        let clients_info_db = server.registered_clients.lock().unwrap();
        if InviteMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            Self::log_need_more_params(logger, &error);
            stream.write_all(error.as_bytes()).unwrap();
            return;
        }
        let clients_lock = clients.lock().unwrap();

        let nick = if data.is_broadcast {
            &data.broadcast_sender
        } else {
            nickname
        };
        if let Some(client_inviter_nickname) = nick {
            if !clients_lock.contains_key(client_inviter_nickname) && !data.is_broadcast {
                if !clients_info_db.contains_key(client_inviter_nickname) {
                    let error = ClientHandler::response_from(ERR_NOSUCHNICK);
                    Self::log_no_such_nick(logger, &error);
                    stream.write_all(error.as_bytes()).unwrap();   
                }
                if let Some(nick) = nick {
                    Self::broadcast_message(&data, &server, nick);
                }
                return;
            }
        } else {
            println!("CHECKPOINT 2");
            let error = ClientHandler::response_from(ERR_NOSUCHNICK);
            Self::log_no_such_nick(logger, &error);
            stream.write_all(error.as_bytes()).unwrap();
            return;
        }
        if !clients_lock.contains_key(&data.nickname) {
            if !clients_info_db.contains_key(&data.nickname) && !data.is_broadcast {
                let error = ClientHandler::response_from(ERR_NOSUCHNICK);
                Self::log_no_such_nick(logger, &error);
                stream.write_all(error.as_bytes()).unwrap();   
            }
            if let Some(nick_broadcaster) = nick {
                println!("CHECKPOINT BROADCASTER...");
                    //FIXME: privacy on priv channels.
                if channels_lock.contains_key(&data.channel) {
                    Self::add_nick_to_invitees(&mut channels_lock, &data, stream, logger);
                }
                if !data.is_broadcast && !channels_lock.contains_key(&data.channel)
                    || data.is_broadcast && !server.is_root
                {
                    println!("CREATING CHANNEL...");
                    Self::create_channel(nick, &mut channels_lock, &data);
                    Self::add_nick_to_invitees(&mut channels_lock, &data, stream, logger);
                }
                Self::broadcast_message(&data, &server, nick_broadcaster);
            }
            return;
        }
        if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
            if let Some(client_inviter_nickname) = nick {
                if !channel.members.contains(client_inviter_nickname) {
                    let error = ClientHandler::response_from(ERR_NOTONCHANNEL);
                    Self::log_not_on_channel(logger, &error);
                    stream.write_all(error.as_bytes()).unwrap();
                    return;
                }

                if channel.is_invite_only && !channel.operators.contains(client_inviter_nickname) {
                    let error = ClientHandler::response_from(ERR_CHANOPRIVSNEEDED);
                    Self::log_oper_priv_needed(logger, &error);
                    stream.write_all(error.as_bytes()).unwrap();
                    return;
                }
                if channel.members.contains(&data.nickname) {
                    let error = ClientHandler::response_from(ERR_USERONCHANNEL);
                    Self::log_not_on_channel(logger, &error);
                    stream.write_all(error.as_bytes()).unwrap();
                    return;
                }

                Self::log_add_existing_chan(logger);

                channel
                    .pending_invited_members
                    .insert(data.nickname.to_string());
                let res = ClientHandler::response_from(RPL_INVITING);
                if !data.is_broadcast {
                    stream.write_all(res.as_bytes()).unwrap();
                }
                Self::log_invite_sent(logger);
                Self::broadcast_message(&data, &server, client_inviter_nickname);
            } else {
                println!("CHECKPOINT 4");
                let error = ClientHandler::response_from(ERR_NOSUCHNICK);
                Self::log_no_such_nick(logger, &error);
                stream.write_all(error.as_bytes()).unwrap();
            }
        } else {
            println!("CHECKPOINT AFTER BROADCAST");
            // If channel doesn't exists first it creates it. Particularly with the invite only tag
            Self::create_channel(nick, &mut channels_lock, &data);
            // Then it invites the person to it.
            Self::add_nick_to_invitees(&mut channels_lock, &data, stream, logger);
            if let Some(nick) = nick {
                Self::broadcast_message(&data, &server, nick);
            };
        }
    }

    fn add_nick_to_invitees(
        channels_lock: &mut MutexGuard<HashMap<String, Option<Channel>>>,
        data: &InviteMessage,
        stream: &mut TcpStream,
        logger: &mut Logger,
    ) {
        if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
            channel
                .pending_invited_members
                .insert(data.nickname.to_string());
            let res = ClientHandler::response_from(RPL_INVITING);
            if !data.is_broadcast {
                stream.write_all(res.as_bytes()).unwrap();
            }
            Self::log_inviting(logger);
        }
    }

    fn create_channel(
        nick: &Option<String>,
        channels: &mut MutexGuard<HashMap<String, Option<Channel>>>,
        data: &InviteMessage,
    ) {
        if let Some(nick) = nick {
            let mut new_channel = Channel::new(None, nick);
            new_channel.is_invite_only = true;
            channels.insert(data.channel.clone(), Some(new_channel));
        }
    }

    fn log_inviting(logger: &mut Logger) {
        logger.info_log(format!("Logged {} for invite input", RPL_INVITING));
    }

    fn log_invite_sent(logger: &mut Logger) {
        logger.info_log("Logged INFO for invite input".to_string());
    }

    fn log_add_existing_chan(logger: &mut Logger) {
        logger.info_log("ADDING TO EXISTING CHANNELS".to_string());
    }

    fn log_oper_priv_needed(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} for invite input", ERR_CHANOPRIVSNEEDED),
        );
    }

    fn log_not_on_channel(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} for invite input", ERR_NOTONCHANNEL),
        );
    }

    fn log_no_such_nick(logger: &mut Logger, error: &str) {
        logger.error_log(error, format!("Logged {} for invite input", ERR_NOSUCHNICK));
    }

    fn log_need_more_params(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} for invite input", ERR_NEEDMOREPARAMS),
        );
    }

    fn broadcast_message(data: &InviteMessage, server: &MutexGuard<Server>, client_nick: &str) {
        if !Self::should_broadcast(data, &server) {
            return;
        }
        let msg = Self::build_msg_to_broadcast(data, client_nick);
        Self::send_signal_to_server(msg, &server.sender, client_nick);
    }

    fn should_broadcast(data: &InviteMessage, server: &MutexGuard<Server>) -> bool {
        !data.is_broadcast || server.is_root
    }

    fn build_msg_to_broadcast(data: &InviteMessage, client_nick: &str) -> String {
        format!(
            ":{} {} {}",
            client_nick,
            data.command,
            data.params.join(" ")
        )
    }

    fn send_signal_to_server(msg: String, sender: &Arc<Mutex<Sender<Signal>>>, nick: &str) {
        if let Ok(server_sender) = sender.lock() {
            if server_sender
                .send(Signal::ServerBroadcast((nick.to_owned(), msg)))
                .is_err()
            {
                println!("Error sending signal to server at join");
            }
        }
    }
}
