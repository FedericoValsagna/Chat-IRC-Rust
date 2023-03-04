use crate::channel::ChannelMap;
use crate::client::handler::ClientHandler;
use crate::errors::{InternalServerError, MessageError};
use crate::logger::Logger;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::{channel::Channel, utils::constants::CRLF};
use std::collections::HashMap;
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};

/// Struct to represent the MODE message. Used to change the mode of a user or channel
/// `name`: Its the name of the channel or username whose mode is to be changed.
/// `sub_command`: Its the string of commands that represents mode changes. Such as +p to make channel private or -o to make a user no longer an operator  
/// `additional_keyword`: If an additional parameter is needed (Like the number in which is to be changed the user)
/// `params`: the params of the given message  
#[derive(PartialEq, Eq, Debug)]
pub struct ModeMessage {
    pub command: Command,
    pub name: String,
    pub sub_commands: String,
    pub additional_keyword: Option<String>,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for Mode Message.  
impl Message for ModeMessage {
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

type ModeOptions = (Option<bool>, Option<bool>, Option<bool>);

impl ModeMessage {
    /// Function to be called in order to perform the MODE message. It returns an empty result if Ok and an error to be logged with send_error_response
    pub fn execute_modemsg(
        data: &ModeMessage,
        nickname: Option<String>,
        channels: ChannelMap,
        server: &Arc<Mutex<Server>>,
    ) -> Result<Option<ModeOptions>, InternalServerError> {
        let nick = if data.is_broadcast {
            &data.broadcast_sender
        } else {
            &nickname
        };

        let client_nickname = ModeMessage::get_nickname(nick)?;
        let mut values = None;

        if let Some(channel_identifier_character) = data.name.chars().next() {
            if channel_identifier_character == '#' || channel_identifier_character == '&' {
                ModeMessage::handle_channel_mode(data, &client_nickname, channels)?;
                Self::broadcast_message(data, server, &client_nickname);
            } else {
                values = Some(ModeMessage::handle_nickname_mode(data, &client_nickname)?);
                Self::broadcast_message(data, server, &client_nickname);
            }
        } else {
            return Err(InternalServerError::MessageError(
                MessageError::ErrNeedmoreparams,
            ));
        }
        Ok(values)
    }

    /// Handles the message when the parameter is a channel
    fn handle_channel_mode(
        data: &ModeMessage,
        nickname: &String,
        channels: ChannelMap,
    ) -> Result<(), InternalServerError> {
        if let Ok(mut channels) = channels.lock() {
            let channel = ModeMessage::get_channel(&mut channels, data)?;

            if !channel.members.contains(nickname) {
                return Err(InternalServerError::MessageError(
                    MessageError::ErrNotonchannel,
                ));
            }

            if !channel.operators.contains(nickname) {
                return Err(InternalServerError::MessageError(
                    MessageError::ErrChanoprivsneeded,
                ));
            }

            if let Some(plus_minus_character) = data.sub_commands.chars().next() {
                if !(plus_minus_character == '+' || plus_minus_character == '-') {
                    return Err(InternalServerError::MessageError(
                        MessageError::ErrUnknownmode,
                    ));
                }
                let toggle_option = plus_minus_character == '+';
                let character_commands = &data.sub_commands[1..];
                for character_command in character_commands.chars() {
                    match character_command {
                        'o' => {
                            return ModeMessage::change_operator_user_status(
                                channel,
                                data,
                                toggle_option,
                            );
                        }
                        'p' => {
                            ModeMessage::change_private_mode(channel, toggle_option);
                        }
                        's' => {
                            ModeMessage::change_secret_mode(channel, toggle_option);
                        }
                        'i' => {
                            ModeMessage::change_invite_mode(channel, toggle_option);
                        }
                        't' => {
                            ModeMessage::change_topic_settablility(channel, toggle_option);
                        }
                        'm' => {
                            ModeMessage::change_moderated_mode(channel, toggle_option);
                        }
                        'l' => {
                            return ModeMessage::change_user_limit(channel, data);
                        }
                        'v' => {
                            return ModeMessage::change_speak_permissions(
                                channel,
                                data,
                                toggle_option,
                            );
                        }
                        'k' => {
                            ModeMessage::change_key(channel, data);
                        }
                        _ => {
                            return Err(InternalServerError::MessageError(
                                MessageError::ErrNotonchannel,
                            ));
                        }
                    }
                }
            } else {
                return Err(InternalServerError::MessageError(
                    MessageError::ErrNotonchannel,
                ));
            }
        }
        Ok(())
    }

