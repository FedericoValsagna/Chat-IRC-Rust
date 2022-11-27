use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::parser;
use crate::parser::command::Command;
use crate::{channel::Channel, message::Message};
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct InviteMessage {
    pub command: Command,
    pub nickname: String,
    pub channel: String,
    pub params: Vec<String>,
}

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
    pub fn handle_invitemsg(
        clients: &ClientMap,
        handler: &mut ClientHandler,
        data: InviteMessage,
    ) -> bool {
        let mut channels_lock = handler.channels.lock().unwrap();

        if InviteMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            handler
                .logger
                .error_log(&error, "Logged ERROR for invite input".to_string());
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        let clients_lock = clients.lock().unwrap();

        if let Some(client_inviter_nickname) = &handler.client_connection.nickname {
            if !clients_lock.contains_key(client_inviter_nickname) {
                let error = ClientHandler::response_from("ERR_NOSUCHNICK");
                handler
                    .logger
                    .error_log(&error, "Logged ERROR for invite input".to_string());
                handler.stream.write_all(error.as_bytes()).unwrap();
                return false;
            }
        } else {
            let error = ClientHandler::response_from("ERR_NOSUCHNICK");
            handler
                .logger
                .error_log(&error, "Logged ERROR for invite input".to_string());
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        if !clients_lock.contains_key(&data.nickname) {
            let error = ClientHandler::response_from("ERR_NOSUCHNICK");
            handler
                .logger
                .error_log(&error, "Logged ERROR for invite input".to_string());
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
            // YA EXISTE EL CANAL
            if let Some(client_inviter_nickname) = &handler.client_connection.nickname {
                if !channel.members.contains(client_inviter_nickname) {
                    let error = ClientHandler::response_from("ERR_NOTONCHANNEL");
                    handler
                        .logger
                        .error_log(&error, "Logged ERROR for invite input".to_string());
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }

                if channel.is_invite_only && !channel.operators.contains(client_inviter_nickname) {
                    let error = ClientHandler::response_from("ERR_CHANOPRIVSNEEDED");
                    handler
                        .logger
                        .error_log(&error, "Logged ERROR for invite input".to_string());
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }
                if channel.members.contains(&data.nickname) {
                    let error = ClientHandler::response_from("ERR_USERONCHANNEL");
                    handler
                        .logger
                        .error_log(&error, "Logged ERROR for invite input".to_string());
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }

                handler
                    .logger
                    .info_log("ADDING TO EXISTING CHANNELS".to_string());

                channel
                    .pending_invited_members
                    .insert(data.nickname.to_string());
                let res_msg = "RPL_INVITING";
                let res = ClientHandler::response_from(res_msg);
                handler.stream.write_all(res.as_bytes()).unwrap();
                handler
                    .logger
                    .info_log("Logged INFO for invite input".to_string());
                return false;
            } else {
                let error = ClientHandler::response_from("ERR_NOSUCHNICK");
                handler
                    .logger
                    .error_log(&error, "Logged ERROR for invite input".to_string());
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

                let res_msg = "RPL_INVITING";
                let res = ClientHandler::response_from(res_msg);
                handler.stream.write_all(res.as_bytes()).unwrap();
                handler
                    .logger
                    .info_log("Logged INFO for invite input".to_string());
                return false;
            }
        }
        true
    }
}
