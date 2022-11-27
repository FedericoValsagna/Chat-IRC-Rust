use crate::channel::Channel;
use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct ModeMessage {
    pub command: Command,
    pub name: String,
    pub sub_commands: String,
    pub additional_keyword: Option<String>,
    pub params: Vec<String>,
}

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

impl ModeMessage {
    pub fn handle_modemsg(handler: &mut ClientHandler, data: ModeMessage) {
        if let Some(channel_identifier_character) = data.name.chars().next() {
            if channel_identifier_character == '#' {
                if let Ok(mut channels) = handler.channels.lock() {
                    if let Some(Some(channel)) = channels.get_mut(&data.name) {
                        if let Some(nickname) = &handler.client_connection.nickname {
                            if channel.operators.contains(nickname) {
                                let response = ModeMessage::channel_mode(&data, channel);
                                if let Some(response) = response {
                                    let response =
                                        ClientHandler::response_from(response.as_str());
                                    match handler.stream.write_all(response.as_bytes()) {
                                        Ok(_) => {}
                                        Err(e) => {
                                            println!("Error: {:?}", e);
                                        }
                                    }
                                }
                            } else {
                                let response =
                                    ClientHandler::response_from("ERR_CHANOPRIVSNEEDED");
                                match handler.stream.write_all(response.as_bytes()) {
                                    Ok(_) => {}
                                    Err(e) => {
                                        println!("Error: {:?}", e);
                                    }
                                }
                            }
                        }
                    } else {
                        let response = ClientHandler::response_from("ERR_NOSUCHCHANNEL");
                        match handler.stream.write_all(response.as_bytes()) {
                            Ok(_) => {}
                            Err(e) => {
                                println!("Error: {:?}", e);
                            }
                        }
                    }
                }
            } else if channel_identifier_character == '&' {
                // ??!?
            } else {
                if let Some(nickname) = &handler.client_connection.nickname {
                    if nickname != &data.name {
                        let response = ClientHandler::response_from("ERR_USERSDONTMATCH");
                        match handler.stream.write_all(response.as_bytes()) {
                            Ok(_) => {
                                return;
                            }
                            Err(e) => {
                                println!("Error: {:?}", e);
                            }
                        }
                    }
                    let response = ModeMessage::user_mode(handler, &data);
                    if let Some(response) = response {
                        let response = ClientHandler::response_from(response.as_str());
                        match handler.stream.write_all(response.as_bytes()) {
                            Ok(_) => {
                                return;
                            }
                            Err(e) => {
                                println!("Error: {:?}", e);
                            }
                        }
                    }
                }
                let response = ClientHandler::response_from("ERR_NOSUCHNICK");
                match handler.stream.write_all(response.as_bytes()) {
                    Ok(_) => {}
                    Err(e) => {
                        println!("Error: {:?}", e);
                    }
                }
            }
        } else {
            let response = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            match handler.stream.write_all(response.as_bytes()) {
                Ok(_) => {}
                Err(e) => {
                    println!("Error: {:?}", e);
                }
            }
        }
    }

    fn user_mode(handler: &mut ClientHandler, data: &ModeMessage) -> Option<String> {
        if let Some(plus_minus_character) = data.sub_commands.chars().next() {
            if !(plus_minus_character == '+' || plus_minus_character == '-') {
                // Mensaje invalido
                return Some("ERR_UNKNOWNMODE".to_string());
            }

            let toggle_option = plus_minus_character == '+'; // Will be true if char is '+' and false if char is '-'
            let character_commands = &data.sub_commands[1..];

            for character_command in character_commands.chars() {
                match character_command {
                    'i' => {
                        handler.client_connection.is_invisible = Some(toggle_option);
                    }
                    's' => {
                        handler.client_connection.is_server_notice_receiver = Some(toggle_option);
                    }
                    'o' => {
                        if plus_minus_character == '-' {
                            handler.client_connection.is_operator = Some(false);
                        }
                    }
                    _ => {
                        return Some("ERR_UNKNOWNMODE".to_string());
                    }
                }
            }
            return None;
        }
        // Error on parameter of commands
        Some("ERR_UNKNOWNMODE".to_string())
    }

    fn channel_mode(data: &ModeMessage, channel: &mut Channel) -> Option<String> {
        if let Some(plus_minus_character) = data.sub_commands.chars().next() {
            if !(plus_minus_character == '+' || plus_minus_character == '-') {
                // Mensaje invalido
                return Some("ERR_UNKNOWNMODE".to_string());
            }
            let toggle_option = plus_minus_character == '+'; // Will be true if char is '+' and false if char is '-'
            let character_commands = &data.sub_commands[1..];
            for character_command in character_commands.chars() {
                match character_command {
                    'o' => {
                        if let Some(additional_keyword) = data.additional_keyword.clone() {
                            if toggle_option {
                                channel.operators.insert(additional_keyword.to_string());
                            } else {
                                channel.operators.remove(&additional_keyword);
                            }
                        }
                    }
                    'p' => {
                        channel.is_private = toggle_option;
                    }
                    's' => {
                        channel.is_secret = toggle_option;
                    }
                    'i' => {
                        channel.is_invite_only = toggle_option;
                    }
                    't' => {
                        channel.is_topic_settable_only_for_opers = toggle_option;
                    }
                    'm' => {
                        channel.is_moderated = toggle_option;
                    }
                    'l' => {
                        if let Some(additional_keyword) = data.additional_keyword.clone() {
                            if let Ok(user_limit) = additional_keyword.parse::<i32>() {
                                // Check if new limit is below current user count
                                channel.user_limit = user_limit;
                            }
                        }
                    }
                    'b' => {
                        if let Some(additional_keyword) = data.additional_keyword.clone() {
                            if toggle_option {
                                channel.ban_masks.insert(additional_keyword.to_string());
                            } else {
                                channel.ban_masks.remove(&additional_keyword);
                            }
                        } else {
                            // List all banmasks
                        }
                    }
                    'v' => {
                        if let Some(additional_keyword) = data.additional_keyword.clone() {
                            if toggle_option {
                                channel
                                    .moderated_speak_permision_clients
                                    .insert(additional_keyword.to_string());
                            } else {
                                channel
                                    .moderated_speak_permision_clients
                                    .remove(&additional_keyword);
                            }
                        }
                    }
                    'k' => {
                        if let Some(additional_keyword) = data.additional_keyword.clone() {
                            // Also check if there are restrictions on keys
                            channel.key = Some(additional_keyword.to_string());
                        }
                    }
                    _ => {
                        // Mensaje invalido
                        return Some("ERR_UNKNOWNMODE".to_string());
                    }
                }
            }
        }
        // Error on parameter of commands
        Some("ERR_UNKNOWNMODE".to_string())
    }
}
