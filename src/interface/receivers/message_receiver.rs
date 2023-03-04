use std::{
    fs,
    sync::{Arc, Mutex},
};

use gtk::{glib, traits::{WidgetExt, LabelExt, GtkWindowExt, ButtonExt}, ApplicationWindow, Label, Application, prelude::BuilderExtManual, Button};

use crate::{
    dcc::*,
    interface::{complementary_functions::*, interface_handler::{InterfaceHandler, self}},
    message::ServerMessage,
};

pub fn message_receiver_function(
    message: ServerMessage,
    client: Arc<Mutex<InterfaceHandler>>,
    dcc_main_connection_window: ApplicationWindow,
    dcc_main_save_file_window: ApplicationWindow,
    dcc_main_downloading_window: ApplicationWindow,
    chat_history_label: Label,
    application: Application,
    dcc_porcentage_label: Label,
) -> glib::Continue {
    let client_clone = client.clone();
    match message {
        ServerMessage::PrivMsg(msg) => {
            if let Ok(mut client) = client.lock() {
                if is_dcc_msg(&msg.text) {
                    let message = unwrap_dcc_message(&msg.text);
                    let dcc_type = &message.split(' ').collect::<Vec<&str>>()[..2].join(" ");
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
                                if let Some((path, ip, port, size)) =
                                    parse_dcc_send(message.to_string())
                                {
                                    let nickname = msg.params[0].to_string();
                                    client.nick_sending_file = Some(nickname.to_string());
                                    let address = format!("{}:{}", ip, port);
                                    let client_data = DccSendData {
                                        ip,
                                        port,
                                        address: address.to_string(),
                                        sender_file_path: path.to_string(),
                                        own_file_path: None,
                                        file_size: size,
                                    };
                                    client.dcc_send_data.insert(nickname, client_data);
                                    client.address_to_dcc = Some(address);
                                    client.file_size = Some(size);
                                    client.file_path = Some(path);
                                    dcc_main_save_file_window.show();
                                };
                            }
                            DccTypes::CLOSE => {
                                let sender_nick = msg.params[0].clone();
                                if let Some(sender) = client.private_chat_channels.get(&sender_nick)
                                {
                                    sender.send("DCC CLOSE".to_string()).unwrap();
                                }
                            }
                            DccTypes::RESUME(_) => {
                                if let Some((sender_path, port, position, file_size)) =
                                    parse_dcc_resume(message.to_string())
                                {
                                    client.start_dcc_resume(sender_path, port, file_size, position);
                                }
                            }
                            DccTypes::ACCEPT => {
                                let nickname = &msg.params[0];

                                if let Some(dcc_client_info) = client.dcc_send_data.get(nickname) {
                                    let address = dcc_client_info.address.to_string();
                                    let own_file_path =
                                        dcc_client_info.own_file_path.as_ref().unwrap().clone();
                                    let whole_file_size = dcc_client_info.file_size;
                                    let file_position =
                                        fs::metadata(&own_file_path).unwrap().len() as u64;
                                    if let Some(receiver) = client.dcc_accept(
                                        address,
                                        own_file_path,
                                        whole_file_size,
                                        file_position,
                                    ) {
                                        let nickname = nickname.clone();
                                        receiver.attach(None, glib::clone!(@weak client_clone => @default-return glib::Continue(false), move |message| {
                                            if message == "DCC RESUME" {
                                                // if let Ok(mut client) = client_clone.lock() {
                                                //     let nick = nickname.to_string();
                                                //     if let Some(sender_data) = client.dcc_send_data.get(&nick) {
                                                //         let port = sender_data.port.to_string();
                                                //         let sender_file_path = sender_data.sender_file_path.to_string();
                                                //         if let Ok(metadata) = fs::metadata(sender_data.own_file_path.as_ref().unwrap()) {
                                                //             let file_pos = metadata.len() as usize;
                                                //             let message = interface_handler::build_dcc_resume_msg(nick, sender_file_path, port, &file_pos);
                                                //             client.msg(&message, &chat_history_label);
                                                //         }
                                                //     }
                                                //     create_resume_window(&application, nickname.clone(), client_clone.clone(), chat_history_label.clone());
                            
                                                //     dcc_main_downloading_window.hide();
                                                //     return glib::Continue(false);   
                                                // }
                                                    create_resume_window(&application, nickname.clone(), client_clone.clone(), chat_history_label.clone());
                                                    dcc_main_downloading_window.hide();
                                                    return glib::Continue(false);   
                                            }
                                            let text = format!("{}%", message);
                                            dcc_porcentage_label.set_text(&text);
                                            if message == "100" {
                                                dcc_main_downloading_window.hide();
                                            }
                                            glib::Continue(true)
                                        }));
                                    };
                                }
                            }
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
            };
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

pub fn parse_dcc_send(msg: String) -> Option<(String, String, String, usize)> {
    let mut msg = msg.split(' ');
    msg.next();
    msg.next();
    let mut msg = msg.collect::<Vec<&str>>();
    let size = msg.pop()?;
    let port = msg.pop()?;
    let ip = msg.pop()?;
    let path = msg.join(" ");
    if let Ok(size) = size.parse::<usize>() {
        Some((path, ip.to_string(), port.to_string(), size))
    } else {
        None
    }
}

pub fn parse_dcc_resume(msg: String) -> Option<(String, String, usize, usize)> {
    let mut msg = msg.split(' ');
    msg.next();
    msg.next();
    let mut msg = msg.collect::<Vec<&str>>();
    let position = msg.pop()?;
    let port = msg.pop()?;
    let path = msg.join(" ");
    if let (Ok(metadata), Ok(position)) = (fs::metadata(&path), position.parse::<usize>()) {
        let file_size = metadata.len() as usize;
        Some((path, port.to_string(), position, file_size))
    } else {
        None
    }
}

pub fn file_extension_from(file_path: &str) -> String {
    let mut file_parts = file_path.split('.');
    if let Some(_) = file_parts.next(){
        if let Some(extension) = file_parts.next() {
            let extension = format!(".{}", extension);
            return extension;
        }
    }
    "".to_owned()
}


pub fn create_resume_window(
    application: &gtk::Application,
    sender_nick: String,
    client: Arc<Mutex<InterfaceHandler>>,
    chat_history_label: Label,
) {
    let builder = gtk::Builder::from_string(include_str!("../../../interface/Krusty_krab_tp.glade"));
    let window: ApplicationWindow = builder.object("DCC_accept_resume").expect("");
    let accept_btn: Button = builder.object("dcc_button_accept_resume").expect("");
    let cancel_btn: Button = builder.object("dcc_button_cancel_resume").expect("");
    window.set_application(Some(application));

    accept_btn.connect_clicked(glib::clone!(@weak window => move |_| {
        if let Ok(mut client) = client.lock() {
            window.close();
            let nick = sender_nick.to_string();
            if let Some(sender_data) = client.dcc_send_data.get(&nick) {
                if let Some(own_file_path) = &sender_data.own_file_path{
                    let port = sender_data.port.to_string();
                    let sender_file_path = sender_data.sender_file_path.to_string();
                    if let Ok(metadata) = fs::metadata(&own_file_path) {
                        let file_pos = metadata.len() as usize;
                        let message = interface_handler::build_dcc_resume_msg(nick, sender_file_path, port, &file_pos);
                        client.msg(&message, &chat_history_label);
                    }
                }
            };
        };
    }));

    cancel_btn.connect_clicked(glib::clone!(@weak window => move |_| {
        window.close();
    }));

    window.show();
}