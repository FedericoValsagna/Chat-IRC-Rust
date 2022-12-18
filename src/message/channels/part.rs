use crate::channel::{Channel, ChannelMap};
use crate::client_handler::handler_client::ClientHandler;
use crate::errors::error_res::{ERR_NEEDMOREPARAMS, ERR_NOTONCHANNEL};
use crate::logger::Logger;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::server::Server;
use crate::threads::signals::Signal;
use std::io::Write;
use std::net::TcpStream;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};

/// This struct models a Names operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `channels`: the channels from which the user will be removed.  
/// `params`: the params of the given message  
#[derive(PartialEq, Eq, Debug)]
pub struct PartMessage {
    pub command: Command,
    pub channels: Vec<String>,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for Part Message.  
impl Message for PartMessage {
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
        let params_needed = 1;
        params.len() < params_needed
    }
}

impl PartMessage {
    /// This function is in charge of processing the part message.  
    pub fn handle_partmsg(
        data: PartMessage,
        channels: ChannelMap,
        logger: &mut Logger,
        stream: &mut TcpStream,
        nickname: &Option<String>,
        server: &Arc<Mutex<Server>>,
    ) {
        let nick = if data.is_broadcast {
            &data.broadcast_sender
        } else {
            nickname
        };
        let mut handler_channels = channels.lock().unwrap();
        if PartMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            Self::log_need_more_params(logger, &error);
            stream.write_all(error.as_bytes()).unwrap();
            return;
        }
        data.channels.iter().for_each(|name| {
            if let Some(Some(channel)) = &mut handler_channels.get_mut(name) {
                if let Some(nick) = nick {
                    if channel.members.contains(nick) {
                        Self::remove_member_from_channel(channel, nick.to_string());
                        Self::log_part_channel(logger);
                        if channel.members.is_empty() {
                            handler_channels.remove(name);
                        }
                        Self::broadcast_message(&data, server, nick.as_ref());
                        return;
                    }
                    let error = ClientHandler::response_from(ERR_NOTONCHANNEL);
                    Self::log_not_on_channel(logger, &error);
                    stream.write_all(error.as_bytes()).unwrap();
                }
            } else {
                let error = ClientHandler::response_from(ERR_NOTONCHANNEL);
                Self::log_not_on_channel(logger, &error);
                stream.write_all(error.as_bytes()).unwrap();
            }
        });
    }

    /// This ifunction is in charge of removing a member from a given channel.  
    fn remove_member_from_channel(channel: &mut Channel, nick: String) {
        channel.remove(&nick);
    }

    fn log_not_on_channel(logger: &mut Logger, error: &str) {
        logger.error_log(error, "Logged ERROR for part input".to_string());
    }

    fn log_part_channel(logger: &mut Logger) {
        logger.info_log("Logged INFO for part input".to_string());
    }

    fn log_need_more_params(logger: &mut Logger, error: &str) {
        logger.error_log(error, "Logged ERROR for part input".to_string());
    }

    fn broadcast_message(data: &PartMessage, server: &Arc<Mutex<Server>>, client_nick: &str) {
        if let Ok(server) = server.lock() {
            if !Self::should_broadcast(data, &server) {
                return;
            }
            let msg = Self::build_msg_to_broadcast(data, client_nick);
            Self::send_signal_to_server(msg, &server.sender, client_nick);
        }
    }

    fn should_broadcast(data: &PartMessage, server: &MutexGuard<Server>) -> bool {
        !data.is_broadcast || server.is_root
    }

    fn build_msg_to_broadcast(data: &PartMessage, client_nick: &str) -> String {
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
mod part_tests {

    use std::collections::HashSet;

    use crate::channel::Channel;

    use super::PartMessage;

    #[test]
    fn test_remove_member_from_channel() {
        let mut channel_01 = Channel {
            members: vec!["mickey_mouse".to_string(), "donald_duck".to_string()],
            key: Some("first_channel".to_string()),
            topic: "some_topic".to_string(),
            is_invite_only: true,
            is_private: false,
            is_secret: false,
            is_topic_settable_only_for_opers: false,
            is_moderated: true,
            user_limit: 0,
            banned_clients: vec![],
            operators: HashSet::<String>::new(),
            moderated_speak_permission_clients: HashSet::<String>::new(),
            pending_invited_members: HashSet::<String>::new(),
        };

        PartMessage::remove_member_from_channel(&mut channel_01, "mickey_mouse".to_string());

        assert_eq!(channel_01.members.len(), 1)
    }
}