    /// Handles the message when the parameter is a username
    fn handle_nickname_mode(
        data: &ModeMessage,
        nickname: &String,
    ) -> Result<ModeOptions, InternalServerError> {
        if nickname != &data.name {
            return Err(InternalServerError::MessageError(
                MessageError::ErrUsersdontmatch,
            ));
        }

        match data.sub_commands.chars().next() {
            Some(plus_minus_character) => {
                if !(plus_minus_character == '+' || plus_minus_character == '-') {
                    return Err(InternalServerError::MessageError(
                        MessageError::ErrUnknownmode,
                    ));
                }

                let toggle_option = plus_minus_character == '+';
                let character_commands = &data.sub_commands[1..];
                let mut is_invisible = None;
                let mut is_server_notice_receiver = None;
                let mut is_operator = None;

                for character_command in character_commands.chars() {
                    match character_command {
                        'i' => {
                            is_invisible = Some(toggle_option);
                        }
                        's' => {
                            is_server_notice_receiver = Some(toggle_option);
                        }
                        'o' => {
                            if plus_minus_character == '-' {
                                is_operator = Some(false);
                            }
                        }
                        _ => {
                            return Err(InternalServerError::MessageError(
                                MessageError::ErrUnknownmode,
                            ));
                        }
                    }
                }
                Ok((is_invisible, is_server_notice_receiver, is_operator))
            }
            None => Err(InternalServerError::MessageError(
                MessageError::ErrUnknownmode,
            )),
        }
    }

    /// Changes the operation status for the user sent in additional parameter. It returns an error if the user doesn't belong to the channel
    fn change_operator_user_status(
        channel: &mut Channel,
        data: &ModeMessage,
        toggle_option: bool,
    ) -> Result<(), InternalServerError> {
        if let Some(nickname) = data.additional_keyword.clone() {
            if !channel.members.contains(&nickname) {
                return Err(InternalServerError::MessageError(
                    MessageError::ErrNotonchannel,
                ));
            }
            if toggle_option {
                channel.operators.insert(nickname.to_string());
            } else {
                channel.operators.remove(&nickname);
            }
            Ok(())
        } else {
            Err(InternalServerError::MessageError(
                MessageError::ErrNeedmoreparams,
            ))
        }
    }

    /// Changes the channel private mode
    fn change_private_mode(channel: &mut Channel, toggle_option: bool) {
        channel.is_private = toggle_option;
    }

    /// Change the channel secret mode
    fn change_secret_mode(channel: &mut Channel, toggle_option: bool) {
        channel.is_secret = toggle_option;
    }

    /// Change the channel Mode mode
    fn change_invite_mode(channel: &mut Channel, toggle_option: bool) {
        channel.is_invite_only = toggle_option;
    }

    /// Change the channel topic settability mode
    fn change_topic_settablility(channel: &mut Channel, toggle_option: bool) {
        channel.is_topic_settable_only_for_opers = toggle_option;
    }

    /// Change the channel moderated mode
    fn change_moderated_mode(channel: &mut Channel, toggle_option: bool) {
        channel.is_moderated = toggle_option;
    }

