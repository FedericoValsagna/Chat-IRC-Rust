use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::parser;
use crate::parser::command::Command;
use crate::utils::constants::{
    ERR_CHANOPRIVSNEEDED, ERR_NEEDMOREPARAMS, ERR_NOSUCHNICK, ERR_NOTONCHANNEL, RPL_INVITING,
};
use crate::{channel::Channel, message::Message};
use std::io::Write;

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
        handler: &mut ClientHandler,
        data: InviteMessage,
    ) -> bool {
        let mut channels_lock = handler.channels.lock().unwrap();

        if InviteMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            handler.logger.error_log(
                &error,
                format!("Logged {} for invite input", ERR_NEEDMOREPARAMS),
            );
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        let clients_lock = clients.lock().unwrap();

        if let Some(client_inviter_nickname) = &handler.client_connection.nickname {
            if !clients_lock.contains_key(client_inviter_nickname) {
                let error = ClientHandler::response_from(ERR_NOSUCHNICK);
                handler.logger.error_log(
                    &error,
                    format!("Logged {} for invite input", ERR_NOSUCHNICK),
                );
                handler.stream.write_all(error.as_bytes()).unwrap();
                return false;
            }
        } else {
            let error = ClientHandler::response_from(ERR_NOSUCHNICK);
            handler.logger.error_log(
                &error,
                format!("Logged {} for invite input", ERR_NOSUCHNICK),
            );
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        if !clients_lock.contains_key(&data.nickname) {
            let error = ClientHandler::response_from(ERR_NOSUCHNICK);
            handler.logger.error_log(
                &error,
                format!("Logged {} for invite input", ERR_NOSUCHNICK),
            );
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
            if let Some(client_inviter_nickname) = &handler.client_connection.nickname {
                if !channel.members.contains(client_inviter_nickname) {
                    let error = ClientHandler::response_from(ERR_NOTONCHANNEL);
                    handler.logger.error_log(
                        &error,
                        format!("Logged {} for invite input", ERR_NOTONCHANNEL),
                    );
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }

                if channel.is_invite_only && !channel.operators.contains(client_inviter_nickname) {
                    let error = ClientHandler::response_from(ERR_CHANOPRIVSNEEDED);
                    handler.logger.error_log(
                        &error,
                        format!("Logged {} for invite input", ERR_CHANOPRIVSNEEDED),
                    );
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }
                if channel.members.contains(&data.nickname) {
                    let error = ClientHandler::response_from(ERR_NOTONCHANNEL);
                    handler.logger.error_log(
                        &error,
                        format!("Logged {} for invite input", ERR_NOTONCHANNEL),
                    );
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }

                handler
                    .logger
                    .info_log("ADDING TO EXISTING CHANNELS".to_string());

                channel
                    .pending_invited_members
                    .insert(data.nickname.to_string());
                let res = ClientHandler::response_from(RPL_INVITING);
                handler.stream.write_all(res.as_bytes()).unwrap();
                handler
                    .logger
                    .info_log("Logged INFO for invite input".to_string());
                return false;
            } else {
                let error = ClientHandler::response_from(ERR_NOSUCHNICK);
                handler.logger.error_log(
                    &error,
                    format!("Logged {} for invite input", ERR_NOSUCHNICK),
                );
                handler.stream.write_all(error.as_bytes()).unwrap();
                return false;
            }
        } else {
            // If channel doesn't exists first it creates it. Particularly with the invite only tag
            let mut new_channel = Channel::new(None, &data.nickname);
            new_channel.is_invite_only = true;

            channels_lock.insert(data.channel.clone(), Some(new_channel));

            // Then it invites the person to it.
            if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
                channel
                    .pending_invited_members
                    .insert(data.nickname.to_string());
                let res = ClientHandler::response_from(RPL_INVITING);
                handler.stream.write_all(res.as_bytes()).unwrap();
                handler
                    .logger
                    .info_log(format!("Logged {} for invite input", RPL_INVITING));
                return false;
            }
        }
        true
    }
}
