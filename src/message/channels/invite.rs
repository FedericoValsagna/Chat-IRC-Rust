use crate::channel::ChannelMap;
use crate::client::handler::ClientHandler;
use crate::errors::error_res::{
    ERR_CHANOPRIVSNEEDED, ERR_NEEDMOREPARAMS, ERR_NOSUCHNICK, ERR_NOTONCHANNEL, ERR_USERONCHANNEL,
};
use crate::logger::Logger;
use crate::parser;
use crate::parser::command::Command;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::utils::constants::{RPL_INVITING, RPL_NO_NICK};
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
        data: InviteMessage,
        channels: ChannelMap,
        logger: &mut Logger,
        stream: &mut TcpStream,
        nickname: &Option<String>,
        server: &Arc<Mutex<Server>>,
    ) {
        let mut channels_lock = channels.lock().unwrap();
        let server = server.lock().unwrap();
        let clients_info_db = server.registered_clients.lock().unwrap();
        if InviteMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            if nickname.is_none() {
                logger.error_log("INVITE", RPL_NO_NICK, ERR_NEEDMOREPARAMS);
            } else {
                logger.error_log("INVITE", nickname.as_ref().unwrap(), ERR_NEEDMOREPARAMS);
            }
            stream.write_all(error.as_bytes()).unwrap();
            return;
        }
        let clients = server.registered_clients.lock().unwrap();

        let nick = if data.is_broadcast {
            &data.broadcast_sender
        } else {
            nickname
        };
        if let Some(client_inviter_nickname) = nick {
            if !clients.contains_key(client_inviter_nickname) && !data.is_broadcast {
                if !clients_info_db.contains_key(client_inviter_nickname) {
                    let error = ClientHandler::response_from(ERR_NOSUCHNICK);
                    if nickname.is_none() {
                        logger.error_log("INVITE", RPL_NO_NICK, ERR_NOSUCHNICK);
                    } else {
                        logger.error_log("INVITE", nickname.as_ref().unwrap(), ERR_NOSUCHNICK);
                    }
                    stream.write_all(error.as_bytes()).unwrap();
                }
                if let Some(nick) = nick {
                    Self::broadcast_message(&data, &server, nick);
                }
                return;
            }
        } else {
            let error = ClientHandler::response_from(ERR_NOSUCHNICK);
            if nickname.is_none() {
                logger.error_log("INVITE", RPL_NO_NICK, ERR_NOSUCHNICK);
            } else {
                logger.error_log("INVITE", nickname.as_ref().unwrap(), ERR_NOSUCHNICK);
            }
            stream.write_all(error.as_bytes()).unwrap();
            return;
        }
        if !clients.contains_key(&data.nickname) {
            if !clients_info_db.contains_key(&data.nickname) && !data.is_broadcast {
                let error = ClientHandler::response_from(ERR_NOSUCHNICK);
                if nickname.is_none() {
                    logger.error_log("INVITE", RPL_NO_NICK, ERR_NOSUCHNICK);
                } else {
                    logger.error_log("INVITE", nickname.as_ref().unwrap(), ERR_NOSUCHNICK);
                }
                stream.write_all(error.as_bytes()).unwrap();
            }
            if let Some(nick_broadcaster) = nick {
                println!("CHECKPOINT BROADCASTER...");
                //FIXME: privacy on priv channels.
                if channels_lock.contains_key(&data.channel) {
                    Self::add_nick_to_invitees(&mut channels_lock, &data, stream, logger, nickname);
                }
                if !data.is_broadcast && !channels_lock.contains_key(&data.channel)
                    || data.is_broadcast && !server.is_root
                {
                    println!("CREATING CHANNEL...");
                    Self::create_channel(nick, &mut channels_lock, &data);
                    Self::add_nick_to_invitees(&mut channels_lock, &data, stream, logger, nickname);
                }
                Self::broadcast_message(&data, &server, nick_broadcaster);
            }
            return;
        }
        if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
            if let Some(client_inviter_nickname) = nick {
                if !channel.members.contains(client_inviter_nickname) {
                    let error = ClientHandler::response_from(ERR_NOTONCHANNEL);
                    if nickname.is_none() {
                        logger.error_log("INVITE", RPL_NO_NICK, ERR_NOTONCHANNEL);
                    } else {
                        logger.error_log("INVITE", nickname.as_ref().unwrap(), ERR_NOTONCHANNEL);
                    }
                    stream.write_all(error.as_bytes()).unwrap();
                    return;
                }

                if channel.is_invite_only && !channel.operators.contains(client_inviter_nickname) {
                    let error = ClientHandler::response_from(ERR_CHANOPRIVSNEEDED);
                    if nickname.is_none() {
                        logger.error_log("INVITE", RPL_NO_NICK, ERR_CHANOPRIVSNEEDED);
                    } else {
                        logger.error_log(
                            "INVITE",
                            nickname.as_ref().unwrap(),
                            ERR_CHANOPRIVSNEEDED,
                        );
                    }
                    stream.write_all(error.as_bytes()).unwrap();
                    return;
                }
                if channel.members.contains(&data.nickname) {
                    let error = ClientHandler::response_from(ERR_USERONCHANNEL);
                    if nickname.is_none() {
                        logger.error_log("INVITE", RPL_NO_NICK, ERR_USERONCHANNEL);
                    } else {
                        logger.error_log("INVITE", nickname.as_ref().unwrap(), ERR_USERONCHANNEL);
                    }
                    stream.write_all(error.as_bytes()).unwrap();
                    return;
                }
                if nickname.is_none() {
                    logger.info_log("INVITE", RPL_NO_NICK, "ADDING TO EXISTING CHANNELS");
                } else {
                    logger.info_log(
                        "INVITE",
                        nickname.as_ref().unwrap(),
                        "ADDING TO EXISTING CHANNELS",
                    );
                }

                channel
                    .pending_invited_members
                    .insert(data.nickname.to_string());
                let res = ClientHandler::response_from(RPL_INVITING);
                if !data.is_broadcast {
                    stream.write_all(res.as_bytes()).unwrap();
                }
                logger.info_log("INVITE", nickname.as_ref().unwrap(), "INVITE_OK");
                Self::broadcast_message(&data, &server, client_inviter_nickname);
            } else {
                println!("CHECKPOINT 4");
                let error = ClientHandler::response_from(ERR_NOSUCHNICK);
                if nickname.is_none() {
                    logger.error_log("INVITE", RPL_NO_NICK, ERR_NOSUCHNICK);
                } else {
                    logger.error_log("INVITE", nickname.as_ref().unwrap(), ERR_NOSUCHNICK);
                }
                stream.write_all(error.as_bytes()).unwrap();
            }
        } else {
            println!("CHECKPOINT AFTER BROADCAST");
            // If channel doesn't exists first it creates it. Particularly with the invite only tag
            Self::create_channel(nick, &mut channels_lock, &data);
            // Then it invites the person to it.
            Self::add_nick_to_invitees(&mut channels_lock, &data, stream, logger, nickname);
            if let Some(nick) = nick {
                Self::broadcast_message(&data, &server, nick);
            };
        }
    }

    fn add_nick_to_invitees<R: Write>(
        channels_lock: &mut MutexGuard<HashMap<String, Option<Channel>>>,
        data: &InviteMessage,
        stream: &mut R,
        logger: &mut Logger,
        nickname: &Option<String>,
    ) {
        if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
            channel
                .pending_invited_members
                .insert(data.nickname.to_string());
            let res = ClientHandler::response_from(RPL_INVITING);
            if !data.is_broadcast {
                stream.write_all(res.as_bytes()).unwrap();
            }
            logger.info_log("INVITE", nickname.as_ref().unwrap(), RPL_INVITING);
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

    fn broadcast_message(data: &InviteMessage, server: &MutexGuard<Server>, client_nick: &str) {
        if !Self::should_broadcast(data, server) {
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

#[cfg(test)]
mod invite_tests {

    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };

    use crate::{channel::Channel, logger::Logger, mocks::MockTcpStream, parser::command::Command};

    use super::InviteMessage;

    #[test]
    fn test_build_message_to_broadcast() {
        let nick = "lio";
        let data: InviteMessage = InviteMessage {
            command: Command::Invite,
            nickname: nick.to_owned(),
            channel: "world_cup_champions".to_owned(),
            params: [].to_vec(),
            is_broadcast: true,
            broadcast_sender: Some(nick.to_owned()),
        };
        let message = InviteMessage::build_msg_to_broadcast(&data, nick);

        assert_eq!(message, ":lio INVITE ")
    }

    #[test]
    fn test_create_channel() {
        let nick = Some("lio".to_owned());
        let latin_american_champions = Channel::new(None, &"angel di maria".to_string());
        let channels = Arc::new(Mutex::new(HashMap::from(
            [(
                "#latin_american_champs".to_string(),
                Some(latin_american_champions),
            ); 1],
        )));

        let mut channels = channels.lock().unwrap();

        let data: InviteMessage = InviteMessage {
            command: Command::Invite,
            nickname: nick.clone().unwrap(),
            channel: "world_cup_champs".to_owned(),
            params: [].to_vec(),
            is_broadcast: true,
            broadcast_sender: Some("angelito di maria".to_owned()),
        };

        InviteMessage::create_channel(&nick, &mut channels, &data);

        let new_channel = channels.get("world_cup_champs").unwrap();

        assert!(new_channel.as_ref().unwrap().is_invite_only);
        assert!(new_channel
            .as_ref()
            .unwrap()
            .members
            .contains(&"lio".to_string()));
    }

    #[test]
    fn test_add_nick_to_invitees() {
        let data: InviteMessage = InviteMessage {
            command: Command::Invite,
            nickname: "enzo".to_owned(),
            channel: "#world_cup_champions".to_owned(),
            params: [].to_vec(),
            is_broadcast: true,
            broadcast_sender: Some("enzo".to_owned()),
        };
        let mut mock_stream = MockTcpStream::new();
        let latin_american_champions = Channel::new(None, &"angel di maria".to_string());
        let channels = Arc::new(Mutex::new(HashMap::from(
            [(
                "#world_cup_champions".to_string(),
                Some(latin_american_champions),
            ); 1],
        )));
        let mut channels = channels.lock().unwrap();
        let mut logger = Logger::new();
        InviteMessage::add_nick_to_invitees(
            &mut channels,
            &data,
            &mut mock_stream,
            &mut logger,
            &Some("lionel scaloni".to_string()),
        );

        let new_channel = channels.get("#world_cup_champions").unwrap();

        assert!(new_channel
            .as_ref()
            .unwrap()
            .pending_invited_members
            .contains("enzo"));
    }
}