    /// Changes the channel user limit. It returns an error if the user limit is lower than the current joined users count
    fn change_user_limit(
        channel: &mut Channel,
        data: &ModeMessage,
    ) -> Result<(), InternalServerError> {
        if let Some(user_limit) = data.additional_keyword.clone() {
            if let Ok(user_limit) = user_limit.parse::<i32>() {
                // Check if new limit is below current user count
                if (channel.members.len() as i32) > user_limit {
                    return Err(InternalServerError::MessageError(
                        MessageError::ErrInvaliduserlimit,
                    ));
                }
                channel.user_limit = user_limit;
                Ok(())
            } else {
                Err(InternalServerError::MessageError(
                    MessageError::ErrNeedmoreparams,
                ))
            }
        } else {
            Err(InternalServerError::MessageError(
                MessageError::ErrNeedmoreparams,
            ))
        }
    }

    /// Change the speak permissions for the user sent in additional parameter. It returns an error if the user doesn't belong to the channel.
    fn change_speak_permissions(
        channel: &mut Channel,
        data: &ModeMessage,
        toggle_option: bool,
    ) -> Result<(), InternalServerError> {
        if let Some(nickname) = data.additional_keyword.clone() {
            if !channel.members.contains(&nickname) {
                return Err(InternalServerError::MessageError(
                    MessageError::ErrNotonchannel,
                ));
            }
            if toggle_option {
                channel
                    .moderated_speak_permission_clients
                    .insert(nickname.to_string());
            } else {
                channel.moderated_speak_permission_clients.remove(&nickname);
            }
            Ok(())
        } else {
            Err(InternalServerError::MessageError(
                MessageError::ErrNeedmoreparams,
            ))
        }
    }

    /// Changes the key of the channel. If no additional keyword no key is setted for the channel.
    fn change_key(channel: &mut Channel, data: &ModeMessage) {
        if let Some(new_password) = data.additional_keyword.clone() {
            channel.key = Some(new_password);
        } else {
            channel.key = None;
        }
    }

    // Gets the nickname of the ClientHandler connection
    fn get_nickname(nickname: &Option<String>) -> Result<String, InternalServerError> {
        match nickname {
            Some(nickname) => Ok(nickname.to_string()),
            None => Err(InternalServerError::MessageError(
                MessageError::ErrNosuchnick,
            )),
        }
    }

    // Gets the channel of the channels map
    fn get_channel<'a>(
        channels: &'a mut HashMap<String, Option<Channel>>,
        data: &ModeMessage,
    ) -> Result<&'a mut Channel, InternalServerError> {
        match channels.get_mut(&data.name) {
            Some(Some(channel)) => Ok(channel),
            _ => Err(InternalServerError::MessageError(
                MessageError::ErrNotonchannel,
            )),
        }
    }

    // Sends the error to the client and logs the error
    pub fn send_error_response<R: Write>(
        error: &str,
        receiver: &mut R,
        logger: &mut Logger,
        nick: &str,
    ) -> Result<(), InternalServerError> {
        logger.error_log("MODE", nick, &(error.to_string() + "\n"));

        let mut text = ClientHandler::response_from(error);
        text.push_str(CRLF);
        if let Err(_err) = receiver.write_all(text.as_bytes()) {
            return Err(InternalServerError::MessageError(MessageError::ErrSendRes));
        }
        Ok(())
    }

    pub fn send_reply<R: Write>(
        reply: String,
        receiver: &mut R,
    ) -> Result<(), InternalServerError> {
        let mut text = ClientHandler::response_from(&reply);
        text.push_str(CRLF);
        if let Err(_err) = receiver.write_all(text.as_bytes()) {
            return Err(InternalServerError::MessageError(MessageError::ErrSendRes));
        }
        Ok(())
    }

    fn broadcast_message(data: &ModeMessage, server: &Arc<Mutex<Server>>, client_nick: &str) {
        if let Ok(server) = server.lock() {
            if !Self::should_broadcast(data, &server) {
                return;
            }
            let msg = Self::build_msg_to_broadcast(data, client_nick);
            Self::send_signal_to_server(msg, &server.sender, client_nick);
        }
    }

