use std::sync::{Arc, Mutex};

use gtk::{glib, traits::WidgetExt, ApplicationWindow, Label};

use crate::{
    dcc::*,
    interface::{complementary_functions::*, interface_handler::InterfaceHandler},
    message::ServerMessage,
};

pub fn message_receiver_function(
    message: ServerMessage,
    client: Arc<Mutex<InterfaceHandler>>,
    dcc_main_connection_window: ApplicationWindow,
    dcc_main_save_file_window: ApplicationWindow,
    chat_history_label: Label,
) -> glib::Continue {
    match message {
        ServerMessage::PrivMsg(msg) => {
            if let Ok(mut client) = client.lock() {
                if is_dcc_msg(&msg.text) {
                    println!("msg.text is: {:?}", msg.text);
                    let message = unwrap_dcc_message(&msg.text);
                    let dcc_type = &message.split(' ').collect::<Vec<&str>>()[..2].join(" ");
                    println!("DCCTYPE IS: {:?}", dcc_type);
                    if let Some(dcc_type) = get_type(dcc_type) {
                        match dcc_type {
                            DccTypes::CHAT => {
                                let message = message.split(' ').collect::<Vec<&str>>();
                                client.address_to_dcc =
                                    Some(format!("{}:{}", message[3], message[4]));
                                client.nickname_to_dcc = Some(msg.params[0].clone());
                                dcc_main_connection_window.show();
                            }
                            DccTypes::SEND(_) => {
                                let message = message.split(' ').collect::<Vec<&str>>();
                                client.address_to_dcc =
                                    Some(format!("{}:{}", message[3], message[4]));
                                client.file_size = Some(message[5].parse::<usize>().unwrap());
                                client.file_path = Some(message[2].to_owned());
                                dcc_main_save_file_window.show();
                            }
                            DccTypes::CLOSE => {
                                let sender_nick = msg.params[0].clone();
                                //TODO: Also close the IMAGE CHANNEL
                                if let Some(sender) = client.private_chat_channels.get(&sender_nick)
                                {
                                    sender.send("DCC CLOSE".to_string()).unwrap();
                                }
                            }
                            DccTypes::RESUME(_) => {}
                        }
                    }
                } else if msg.channel_receivers.is_empty() {
                    let parameters = msg.params;
                    let sender = &parameters[0];
                    let message = msg.text;
                    client.update_chat(&sender.to_string(), &message, &sender.to_string());
                    if let Some(current_selected_chat) = client.get_current_selected_chat() {
                        if &current_selected_chat == sender {
                            let line_to_write = format!("{}: {}", sender, message);
                            update_viewport(&chat_history_label, &line_to_write);
                        }
                    }
                } else if let Some(my_nickname) = client.get_nickname() {
                    let parameters = msg.params;
                    let channel = &parameters[0];
                    let sender = &parameters[1];
                    let message = &parameters[2..].join(" ");

                    if &my_nickname == sender {
                        return glib::Continue(true);
                    }
                    if let Some(current_selected_chat) = client.get_current_selected_chat() {
                        if &current_selected_chat == channel {
                            let line_to_write = format!("{}: {}", sender, message);
                            update_viewport(&chat_history_label, &line_to_write);
                        }
                    }
                    client.update_chat(
                        &sender.to_string(),
                        &message.to_string(),
                        &channel.to_string(),
                    );
                }
            }
        }
        ServerMessage::Notice(msg) => {
            if let Ok(mut client) = client.lock() {
                let parameters = msg.params;
                let sender = &parameters[0];
                let message = msg.text;
                client.update_chat(&sender.to_string(), &message, &sender.to_string());
                if let Some(current_selected_chat) = client.get_current_selected_chat() {
                    if &current_selected_chat == sender {
                        let line_to_write = format!("{}: {}", sender, message);
                        update_viewport(&chat_history_label, &line_to_write);
                    }
                }
            }
        }
        ServerMessage::Quit(msg) => {
            if let Ok(mut client_clone_lock) = client.lock() {
                let parameters = msg.params;
                let sender = &parameters[0];
                let message = &parameters[1..].join(" ");
                client_clone_lock.update_chat(&sender.to_string(), message, &sender.to_string());
                if let Some(current_selected_chat) = client_clone_lock.get_current_selected_chat() {
                    if &current_selected_chat == sender {
                        let line_to_write = format!("{}: {}", sender, message);
                        update_viewport(&chat_history_label, &line_to_write);
                    }
                }
            }
        }
        _ => {
            println!("Message received from server is not being parsed correctly");
        }
    }
    glib::Continue(true)
}
