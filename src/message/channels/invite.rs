use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::logger::Logger;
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
            Self::log_need_more_params(&mut handler.logger, &error);
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        let clients_lock = clients.lock().unwrap();

        if let Some(client_inviter_nickname) = &handler.client_connection.nickname {
            if !clients_lock.contains_key(client_inviter_nickname) {
                let error = ClientHandler::response_from(ERR_NOSUCHNICK);
                Self::log_no_such_nick(&mut handler.logger, &error);
                handler.stream.write_all(error.as_bytes()).unwrap();
                return false;
            }
        } else {
            let error = ClientHandler::response_from(ERR_NOSUCHNICK);
            Self::log_no_such_nick(&mut handler.logger, &error);
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        if !clients_lock.contains_key(&data.nickname) {
            let error = ClientHandler::response_from(ERR_NOSUCHNICK);
            Self::log_no_such_nick(&mut handler.logger, &error);
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
            if let Some(client_inviter_nickname) = &handler.client_connection.nickname {
                if !channel.members.contains(client_inviter_nickname) {
                    let error = ClientHandler::response_from(ERR_NOTONCHANNEL);
                    Self::log_not_on_channel(&mut handler.logger, &error);
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }

                if channel.is_invite_only && !channel.operators.contains(client_inviter_nickname) {
                    let error = ClientHandler::response_from(ERR_CHANOPRIVSNEEDED);
                    Self::log_oper_priv_needed(&mut handler.logger, &error);
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }
                if channel.members.contains(&data.nickname) {
                    let error = ClientHandler::response_from(ERR_NOTONCHANNEL);
                    Self::log_not_on_channel(&mut handler.logger, &error);
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }

                Self::log_add_existing_chan(&mut handler.logger);

                channel
                    .pending_invited_members
                    .insert(data.nickname.to_string());
                let res = ClientHandler::response_from(RPL_INVITING);
                handler.stream.write_all(res.as_bytes()).unwrap();
                Self::log_invite_sent(&mut handler.logger);
                return false;
            } else {
                let error = ClientHandler::response_from(ERR_NOSUCHNICK);
                Self::log_no_such_nick(&mut handler.logger, &error);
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
                Self::log_inviting(&mut handler.logger);
                return false;
            }
        }
        true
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
    
    fn log_oper_priv_needed(logger: &mut Logger, error: &String) {
        logger.error_log(
            error,
            format!("Logged {} for invite input", ERR_CHANOPRIVSNEEDED),
        );
    }
    
    fn log_not_on_channel(logger: &mut Logger, error: &String) {
        logger.error_log(
            error,
            format!("Logged {} for invite input", ERR_NOTONCHANNEL),
        );
    }
    
    fn log_no_such_nick(logger: &mut Logger, error: &String) {
        logger.error_log(
            error,
            format!("Logged {} for invite input", ERR_NOSUCHNICK),
        );
    }
    
    fn log_need_more_params(logger: &mut Logger, error: &String) {
        logger.error_log(
            error,
            format!("Logged {} for invite input", ERR_NEEDMOREPARAMS),
        );
    }
    
}