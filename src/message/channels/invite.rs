use crate::client_handler::handler_client::{ClientHandler, ClientMap};
use crate::parser::command::Command;
use crate::parser;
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
    
    //can't replace the message replies due to difficulties with handler ownership
    //
    //pub fn compose_error_msg(msg_to_send: usize, handler: &mut ClientHandler) {
    //    let response;
    //    match msg_to_send {
    //        0 => response = ClientHandler::response_from("RPL_INVITING"),
    //        1 => response = ClientHandler::response_from("ERR_NEEDMOREPARAMS"),
    //        2 => response = ClientHandler::response_from("ERR_NOSUCHNICK"),
    //        3 => response = ClientHandler::response_from("ERR_NOTONCHANNEL"),
    //        4 => response = ClientHandler::response_from("ERR_CHANOPRIVSNEEDED"),
    //        5 => response = ClientHandler::response_from("ERR_USERONCHANNEL"),
    //        _ => response = ClientHandler::response_from("MISSING_ERR")
    //    }
    //    handler.stream.write_all(response.as_bytes()).unwrap();
    //}

    pub fn handle_invitemsg(
        clients: &ClientMap,
        handler: &mut ClientHandler,
        data: InviteMessage,
    ) -> bool {
        let mut channels_lock = handler.channels.lock().unwrap();

        if InviteMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        let clients_lock = clients.lock().unwrap();

        println!("Client's list is : {:?}", clients_lock.keys());
        if let Some(client_inviter_nickname) = &handler.client_connection.nickname {
            if !clients_lock.contains_key(client_inviter_nickname) {
                let error = ClientHandler::response_from("ERR_NOSUCHNICK");
                handler.stream.write_all(error.as_bytes()).unwrap();
                return false;
            }
        } else {
            let error = ClientHandler::response_from("ERR_NOSUCHNICK");
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        if !clients_lock.contains_key(&data.nickname) {
            let error = ClientHandler::response_from("ERR_NOSUCHNICK");
            handler.stream.write_all(error.as_bytes()).unwrap();
            return false;
        }
        if let Some(option_channel) = channels_lock.get_mut(&data.channel) {
            if let Some(channel) = option_channel {
                println!("CHANNEL: {:?}", channel.members);
                if let Some(client_inviter_nickname) = &handler.client_connection.nickname {
                    if !channel.members.contains(client_inviter_nickname) {
                        let error = ClientHandler::response_from("ERR_NOTONCHANNEL");
                        handler.stream.write_all(error.as_bytes()).unwrap();
                        return false;
                    }
                } else {
                    let error = ClientHandler::response_from("ERR_NOSUCHNICK");
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }
                if channel.is_invite_only {
                    if let Some(false) = handler.client_connection.is_operator {
                        let error = ClientHandler::response_from("ERR_CHANOPRIVSNEEDED");
                        handler.stream.write_all(error.as_bytes()).unwrap();
                        return false;
                    }
                }
                if channel.members.contains(&data.nickname) {
                    let error = ClientHandler::response_from("ERR_USERONCHANNEL");
                    handler.stream.write_all(error.as_bytes()).unwrap();
                    return false;
                }

                println!("ADDING TO EXISTING CHANNELS");

                channel.add(&data.nickname);
                let res_msg = "RPL_INVITING";
                let res = ClientHandler::response_from(res_msg);
                handler.stream.write_all(res.as_bytes()).unwrap();
                return false;
            } else {
                println!("CREATING NONEXISTANT CHANNEL");

                channels_lock.insert(
                    data.channel.clone(),
                    Some(Channel::new(None, data.channel.clone(), false)),
                );

                println!("Current channels: {:?}", channels_lock.keys());

                if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
                    if let Some(nickname) = &handler.client_connection.nickname {
                        channel.add(nickname);
                    }
                    channel.add(&data.nickname);

                    println!(
                        "Usuarios del canal {:?}  => {:?}",
                        data.channel, channel.members
                    );

                    let res_msg = "RPL_INVITING";
                    let res = ClientHandler::response_from(res_msg);
                    handler.stream.write_all(res.as_bytes()).unwrap();
                    return false;
                }
            }
        } else {
            println!("Creating channel because it does not exist 2");

            channels_lock.insert(
                data.channel.clone(),
                Some(Channel::new(None, data.channel.clone(), false)),
            );

            println!("Canales actuales: {:?}", channels_lock.keys());

            if let Some(Some(channel)) = channels_lock.get_mut(&data.channel) {
                if let Some(nickname) = &handler.client_connection.nickname {
                    channel.add(nickname);
                }
                channel.add(&data.nickname);

                println!(
                    "Usuarios del canal {:?}  => {:?}",
                    data.channel, channel.members
                );

                let res_msg = "RPL_INVITING";
                let res = ClientHandler::response_from(res_msg);
                handler.stream.write_all(res.as_bytes()).unwrap();
                return false;
            }
        }
        true
    }
}
