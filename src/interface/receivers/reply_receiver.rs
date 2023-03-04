use std::sync::{Arc, Mutex};

use gtk::{
    glib,
    traits::{EntryExt, TreeViewExt},
    ApplicationWindow, Entry, Label, TreeView,
};

use crate::interface::{
    complementary_functions::*, display_modes::NamesDisplayMode, events::setup_main_window,
    interface_handler::InterfaceHandler, widget_creator::create_and_fill_model,
};
pub type Widgets = (
    Label,
    TreeView,
    TreeView,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    Label,
    Entry,
    Entry,
    Entry,
    Entry,
    Entry,
);
pub fn reply_receiver_function(
    client: Arc<Mutex<InterfaceHandler>>,
    text: String,
    widgets: Widgets,
    is_registration: bool
) -> glib::Continue {
    let (
        chat_history_label,
        nicks_tree,
        channels_tree,
        main_chatroom_window,
        main_login_window,
        main_register_window,
        error_window,
        error_label,
        register_username_input,
        register_realname_input,
        register_server_input,
        register_hostname_input,
        register_port_input,
    ) = widgets;
    let reply: Vec<&str> = text.split(' ').collect();
    let reply: Vec<String> = reply.iter().map(|reply| reply.to_string()).collect();
    match reply[0].as_str() {
        "RPL_PASSOK" => {
            if let Ok(mut client) = client.lock() {
                if let Some(msg) = client.pending_messages_queue.pop_front() {
                    client.msg(&msg, &chat_history_label);
                }
            }
        }
        "RPL_NICKOK" => {
            if let Ok(mut client) = client.lock() {
                if is_registration {
                    setup_main_window(
                        &mut client,
                        "".to_owned(),
                        &main_chatroom_window,
                        &main_register_window,
                    );
                    // SEND USER MSG
                    let username = register_username_input.text().to_string();
                    let realname = register_realname_input.text().to_string();
                    let server = register_server_input.text().to_string();
                    let port = register_port_input.text().to_string();
                    let hostname = register_hostname_input.text().to_string();
                    let address = format!("{}:{}", server, port);

                    let message_parameters =
                        format!("{} {} {} {}", username, hostname, address, realname);
                    let message = format!("USER {}", &message_parameters);
                    client.msg(&message, &chat_history_label);
                    client.hostname = Some(hostname);
                }
            } else {
                show_error("Invalid user", &error_window, &error_label);
            }
        }
        "RPL_USEROK" => {
            if let Ok(mut client) = client.lock() {
                if let Some(msg) = client.pending_messages_queue.pop_front() {
                    client.msg(&msg, &chat_history_label);
                }
                if let Some(msg) = client.pending_messages_queue.pop_front() {
                    client.msg(&msg, &chat_history_label);
                }
            }
        }
        "RPL_TOPIC" => {
            let chan_topic = reply[1..].join(" ");
            let line_to_write = format!("Channel topic is: {chan_topic}");
            update_viewport(&chat_history_label, &line_to_write);
            if let Ok(mut client) = client.lock() {
                client.set_names_display_modes(&NamesDisplayMode::JoinedChannels);
                client.msg("NAMES ", &chat_history_label);
            }
        }
        "RPL_NOTOPIC" => {
            if let Ok(mut client) = client.lock() {
                if let Some(msg) = client.pending_messages_queue.pop_front() {
                    client.msg(&msg, &chat_history_label);
                    while !client.pending_messages_queue.is_empty() {
                        if let Some(msg) = client.pending_messages_queue.pop_front() {
                            client.msg(&msg, &chat_history_label);
                        }
                    }
                }
            } else {
                let line_to_write = "No channel topic set".to_string();
                update_viewport(&chat_history_label, &line_to_write);
            }
            if let Ok(mut client) = client.lock() {
                client.set_names_display_modes(&NamesDisplayMode::JoinedChannels);
                client.msg("NAMES ", &chat_history_label);
            }
        }
        "RPL_INVITING" => {
            update_viewport(
                &chat_history_label,
                &String::from("Inviting friend to the channel"),
            );
        }
        "RPL_NAMREPLY" => {
            if let Ok(client) = client.lock() {
                if let (Some(names_display_mode), Some(nickname)) =
                    (client.get_names_display_modes(), client.get_nickname())
                {
                    match &names_display_mode {
                        NamesDisplayMode::NicksOfChannels => {
                            if reply.len() > 2 {
                                let users_list = get_users_from_names_message(
                                    &reply[2..reply.len() - 1],
                                    &nickname,
                                );
                                let nicks_model = create_and_fill_model(&users_list);
                                nicks_tree.set_model(Some(&nicks_model));
                            }
                        }
                        NamesDisplayMode::JoinedChannels => {
                            if reply.len() > 2 {
                                if let Some(nickname) = &client.get_nickname() {
                                    let channels_list =
                                        client_is_member_channels(reply[1..].join(" "), nickname);
                                    let channels_model = create_and_fill_model(&channels_list);
                                    channels_tree.set_model(Some(&channels_model));
                                }
                            }
                        }
                        NamesDisplayMode::AvailableChannels => {
                            if reply.len() > 2 {
                                if let Some(nickname) = &client.get_nickname() {
                                    let channels_list =
                                        joinable_channels(reply[1..].join(" "), nickname);
                                    let channels_model = create_and_fill_model(&channels_list);
                                    channels_tree.set_model(Some(&channels_model));
                                }
                            }
                        }
                    }
                }
            }
        }
        "RPL_WHOREPLY" => {
            if let Ok(client) = client.lock() {
                if let Some(nickname) = client.get_nickname() {
                    let users_list =
                        get_users_from_nicknames_message(&reply[1..reply.len() - 1], &nickname);
                    let nicks_model = create_and_fill_model(&users_list);
                    nicks_tree.set_model(Some(&nicks_model));
                }
            }
        }
        "RPL_UMODE" => {
            update_viewport(&chat_history_label, &"Mode updated".to_string());
        }
        "RPL_LIST" => {
            let line_to_write = parse_list_reply(reply[1..].join(" "));
            update_viewport(&chat_history_label, &line_to_write);
        }
        "RPL_WHOISUSER" => {
            let line_to_write = reply[1..].join(" ");
            update_viewport(&chat_history_label, &line_to_write);
        }
        "RPL_LOGIN_OK" => {
            if let Ok(mut client) = client.lock() {
                setup_main_window(
                    &mut client,
                    "".to_owned(),
                    &main_chatroom_window,
                    &main_login_window,
                );
                if let Some(msg) = client.pending_messages_queue.pop_front() {
                    client.msg(&msg, &chat_history_label);
                }
                if let Some(msg) = client.pending_messages_queue.pop_front() {
                    client.msg(&msg, &chat_history_label);
                }
            }
        }
        _ => {
            update_viewport(&chat_history_label, &text);
        }
    }
    glib::Continue(true)
}