    fn should_broadcast(data: &ModeMessage, server: &MutexGuard<Server>) -> bool {
        !data.is_broadcast || server.is_root
    }

    fn build_msg_to_broadcast(data: &ModeMessage, client_nick: &str) -> String {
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
mod channel_tests {

    use super::*;

    #[test]
    fn set_channel_private() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        ModeMessage::change_private_mode(&mut channel, true);
        assert!(channel.is_private);
    }

    #[test]
    fn set_channel_not_private() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        ModeMessage::change_private_mode(&mut channel, true);
        assert!(channel.is_private);
        ModeMessage::change_private_mode(&mut channel, false);
        assert!(!channel.is_private);
    }

    #[test]
    fn set_channel_secret() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        ModeMessage::change_secret_mode(&mut channel, true);
        assert!(channel.is_secret);
    }

    #[test]
    fn set_channel_not_secret() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        ModeMessage::change_secret_mode(&mut channel, true);
        assert!(channel.is_secret);
        ModeMessage::change_secret_mode(&mut channel, false);
        assert!(!channel.is_secret);
    }

    #[test]
    fn set_channel_invite_only() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        ModeMessage::change_invite_mode(&mut channel, true);
        assert!(channel.is_invite_only);
    }

    #[test]
    fn set_channel_not_invite_only() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        ModeMessage::change_invite_mode(&mut channel, true);
        assert!(channel.is_invite_only);
        ModeMessage::change_invite_mode(&mut channel, false);
        assert!(!channel.is_invite_only);
    }

    #[test]
    fn set_channel_topic_settable_only_by_opers() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        ModeMessage::change_topic_settablility(&mut channel, true);
        assert!(channel.is_topic_settable_only_for_opers);
    }

    #[test]
    fn set_channel_topic_settable_by_everybody() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        ModeMessage::change_topic_settablility(&mut channel, true);
        assert!(channel.is_topic_settable_only_for_opers);
        ModeMessage::change_topic_settablility(&mut channel, false);
        assert!(!channel.is_topic_settable_only_for_opers);
    }

    #[test]
    fn set_channel_user_limit() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        let user_limit = 3;
        let user_limit_as_string = format!("{}", user_limit);
        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "+l".to_string(),
            additional_keyword: Some(user_limit_as_string),
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        let response = ModeMessage::change_user_limit(&mut channel, &msg);
        assert!(response.is_ok());
        assert_eq!(channel.user_limit, user_limit);
    }

    #[test]
    fn set_channel_invalid_user_limit() {
        let nick = "user1";
        let nick2 = "user2".to_string();
        let nick3 = "user3".to_string();
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        channel.add(&nick2);
        channel.add(&nick3);
        let user_limit = 2;
        let user_limit_as_string = format!("{}", user_limit);
        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "+l".to_string(),
            additional_keyword: Some(user_limit_as_string),
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        let previous_user_limit = channel.user_limit;
        let response = ModeMessage::change_user_limit(&mut channel, &msg);
        assert_eq!(channel.user_limit, previous_user_limit);
        assert!(response.is_err());
    }

    #[test]
    fn set_channel_without_user_limit() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "+l".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        let previous_user_limit = channel.user_limit;
        let response = ModeMessage::change_user_limit(&mut channel, &msg);
        assert_eq!(channel.user_limit, previous_user_limit);
        assert!(response.is_err());
    }

    #[test]
    fn make_user_able_to_speak_on_moderated_channel() {
        let nick = "user1";
        let nick2 = "user2".to_string();
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        channel.add(&nick2);
        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "+v".to_string(),
            additional_keyword: Some(nick2.to_string()),
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        ModeMessage::change_moderated_mode(&mut channel, true);
        let response = ModeMessage::change_speak_permissions(&mut channel, &msg, true);
        assert!(response.is_ok());
        assert!(channel.moderated_speak_permission_clients.contains(&nick2));
    }

    #[test]
    fn make_user_not_being_able_to_speak_on_moderated_channel() {
        let nick = "user1";
        let nick2 = "user2".to_string();
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        channel.add(&nick2);
        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "-v".to_string(),
            additional_keyword: Some(nick2.to_string()),
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        ModeMessage::change_moderated_mode(&mut channel, true);
        let response = ModeMessage::change_speak_permissions(&mut channel, &msg, true);
        assert!(response.is_ok());
        assert!(channel.moderated_speak_permission_clients.contains(&nick2));
        let response = ModeMessage::change_speak_permissions(&mut channel, &msg, false);
        assert!(response.is_ok());
        assert!(!channel.moderated_speak_permission_clients.contains(&nick2));
    }

    #[test]
    fn change_channel_key() {
        let nick = "user1";
        let key = "first_key".to_string();
        let mut channel = Channel::new(Some(key.to_string()), nick, "test_channel".to_string());

        let new_key = "new_key".to_string();
        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "+k".to_string(),
            additional_keyword: Some(new_key.to_string()),
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        assert_eq!(channel.key, Some(key.to_string()));
        ModeMessage::change_key(&mut channel, &msg);
        assert_ne!(channel.key, Some(key.to_string()));
        assert_eq!(channel.key, Some(new_key.to_string()));
    }

    #[test]
    fn drop_channel_key() {
        let nick = "user1";
        let key = "first_key".to_string();
        let mut channel = Channel::new(Some(key.to_string()), nick, "test_channel".to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "+k".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        assert_eq!(channel.key, Some(key.to_string()));
        ModeMessage::change_key(&mut channel, &msg);
        assert_ne!(channel.key, Some(key.to_string()));
        assert_eq!(channel.key, None);
    }

    #[test]
    fn set_user_as_channel_operator() {
        let nick = "user1";
        let nick2 = "user2".to_string();
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        channel.add(&nick2);

        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "+o".to_string(),
            additional_keyword: Some(nick2.to_string()),
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        assert_eq!(channel.operators.len(), 1);
        let response = ModeMessage::change_operator_user_status(&mut channel, &msg, true);
        assert!(response.is_ok());
        assert_eq!(channel.operators.len(), 2);
    }

    #[test]
    fn take_away_user_channel_operator() {
        let nick = "user1";
        let nick2 = "user2".to_string();
        let mut channel = Channel::new(None, nick, "test_channel".to_string());
        channel.add(&nick2);

        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "+o".to_string(),
            additional_keyword: Some(nick2.to_string()),
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        assert_eq!(channel.operators.len(), 1);
        let response = ModeMessage::change_operator_user_status(&mut channel, &msg, true);
        assert!(response.is_ok());
        assert_eq!(channel.operators.len(), 2);

        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "-o".to_string(),
            additional_keyword: Some(nick2.to_string()),
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        let response = ModeMessage::change_operator_user_status(&mut channel, &msg, false);
        assert!(response.is_ok());
        assert_eq!(channel.operators.len(), 1);
        assert!(!channel.operators.contains(&nick2));
    }

    #[test]
    fn set_invalid_user_as_channel_operator() {
        let nick = "user1";
        let nick2 = "user2".to_string();
        let mut channel = Channel::new(None, nick, "test_channel".to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "+o".to_string(),
            additional_keyword: Some(nick2.to_string()),
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        assert_eq!(channel.operators.len(), 1);
        let response = ModeMessage::change_operator_user_status(&mut channel, &msg, true);
        assert!(response.is_err());
        assert_eq!(channel.operators.len(), 1);
    }

    #[test]
    fn set_non_existant_user_as_channel_operator() {
        let nick = "user1";
        let mut channel = Channel::new(None, nick, "test_channel".to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: "channel_name".to_string(),
            sub_commands: "+o".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
            is_broadcast: false,
            broadcast_sender: None,
        };
        assert_eq!(channel.operators.len(), 1);
        let response = ModeMessage::change_operator_user_status(&mut channel, &msg, true);
        assert!(response.is_err());
        assert_eq!(channel.operators.len(), 1);
    }
}
