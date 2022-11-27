use crate::client_handler::client::ClientMap;
use crate::client_handler::handler_client::ClientHandler;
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
        if let Some(option_channel) = channels_lock.get_mut(&data.channel) {
            if let Some(channel) = option_channel {
                if let Some(client_inviter_nickname) = &handler.client_connection.nickname {
                    if !channel.members.contains(client_inviter_nickname) {
                        let error = ClientHandler::response_from("ERR_NOTONCHANNEL");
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
                if channel.is_invite_only {
                    if let Some(false) = handler.client_connection.is_operator {
                        let error = ClientHandler::response_from("ERR_CHANOPRIVSNEEDED");
                        handler
                            .logger
                            .error_log(&error, "Logged ERROR for invite input".to_string());
                        handler.stream.write_all(error.as_bytes()).unwrap();
                        return false;
                    }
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

                channel.add(&data.nickname);
                let res_msg = "RPL_INVITING";
                let res = ClientHandler::response_from(res_msg);
                handler.stream.write_all(res.as_bytes()).unwrap();
                handler
                    .logger
                    .info_log("Logged INFO for invite input".to_string());
                return false;
            } else {
                handler
                    .logger
                    .info_log("CREATING NONEXISTANT CHANNEL".to_string());

                channels_lock.insert(
                    data.channel.clone(),
                    Some(Channel::new(None, data.channel.clone(), false)),
                );

                if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
                    if let Some(nickname) = &handler.client_connection.nickname {
                        channel.add(nickname);
                    }
                    channel.add(&data.nickname);

                    let res_msg = "RPL_INVITING";
                    let res = ClientHandler::response_from(res_msg);
                    handler.stream.write_all(res.as_bytes()).unwrap();
                    handler
                        .logger
                        .info_log("Logged INFO for invite input".to_string());
                    return false;
                }
            }
        } else {
            channels_lock.insert(
                data.channel.clone(),
                Some(Channel::new(None, data.channel.clone(), false)),
            );

            if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
                if let Some(nickname) = &handler.client_connection.nickname {
                    channel.add(nickname);
                }
                channel.add(&data.nickname);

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
