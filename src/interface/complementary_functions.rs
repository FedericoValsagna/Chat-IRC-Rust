use gtk::traits::WidgetExt;
use gtk::Label;
use gtk::{prelude::LabelExt, ApplicationWindow};
use std::collections::{HashMap, HashSet};

use crate::message::communication::priv_msg::PrivateMessage;

/// Receives a string containing a message from the server and returns a boolean which indicates if the message is of the type passed by the second parameter, such as ERROR ("ERR_") or REPLY ("RPL_").
pub fn is_message_a(response_type: &str, text: &String) -> bool {
    if text.len() < 4 {
        return false;
    }
    text[..4] == *response_type
}

/// Receives the nickname chosen by the user and returns a boolean validating it
pub fn is_a_valid_nickname(nickname: &str) -> bool {
    let nickname_length = nickname.chars().count();

    if !(nickname_length < 9 && nickname_length > 0) {
        return false;
    }

    !nickname.contains(' ')
}

/// Receives the ip chosen by the user and returns a boolean validating it
pub fn is_valid_ip_v4(ip_string: &str) -> bool {
    let ip_numbers_strings = ip_string.split('.').collect::<Vec<&str>>();

    if ip_numbers_strings.len() != 4 {
        return false;
    }

    for number_string in ip_numbers_strings {
        let number = match number_string.parse::<i32>() {
            Ok(converted_number) => converted_number,
            Err(_) => return false,
        };
        if !(0..=255).contains(&number) {
            return false;
        }
    }
    true
}

/// Receives the widget containing the chats and updates it, keeping the previous chat while adding the line sent in the second parameter
pub fn update_viewport(chat_history_label: &Label, line_to_write: &String) {
    let chat_until_now = &chat_history_label.text().to_string();
    let new_chat = chat_until_now.to_owned() + "\n" + line_to_write;
    chat_history_label.set_label(&new_chat);
}

/// Receives the widget containing the chats and replaces it with the chat sent in the second parameter
pub fn set_chat_on_label(chat_label: &Label, chat_to_write: &String) {
    chat_label.set_label(&chat_to_write.to_string());
}

/// Receives a string which contains the LIST reply without the reply keyword and returns a vector of strings with the names of the channels
pub fn get_channels_from_list_message(message: &str) -> Vec<String> {
    let mut channel_names = Vec::<String>::new();

    let channels = message.split('|');
    for channel in channels {
        let properties = channel.split(':').collect::<Vec<&str>>();
        channel_names.push(properties[0].to_string());
    }

    channel_names.sort();
    channel_names
}

/// Receives a vector of strings which contains the NAMES reply, used when NAMES is given a channel and doesn't list all available channels.
/// Splitted by spacebar without the reply keyword and returns the nicknames of the
/// members of the channel sorted alphabetically.
pub fn get_users_from_names_message(
    string_vector: &[String],
    own_nickname: &String,
) -> Vec<String> {
    let mut users = Vec::<String>::new();

    for word in string_vector {
        if word == own_nickname {
            continue;
        }
        users.push(word.to_string());
    }
    users.sort();
    users
}

/// Receives a vector of strings which contains the NICKNAMES reply, splitted by spacebar without the reply keyword.
/// Returns the list of nicknames sorted alphabetically
pub fn get_users_from_nicknames_message(
    string_vector: &[String],
    own_nickname: &String,
) -> Vec<String> {
    let mut users = Vec::<String>::new();

    for word in string_vector {
        if word == own_nickname {
            continue;
        }
        users.push(word.to_string());
    }
    users.sort();
    users
}

/// Receives a string which contains the NAMES reply without the reply keyword and returns a vector of strings with the channels in which the user is a part of.
pub fn client_is_member_channels(message: String, client_nickname: &str) -> Vec<String> {
    let mut channels = HashSet::new();
    let channels_info = message.split('|').collect::<Vec<&str>>();

    for channel_info in channels_info {
        let parameters = channel_info.split(' ').collect::<Vec<&str>>();
        let parameters = clear_empty_parameters(&parameters);
        if parameters.len() < 2 {
            continue;
        }

        let channel_name = &parameters[0];
        let nicks = &parameters[1..];
        for nick in nicks {
            if nick == client_nickname {
                channels.insert(channel_name.to_string());
            }
        }
    }
    let mut channels = channels.drain().collect::<Vec<String>>();
    channels.sort();
    channels
}

/// Receives a string which contains the NAMES reply without the reply keyword and returns a vector of strings with the channels that the client isn't part of and they are joinable
pub fn joinable_channels(message: String, client_nickname: &str) -> Vec<String> {
    // Todo: Filter private channels

    let mut channels = HashSet::new();
    let channels_info = message.split('|').collect::<Vec<&str>>();

    for channel_info in channels_info {
        let parameters = channel_info.split(' ').collect::<Vec<&str>>();
        let parameters = clear_empty_parameters(&parameters);
        if parameters.is_empty() {
            continue;
        }

        let channel_name = &parameters[0];
        if parameters.len() < 2 {
            channels.insert(channel_name.to_string());
        }
        let nicks = &parameters[1..];
        if !nicks.contains(&client_nickname.to_string()) {
            channels.insert(channel_name.to_string());
        }
    }
    let mut channels = channels.drain().collect::<Vec<String>>();
    channels.sort();
    channels
}

/// Receives a vector of strings and returns a new vector which contains the same values without the empty strings.
pub fn clear_empty_parameters(parameters: &Vec<&str>) -> Vec<String> {
    let mut filtered_parameters = Vec::<String>::new();
    for parameter in parameters {
        if parameter != &"" {
            filtered_parameters.push(parameter.to_string());
        }
    }

    filtered_parameters
}

pub fn parse_list_reply(message: String) -> String {
    let mut response = "Channels list\n".to_string();
    let message = message.replace(":|", "|");
    let message = message.replace('|', "\n");
    let message = message.replace(':', ": ");
    let message = message.replace("-PRV", " (Private channel)");
    response += &message;
    if response.ends_with(": ") {
        response = response[..response.len() - 2].to_string();
    }
    response
}

/// Returns a hashmap in which the keys are the available commands and the values are the number of the least parameters needed for the command
pub fn valid_commands() -> HashMap<String, usize> {
    let mut valid_commands = HashMap::<String, usize>::new();
    valid_commands.insert("OPER".to_string(), 2);
    valid_commands.insert("MODE".to_string(), 2);
    valid_commands.insert("QUIT".to_string(), 0);
    valid_commands.insert("NOTICE".to_string(), 2);
    valid_commands.insert("PART".to_string(), 1);
    valid_commands.insert("KICK".to_string(), 2);
    valid_commands.insert("AWAY".to_string(), 0);
    valid_commands.insert("LIST".to_string(), 0);
    valid_commands.insert("TOPIC".to_string(), 1);
    valid_commands.insert("WHOIS".to_string(), 1);
    valid_commands.insert("SQUIT".to_string(), 2);
    valid_commands.insert("INVITE".to_string(), 2);
    valid_commands
}

pub fn is_peer_to_peer_request(msg: &PrivateMessage) -> bool {
    if msg.params.len() < 2 {
        return false;
    }
    let binding = msg.params[1..].join(" ");
    let x = binding.as_bytes();
    if x.is_empty() {
        false
    } else {
        let n = x.len();
        x[0] == 1 && x[n - 1] == 1
    }
}

pub fn show_error(error_msg: &str, error_window: &ApplicationWindow, error_label: &Label) {
    error_label.set_label(error_msg);
    error_window.show();
}
