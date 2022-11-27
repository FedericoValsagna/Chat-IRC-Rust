use crate::channel::Channel;
use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]

/// Struct to represent the MODE message. Used to change the mode of a user or channel
/// `name`: Its the name of the channel or username whose mode is to be changed.
/// `sub_command`: Its the string of commands that represents mode changes. Such as +p to make channel private or -o to make a user no longer an operator  
/// `additional_keyword`: If an additional parameter is needed (Like the number in which is to be changed the user limit of a channel) it is setted into this field.
/// `params`: the params of the given message  
pub struct ModeMessage {
    pub command: Command,
    pub name: String,
    pub sub_commands: String,
    pub additional_keyword: Option<String>,
    pub params: Vec<String>,
}

/// Trait to handle message writing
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

/// Trait on how to handle the message itself.
impl ModeMessage {
    pub fn handle_modemsg(handler: &mut ClientHandler, data: ModeMessage) {
        if let Some(channel_identifier_character) = data.name.chars().next() {
            if channel_identifier_character == '#' || channel_identifier_character == '&' {
                if let Ok(mut channels) = handler.channels.lock() {
                    if let Some(Some(channel)) = channels.get_mut(&data.name) {
                        if let Some(nickname) = &handler.client_connection.nickname {
                            if channel.members.contains(nickname){
                                if channel.operators.contains(nickname) {
                                    let response = ModeMessage::channel_mode(&data, channel);
                                    if let Some(response) = response {
                                        let response = ClientHandler::response_from(response.as_str());
                                        handler
                                            .logger
                                            .info_log("Logged ERROR for mode input".to_string());
                                        match handler.stream.write_all(response.as_bytes()) {
                                            Ok(_) => {}
                                            Err(e) => {
                                                println!("Error: {:?}", e);
                                            }
                                        }
                                    }
                                } else {
                                    let response = ClientHandler::response_from("ERR_CHANOPRIVSNEEDED");
                                    handler
                                        .logger
                                        .info_log("Logged ERROR for mode input".to_string());
                                    match handler.stream.write_all(response.as_bytes()) {
                                        Ok(_) => {}
                                        Err(e) => {
                                            println!("Error: {:?}", e);
                                        }
                                    }
                                }
                            } else {
                                let response = ClientHandler::response_from("ERR_NOTONCHANNEL");
                                    handler
                                        .logger
                                        .info_log("Logged ERROR for mode input".to_string());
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
                        handler
                            .logger
                            .info_log("Logged ERROR for mode input".to_string());
                        match handler.stream.write_all(response.as_bytes()) {
                            Ok(_) => {}
                            Err(e) => {
                                println!("Error: {:?}", e);
                            }
                        }
                    }
                }
            } else {
                if let Some(nickname) = &handler.client_connection.nickname {
                    if nickname != &data.name {
                        let response = ClientHandler::response_from("ERR_USERSDONTMATCH");
                        handler
                            .logger
                            .info_log("Logged ERROR for mode input".to_string());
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
                handler
                    .logger
                    .info_log("Logged ERROR for mode input".to_string());
                match handler.stream.write_all(response.as_bytes()) {
                    Ok(_) => {}
                    Err(e) => {
                        println!("Error: {:?}", e);
                    }
                }
            }
        } else {
            let response = ClientHandler::response_from("ERR_NEEDMOREPARAMS");
            handler
                .logger
                .info_log("Logged ERROR for mode input".to_string());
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
                return Some("ERR_UNKNOWNMODE".to_string());
            }
            let toggle_option = plus_minus_character == '+'; // Will be true if char is '+' and false if char is '-'
            let character_commands = &data.sub_commands[1..];
            for character_command in character_commands.chars() {
                println!("CHARACTER COMMAND: {:?}", character_command);
                match character_command {
                    'o' => {
                        if let Some(nickname) = data.additional_keyword.clone() {
                            if !channel.members.contains(&nickname) {
                                return Some("ERR_NOTONCHANNEL".to_string());
                            }
                            if toggle_option {
                                channel.operators.insert(nickname.to_string());
                            } else {
                                channel.operators.remove(&nickname);
                            }
                        } else {
                            return Some("ERR_NEEDMOREPARAMS".to_string());
                        }
                    }
                    'p' => {
                        println!("Channel now is private!");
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
                        if let Some(user_limit) = data.additional_keyword.clone() {
                            if let Ok(user_limit) = user_limit.parse::<i32>() {
                                // Check if new limit is below current user count
                                if (channel.members.len() as i32) > user_limit {
                                    return Some("ERR_INVALIDUSERLIMIT".to_string());
                                }
                                channel.user_limit = user_limit;
                            } else {
                                return Some("ERR_NEEDMOREPARAMS".to_string());
                            }
                        }
                    }
                    'v' => {
                        if let Some(nickname) = data.additional_keyword.clone() {
                            if !channel.members.contains(&nickname) {
                                return Some("ERR_NOTONCHANNEL".to_string());
                            }
                            if toggle_option {
                                channel
                                    .moderated_speak_permission_clients
                                    .insert(nickname.to_string());
                            } else {
                                channel.moderated_speak_permission_clients.remove(&nickname);
                            }
                        } else {
                            return Some("ERR_NEEDMOREPARAMS".to_string());
                        }
                    }
                    'k' => {
                        if let Some(new_password) = data.additional_keyword.clone() {
                            channel.key = Some(new_password.to_string());
                        } else {
                            channel.key = None;
                        }
                    }
                    _ => {
                        return Some("ERR_UNKNOWNMODE".to_string());
                    }
                }
            }
            None
        } else {
            Some("ERR_UNKNOWNMODE".to_string())
        }
    }
}

#[cfg(test)]
mod channel_tests {
    use std::{
        collections::HashMap,
        net::{TcpListener, TcpStream},
        sync::{Arc, Mutex},
    };

    use super::*;

    #[test]
    fn giving_operator_privileges() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8080").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8080").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();
        let username2 = "user2".to_string();

        let user = username.to_string();
        let mut channel = Channel::new(None, &user);
        channel.add(username2.as_str());
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }
        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+o".to_string(),
            additional_keyword: Some(username2.to_string()),
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert_eq!(channel.operators.len(), 1);
                assert!(channel.operators.contains(&username));
                assert!(!channel.operators.contains(&username2));
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert_eq!(channel.operators.len(), 2);
                assert!(channel.operators.contains(&username));
                assert!(channel.operators.contains(&username2));
            }
        }
    }

    #[test]
    fn taking_operator_privileges() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8081").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8081").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup

        let channel_name = "#channel".to_string();
        let username = "user1".to_string();
        let username2 = "user2".to_string();
        let user = username.to_string();
        let mut channel = Channel::new(None, &user);
        channel.add(username2.as_str());
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }
        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        // First we make the user2 an operator
        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+o".to_string(),
            additional_keyword: Some(username2.to_string()),
            params: Vec::<String>::new(),
        };

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        // Asserts assuring both are moderators
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert_eq!(channel.operators.len(), 2);
                assert!(channel.operators.contains(&username));
                assert!(channel.operators.contains(&username2));
            }
        }

        // Taking channel moderation away from user2
        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "-o".to_string(),
            additional_keyword: Some(username2.to_string()),
            params: Vec::<String>::new(),
        };
        ModeMessage::handle_modemsg(&mut client_handler, msg);

        // Asserts assuring only user1 is moderator
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert_eq!(channel.operators.len(), 1);
                assert!(channel.operators.contains(&username));
                assert!(!channel.operators.contains(&username2));
            }
        }
    }

    #[test]
    fn making_channel_private() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8082").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8082").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+p".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_private);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel.is_private);
            }
        }
    }

    #[test]
    fn making_channel_not_private() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8083").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8083").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+p".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_private);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel.is_private);
            }
        }

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "-p".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_private);
            }
        }
    }

    #[test]
    fn making_channel_secret() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8084").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8084").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+s".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_secret);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel.is_secret);
            }
        }
    }

    #[test]
    fn making_channel_not_secret() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8085").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8085").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+s".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_secret);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel.is_secret);
            }
        }

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "-s".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_secret);
            }
        }
    }

    #[test]
    fn making_channel_invite_only() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8086").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8086").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+i".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_invite_only);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel.is_invite_only);
            }
        }
    }

    #[test]
    fn making_channel_not_invite_only() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8087").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8087").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+i".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_invite_only);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel.is_invite_only);
            }
        }

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "-i".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_invite_only);
            }
        }
    }

    #[test]
    fn making_channel_topic_settable_by_opers_only() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8088").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8088").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+t".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_topic_settable_only_for_opers);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel.is_topic_settable_only_for_opers);
            }
        }
    }

    #[test]
    fn making_channel_not_topic_settable_by_opers_only() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8090").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8090").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+t".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_topic_settable_only_for_opers);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel.is_topic_settable_only_for_opers);
            }
        }

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "-t".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_topic_settable_only_for_opers);
            }
        }
    }

    #[test]
    fn making_channel_moderated() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8091").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8091").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+m".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_moderated);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel.is_moderated);
            }
        }
    }

    #[test]
    fn making_channel_not_moderated() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8092").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8092").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+m".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_moderated);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel.is_moderated);
            }
        }

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "-m".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel.is_moderated);
            }
        }
    }

    #[test]
    fn changing_channel_limit() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8093").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8093").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+l".to_string(),
            additional_keyword: Some("5".to_string()),
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert_eq!(channel.user_limit, 10);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert_eq!(channel.user_limit, 5);
            }
        }
    }

    #[test]
    fn giving_talking_privileges_on_moderated_channel() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8094").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8094").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();
        let username2 = "user2".to_string();

        let user = username.to_string();
        let mut channel = Channel::new(None, &user);
        channel.add(username2.as_str());
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }
        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        // Make channel moderated
        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+m".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        ModeMessage::handle_modemsg(&mut client_handler, msg);
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel
                    .moderated_speak_permission_clients
                    .contains(&username2));
                assert!(!channel.operators.contains(&username2));
            }
        }

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+v".to_string(),
            additional_keyword: Some(username2.to_string()),
            params: Vec::<String>::new(),
        };
        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel
                    .moderated_speak_permission_clients
                    .contains(&username2));
                assert!(!channel.operators.contains(&username2));
            }
        }
    }

    #[test]
    fn taking_talking_privileges_on_moderated_channel() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8095").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8095").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();
        let username2 = "user2".to_string();

        let user = username.to_string();
        let mut channel = Channel::new(None, &user);
        channel.add(username2.as_str());
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }
        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        // Make channel moderated
        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+m".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        ModeMessage::handle_modemsg(&mut client_handler, msg);
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel
                    .moderated_speak_permission_clients
                    .contains(&username2));
                assert!(!channel.operators.contains(&username2));
            }
        }

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+v".to_string(),
            additional_keyword: Some(username2.to_string()),
            params: Vec::<String>::new(),
        };
        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(channel
                    .moderated_speak_permission_clients
                    .contains(&username2));
                assert!(!channel.operators.contains(&username2));
            }
        }

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "-v".to_string(),
            additional_keyword: Some(username2.to_string()),
            params: Vec::<String>::new(),
        };
        ModeMessage::handle_modemsg(&mut client_handler, msg);

        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert!(!channel
                    .moderated_speak_permission_clients
                    .contains(&username2));
                assert!(!channel.operators.contains(&username2));
            }
        }
    }

    #[test]
    fn change_channel_key() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8096").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8096").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(None, &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "+k".to_string(),
            additional_keyword: Some("new_key".to_string()),
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert_eq!(channel.key, None);
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert_eq!(channel.key, Some("new_key".to_string()));
            }
        }
    }

    #[test]
    fn dropping_channel_key() {
        // Server setup
        let _listener = TcpListener::bind("0.0.0.0:8097").unwrap();
        let stream = TcpStream::connect("127.0.0.1:8097").unwrap();
        let channels: HashMap<String, Option<Channel>> = HashMap::new();
        let channels = Arc::new(Mutex::new(channels));

        // Message setup
        let channel_name = "#channel".to_string();
        let username = "user1".to_string();

        let user = username.to_string();
        let channel = Channel::new(Some("channel_key".to_string()), &user);
        {
            let mut channel_lock = channels.lock().unwrap();
            channel_lock.insert(channel_name.to_string(), Some(channel));
        }

        let mut client_handler = ClientHandler::new(stream, channels).unwrap();
        client_handler.client_connection.nickname = Some(username.to_string());

        let msg = ModeMessage {
            command: Command::Mode,
            name: channel_name.to_string(),
            sub_commands: "-k".to_string(),
            additional_keyword: None,
            params: Vec::<String>::new(),
        };
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert_eq!(channel.key, Some("channel_key".to_string()));
            }
        }

        ModeMessage::handle_modemsg(&mut client_handler, msg);
        {
            let mut channel_lock = client_handler.channels.lock().unwrap();
            if let Some(Some(channel)) = channel_lock.get_mut(&channel_name) {
                assert_eq!(channel.key, None);
            }
        }
    }
}
