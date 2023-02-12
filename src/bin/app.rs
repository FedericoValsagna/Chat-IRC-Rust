use gtk::gio;
use gtk::glib::{self};
use gtk::prelude::*;
use krusty_krab::message::ServerMessage;
use krusty_krab::utils::utility_functions;
use std::process::exit;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;

use krusty_krab::interface::{
    complementary_functions::*, display_modes::NamesDisplayMode, errors::*, interface_handler::*,
    widget_creator::*,
};

fn main() {
    let client = Arc::new(Mutex::new(InterfaceHandler::new()));
    let application =
        gtk::Application::new(Some("com.github.taller"), gio::ApplicationFlags::NON_UNIQUE);
    let copy_client = client;
    application.connect_activate(move |app| {
        build_ui(app, copy_client.clone());
    });
    application.run();
}

fn build_ui(application: &gtk::Application, client: Arc<Mutex<InterfaceHandler>>) {
    let builder = gtk::Builder::from_string(include_str!("../../interface/Krusty_krab_tp.glade"));
    //Windows
    let (
        login_register_window,
        main_register_window,
        main_error_window,
        main_chatroom_window,
        nickname_collision_window,
        channel_creation_window,
        channel_key_window,
    ) = create_windows(&builder).expect("Corrupt XML File");

    //login_register_window widgets
    let register_button = login_register_window_widgets(&builder).expect("Corrupt XML File");

    //main_register_window widgets
    let (
        register_nickname_input,
        register_username_input,
        register_realname_input,
        register_hostname_input,
        register_server_input,
        register_port_input,
        register_password_input,
        submit_register_button,
    ) = main_register_window_widgets(&builder).expect("Corrupted XML File");

    // main_error_window widgets
    let (error_explaination_label, close_error_button) =
        main_error_window_widgets(&builder).expect("Corrupt XML File");

    // main_chatroom_box widgets
    let (
        _chatlog_viewport,
        chat_history_label,
        chat_input,
        chat_input_button,
        chat_input_image_selector,
        chatbox_sidepanels_box,
        chatlog_display_label,
        list_users_button,
        channel_join_button,
        channel_new_button,
        channels_box,
        nicks_box,
        channel_buttons_box,
        chat_input_start_private_chat,
    ) = main_chatroom_window_widgets(&builder).expect("Corrupt XML File");

    let (
        channel_creation_name_input,
        channel_creation_key_input,
        channel_creation_topic_input,
        channel_creation_user_limit_input,
        channel_creation_topic_checkbox,
        channel_creation_invite_checkbox,
        channel_creation_private_checkbox,
        channel_creation_secret_checkbox,
        channel_creation_moderated_checkbox,
        channel_creation_accept_button,
        channel_creation_cancel_button,
    ) = channel_creation_window_widgets(&builder).expect("Corrupt XML File");

    let (nickname_collision_input, nickname_collision_button) =
        nickname_collision_window_widgets(&builder).expect("Corrupt XML File");

    let (channel_key_input, channel_key_accept_button, channel_key_cancel_button) =
        channel_key_window_widgets(&builder).expect("Corrupt XML File");
    //
    //
    // Listview setups
    //
    //

    // Channel listview

    let channels_tree = create_and_setup_view();
    let channels = Vec::<String>::new();
    let channels_model = create_and_fill_model(&channels);
    channels_tree.set_model(Some(&channels_model));

    channels_box.add(&channels_tree);
    chatbox_sidepanels_box.add(&channels_box);
    channels_box.reorder_child(&channel_buttons_box, -1);

    // Nicks listview

    let nicks_tree = create_and_setup_view();
    let nicks_model = create_and_fill_model(&[]);
    nicks_tree.set_model(Some(&nicks_model));

    nicks_box.add(&nicks_tree);
    chatbox_sidepanels_box.add(&nicks_box);

    chatbox_sidepanels_box.reorder_child(&channels_box, 0);
    chatbox_sidepanels_box.reorder_child(&nicks_box, -1);
    nicks_box.reorder_child(&list_users_button, -1);

    // Setting up the windows and running the login/register window
    let windows = vec![
        &login_register_window,
        &main_register_window,
        &main_error_window,
        &main_chatroom_window,
        &nickname_collision_window,
        &channel_creation_window,
        &channel_key_window,
    ];
    windows_application_setup(application, windows, &login_register_window);

    /* value */

    //
    //
    // Button events
    //
    //
    register_button.connect_clicked(
        glib::clone!(@weak login_register_window, @weak main_register_window=> move |_|{
            login_register_window.close();
            main_register_window.show();
        }),
    );

    //
    // main_register_window events
    //

    submit_register_button.connect_clicked(glib::clone!(@weak client ,@weak main_chatroom_window, @weak main_error_window, @weak register_nickname_input, @weak error_explaination_label, @weak register_hostname_input, @weak chat_history_label, @weak channels_tree, @weak nicks_tree, @weak channel_join_button, @weak nickname_collision_window, @weak channel_key_window => move |_| {
        let nickname = register_nickname_input.text().to_string();
        let username = register_username_input.text().to_string();
        let realname = register_realname_input.text().to_string();
        let server = register_server_input.text().to_string();
        let password = register_password_input.text().to_string();
        let hostname = register_hostname_input.text().to_string();
        let address = server.to_string() + ":" + &register_port_input.text();

        // !is_valid_ip_v4(&server) Tiene que ser un servername, antes se chequeaba si era una ip válida, ahora mismo tiene que ser un puerto pero va a tener que ser probablemente ip:puerto
        if nickname.is_empty() || username.is_empty() || server.is_empty()|| password.is_empty() || !is_a_valid_nickname(&nickname) ||  !is_valid_ip_v4(&hostname) {
            error_explaination_label.set_label("Check out there aren't any empty fields, the IP is valid and Nick has less than 9 characters");
            main_error_window.show();
        } else if let Ok(mut client_lock) = client.lock() {
                match client_lock.client_run(&address){
                    Ok((receiver_messages, receiver_error, receiver_reply)) => {
                        match client_lock.login(&username, &realname, &nickname, &password, &hostname, &address){
                            Ok(()) => {
                                client_lock.set_nickname(&nickname);
                                client_lock.set_names_display_modes(&NamesDisplayMode::JoinedChannels);
                                let msg = "NAMES ";
                                client_lock.pending_messages_queue.push_back(msg.to_string());
                                let msg = "WHO ";
                                client_lock.pending_messages_queue.push_back(msg.to_string());
                                //client_lock.msg("WHO ", &chat_history_label);
                                main_chatroom_window.show_all();
                                main_register_window.hide();
                            }
                            Err(e) => {
                                println!("{:?}", e);
                            }
                        }

                        let client_clone = client.clone();
                        receiver_messages.attach(None, glib::clone!(@weak chat_history_label => @default-return glib::Continue(true), move |message|{
                            match message {
                                    ServerMessage::PrivMsg(msg) => {
                                        if let Ok(mut client_clone_lock) = client_clone.lock() {
                                            if is_peer_to_peer_request(&msg) {
                                                // Aca se debería mostrar la ventana que diga si se quiere descargar o no la imagen

                                                // Lo siguiente no va acá, pero en caso de aceptarse se tiene que inicializar la conexión. En caso de rechazarse se tiene que mandar un DCC Close (No se si al cliente o el srv, asumo que el server)
                                            } else if msg.channel_receivers.is_empty() {
                                                let parameters = msg.params;
                                                let sender = &parameters[0];
                                                let message = msg.text;
                                                client_clone_lock.update_chat(&sender.to_string(), &message, &sender.to_string());
                                                if let Some(current_selected_chat) = client_clone_lock.get_current_selected_chat() {
                                                    if &current_selected_chat == sender {
                                                        let line_to_write = format!("{}: {}", sender, message);
                                                        update_viewport(&chat_history_label, &line_to_write);
                                                    }
                                                }
                                            } else if let Some(my_nickname) = client_clone_lock.get_nickname() {
                                                    let parameters = msg.params;
                                                    let channel = &parameters[0];
                                                    let sender = &parameters[1];
                                                    let message = &parameters[2..].join(" ");

                                                    if &my_nickname == sender {
                                                        return glib::Continue(true);
                                                    }
                                                    if let Some(current_selected_chat) = client_clone_lock.get_current_selected_chat() {
                                                        if &current_selected_chat == channel {
                                                            let line_to_write = format!("{}: {}", sender, message);
                                                            update_viewport(&chat_history_label, &line_to_write);
                                                        }
                                                    }
                                                    client_clone_lock.update_chat(&sender.to_string(), &message.to_string(), &channel.to_string());
                                                }
                                        }
                                    }
                                    ServerMessage::Notice(msg) => {
                                        {
                                            if let Ok(mut client_clone_lock) = client_clone.lock() {
                                                let parameters = msg.params;
                                                let sender = &parameters[0];
                                                let message = msg.text;
                                                client_clone_lock.update_chat(&sender.to_string(), &message, &sender.to_string());
                                                if let Some(current_selected_chat) = client_clone_lock.get_current_selected_chat() {
                                                    if &current_selected_chat == sender {
                                                        let line_to_write = format!("{}: {}", sender, message);
                                                        update_viewport(&chat_history_label, &line_to_write);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    ServerMessage::Quit(msg) => {
                                        {
                                            if let Ok(mut client_clone_lock) = client_clone.lock(){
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
                                    }
                                    _ => {
                                        println!("Message received from server is not being parsed correctly");
                                    }
                                }
                            glib::Continue(true)
                        }));
                        let client_clone = client.clone();
                        receiver_reply.attach(None, move |text| {
                            let reply: Vec<&str> = text.split(' ').collect();
                            let reply: Vec<String> = reply.iter().map(|reply| reply.to_string()).collect();
                                match reply[0].as_str() {
                                    "RPL_PASSOK" => {
                                        if let Ok(mut client_clone_lock) = client_clone.lock() {
                                            if let Some(msg) = client_clone_lock.pending_messages_queue.pop_front() {
                                                client_clone_lock.msg(&msg, &chat_history_label);
                                            }
                                        }
                                    }
                                    "RPL_NICKOK" => {
                                        if let Ok(mut client_clone_lock) = client_clone.lock() {
                                            if let Some(msg) = client_clone_lock.pending_messages_queue.pop_front() {
                                                client_clone_lock.msg(&msg, &chat_history_label);
                                            }
                                        }
                                    }
                                    "RPL_USEROK" => {
                                        if let Ok(mut client_clone_lock) = client_clone.lock() {
                                            if let Some(msg) = client_clone_lock.pending_messages_queue.pop_front() {
                                                client_clone_lock.msg(&msg, &chat_history_label);
                                            }
                                            if let Some(msg) = client_clone_lock.pending_messages_queue.pop_front() {
                                                client_clone_lock.msg(&msg, &chat_history_label);
                                            }
                                        }
                                    }
                                    "RPL_TOPIC" => {
                                        let chan_topic = reply[1..].join(" ");
                                        let line_to_write = format!("Channel topic is: {chan_topic}");
                                        update_viewport(&chat_history_label, &line_to_write);
                                        if let Ok(mut client_clone_lock) = client_clone.lock() {
                                            client_clone_lock.set_names_display_modes(&NamesDisplayMode::JoinedChannels);
                                            client_clone_lock.msg("NAMES ", &chat_history_label);
                                        }
                                    }
                                    "RPL_NOTOPIC" => {
                                        if let Ok(mut client_clone_lock) = client_clone.lock() {
                                            if let Some(msg) = client_clone_lock.pending_messages_queue.pop_front() {
                                                client_clone_lock.msg(&msg, &chat_history_label);
                                                while !client_clone_lock.pending_messages_queue.is_empty() {
                                                    if let Some(msg) = client_clone_lock.pending_messages_queue.pop_front(){
                                                        client_clone_lock.msg(&msg, &chat_history_label);
                                                    }
                                                }
                                            }
                                        } else {
                                            let line_to_write = "No channel topic set".to_string();
                                            update_viewport(&chat_history_label, &line_to_write);
                                        }
                                        if let Ok(mut client_clone_lock) = client_clone.lock() {
                                            client_clone_lock.set_names_display_modes(&NamesDisplayMode::JoinedChannels);
                                            client_clone_lock.msg("NAMES ", &chat_history_label);
                                        }
                                    }
                                    "RPL_INVITING" => {
                                        update_viewport(&chat_history_label, &String::from("Inviting friend to the channel"));
                                    }
                                    "RPL_NAMREPLY" => {
                                        {
                                            if let Ok(client_clone_lock) = client_clone.lock() {
                                                if let (Some(names_display_mode), Some(nickname)) = (client_clone_lock.get_names_display_modes(), client_clone_lock.get_nickname()){
                                                    match &names_display_mode {
                                                        NamesDisplayMode::NicksOfChannels => {
                                                            if reply.len() > 2{
                                                                let users_list = get_users_from_names_message(&reply[2..reply.len() - 1], &nickname);
                                                                let nicks_model = create_and_fill_model(&users_list);
                                                                nicks_tree.set_model(Some(&nicks_model));
                                                            }
                                                        }
                                                        NamesDisplayMode::JoinedChannels => {
                                                            if reply.len() > 2 {
                                                                if let Some(nickname) = &client_clone_lock.get_nickname() {
                                                                    let channels_list = client_is_member_channels(reply[1..].join(" ") , nickname);
                                                                    let channels_model = create_and_fill_model(&channels_list);
                                                                    channels_tree.set_model(Some(&channels_model));
                                                                }
                                                            }
                                                        }
                                                        NamesDisplayMode::AvailableChannels => {
                                                            if reply.len() > 2 {
                                                                if let Some(nickname) = &client_clone_lock.get_nickname() {
                                                                    let channels_list = joinable_channels(reply[1..].join(" ") , nickname);
                                                                    let channels_model = create_and_fill_model(&channels_list);
                                                                    channels_tree.set_model(Some(&channels_model));
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    "RPL_WHOREPLY" => {
                                        if let Ok(client)  = client_clone.lock(){
                                            if let Some(nickname) = client.get_nickname(){
                                                let users_list = get_users_from_nicknames_message(&reply[1..reply.len()-1], &nickname);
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
                                    _ => {
                                        update_viewport(&chat_history_label, &text);
                                    }
                                }
                                glib::Continue(true)
                        });

                        let client_clone = client.clone();
                        receiver_error.attach(None, move |text| {
                            match text.as_str() {
                                "ERR_NICKCOLLISION" => {
                                    if let Ok(mut client) = client_clone.lock() {
                                        client.nickname_collision = true;
                                        nickname_collision_window.show();
                                    }
                                }
                                "ERR_BADCHANNELKEY" => {
                                    channel_key_window.show();
                                }
                                _ => {
                                    if let Some(response) = error_message_from_error(&text){
                                        error_explaination_label.set_label(&response);
                                        main_error_window.show();
                                    }
                                }
                            }
                            glib::Continue(true)
                        });
                    }
                    Err(e) => {
                        println!("Error: {:?}", e);
                        error_explaination_label.set_label("Couldn't connect to server. Either is closed or the IP written is wrong");
                        main_error_window.show();
                    }
                }
            }
    }));
    //
    // main_chatroom events
    //

    chat_input_button.connect_clicked(glib::clone!(@weak client, @weak main_chatroom_window, @weak chat_history_label, @weak chat_input, @weak chatlog_display_label  => move |_|{
        let user_input = &chat_input.text().to_string();
        if !user_input.is_empty() {
            if let Ok(mut client_clone) = client.lock() {
                if let Some(first_character) = user_input.chars().next() {
                    if first_character == '/' {
                        // Text is a command
                        let mut user_input = user_input[1..].to_string();
                        let user_input_split = user_input.split(' ').collect::<Vec<&str>>();
                        let user_input_split = clear_empty_parameters(&user_input_split);
                        if user_input_split.is_empty() {
                            update_viewport(&chat_history_label, &"Invalid command".to_string());
                            return;
                        }
                        let command = &user_input_split[0];
                        let valid_commands = valid_commands();
                        let words_amount_without_command = user_input_split.len() - 1;
                        if !valid_commands.keys().any(|x| x == command) {
                            update_viewport(&chat_history_label, &"Invalid command".to_string());
                            return;
                        }
                        if let Some(parameters_needed_for_command) = valid_commands.get(command.as_str()){
                            if parameters_needed_for_command > &words_amount_without_command {
                                update_viewport(&chat_history_label, &"Invalid parameter amount".to_string());
                                return;
                            }
                        }
                        if user_input_split.len() == 1 {
                            match command.as_str() {
                                "LIST" => {
                                    user_input = "LIST  ".to_string();
                                }
                                "QUIT" => {
                                    main_chatroom_window.close();
                                    return
                                }
                                "AWAY" => {
                                    user_input = format!("{command} ");
                                }
                                _ => {
                                    update_viewport(&chat_history_label, &"Invalid command".to_string());
                                    return;
                                }
                            }
                        }
                        client_clone.msg(&user_input, &chat_history_label);
                        // Some commands require aditiona logic post sending
                        let index = utility_functions::get_space_index(&user_input);
                        let command = utility_functions::command_from_line(&user_input, index);
                        let command = command.as_str();
                        match command {
                            "PART" => {
                                client_clone.set_names_display_modes(&NamesDisplayMode::JoinedChannels);
                                client_clone.msg("NAMES ", &chat_history_label);
                                client_clone.msg("WHO ", &chat_history_label);
                                client_clone.set_current_selected_chat(None);
                                chatlog_display_label.set_text("");
                                chat_history_label.set_text("");
                            }
                            "QUIT" => {
                                main_chatroom_window.close();
                                return
                            }
                            _  => {}
                        }
                    } else {
                        // Text is a privmsg
                        client_clone.send_privmsg(user_input, &chat_history_label);
                    }
                }
            }
            chat_input.delete_text(0, 99999);
        }
    }));

    chat_input_image_selector.connect_clicked(glib::clone!(@weak client => move |_| {
        // Will have to open a image selector screen

        // Ok button of that screen should have this code on it
        //Send to interface handler the request
        if let Ok(client_lock) = client.lock() {
            let path = "".to_string();
            client_lock.start_image_send_request(path);
        };
    }));

    chat_input_start_private_chat.connect_clicked(glib::clone!(@weak client => move |_| {
        if let Ok(client_lock) = client.lock() {
            let receiver = client_lock.start_private_chat();
            // TODO: set up the receiver with the private chat interface
            receiver.attach(None, move |message| {

                glib::Continue(true)
            });

        };
    }));

    channels_tree.connect_cursor_changed(
        glib::clone!(@weak client, @weak chatlog_display_label, @weak chat_history_label, @weak channel_join_button => move |tree_view| {
            let selection = tree_view.selection();
            if let Some((model, iter)) = selection.selected() {
                if let (Ok(selected_channel), Ok(mut client_lock), Some(button_label)) = (model.value(&iter, 1).get::<String>(), client.lock(), channel_join_button.label()) {
                    match button_label.as_str() {
                        "Join?" => {
                            client_lock.set_current_selected_chat(Some(&selected_channel));
                            client_lock.set_names_display_modes(&NamesDisplayMode::NicksOfChannels);
                            let line_to_send = format!("NAMES {}", &selected_channel);
                            client_lock.msg(&line_to_send, &chat_history_label);

                            let chat_to_show = client_lock.show_chat_from(&selected_channel);
                            set_chat_on_label(&chat_history_label, &chat_to_show);
                        }
                        "<-" => {
                            channel_join_button.set_label("Join?");
                            let message = format!("JOIN {}", selected_channel);
                            client_lock.set_current_selected_chat(Some(&selected_channel));
                            client_lock.msg(&message, &chat_history_label);
                        }
                        _ => {}
                    }
                    chatlog_display_label.set_text(selected_channel.as_str());
                }



            }
        }),
    );

    nicks_tree.connect_cursor_changed(
        glib::clone!(@weak client, @weak chatlog_display_label, @weak chat_history_label  => move |tree_view| {
            let selection = tree_view.selection();
            if let Some((model, iter)) = selection.selected() {
                if let (Ok(selected_nickname), Ok(mut client_lock)) = (model.value(&iter, 1).get::<String>(), client.lock()){
                    client_lock.set_current_selected_chat(Some(&selected_nickname));
                    let chat_to_show = client_lock.show_chat_from(&selected_nickname);
                    set_chat_on_label(&chat_history_label, &chat_to_show);
                    chatlog_display_label.set_text(selected_nickname.as_str());
                }
            }
        }),
    );

    channel_join_button.connect_clicked(glib::clone!(@weak client, @weak chat_history_label => move |button| {
        if let Some(button_label) = button.label() {
            let button_label = button_label.as_str();
            if let Ok(mut client_lock) = client.lock() {
                match button_label {
                    "Join?" => {
                        client_lock.set_names_display_modes(&NamesDisplayMode::AvailableChannels);
                        client_lock.msg("NAMES ", &chat_history_label);
                        button.set_label("<-");
                    }
                    "<-" => {
                        client_lock.set_names_display_modes(&NamesDisplayMode::JoinedChannels);
                        client_lock.msg("NAMES ", &chat_history_label);
                        button.set_label("Join?");
                    }
                    _ => {}
                }
            }
        }
    }));

    channel_new_button.connect_clicked(glib::clone!(@weak channel_creation_window => move |_| {
        channel_creation_window.show();
    }));

    list_users_button.connect_clicked(
        glib::clone!(@weak nicks_tree, @weak client, @weak chat_history_label => move |_| {
            {
                if let Ok(mut client_lock) = client.lock() {
                    client_lock.msg("WHO ", &chat_history_label);
                };
            }
        }),
    );

    main_chatroom_window.connect_delete_event(glib::clone!(@weak chat_input, @weak client, @weak chat_history_label => @default-return gtk::Inhibit(false), move |window,_| {
        if let Ok(mut client) = client.lock() {
            if !client.nickname_collision {
                let msg = chat_input.text();
                let mut msg = msg.as_str();
                if msg.is_empty() || &msg.to_string()[..3] != "QUIT" {
                    msg = "QUIT "
                }
                client.msg(msg, &chat_history_label);
                window.connect_destroy(|_| exit(0));
            }
        }
    gtk::Inhibit(false)
    }));

    //
    // main_error_window events
    //

    close_error_button.connect_clicked(
        glib::clone!(@weak main_error_window, @weak error_explaination_label => move |_|{
            if error_explaination_label.text() == "Server closed" {
                main_error_window.close();
                main_chatroom_window.connect_destroy(|_| exit(0));
                main_error_window.connect_destroy(|_| exit(0));
            }
            main_error_window.hide();
        }),
    );

    //
    // channel_creation_window events
    //

    channel_creation_accept_button.connect_clicked(glib::clone!(@weak client, @weak channel_creation_window, @weak chat_history_label, @weak channel_creation_name_input, @weak channel_creation_key_input, @weak channel_creation_topic_input, @weak channel_creation_user_limit_input, @weak channel_creation_topic_checkbox, @weak channel_creation_invite_checkbox, @weak channel_creation_private_checkbox, @weak channel_creation_secret_checkbox, @weak channel_creation_moderated_checkbox => move |_| {
        let name = channel_creation_name_input.text();
        let name = name.as_str();
        let key = channel_creation_key_input.text();
        let key = key.as_str();
        let topic = channel_creation_topic_input.text();
        let topic = topic.as_str();
        let user_limit = channel_creation_user_limit_input.text();
        let mut user_limit = user_limit.as_str();

        let is_topic_settable_only_by_operators = channel_creation_topic_checkbox.is_active();
        let is_invite_only = channel_creation_invite_checkbox.is_active();
        let is_private = channel_creation_private_checkbox.is_active();
        let is_secret = channel_creation_secret_checkbox.is_active();
        let is_moderated = channel_creation_moderated_checkbox.is_active();

        if name.is_empty() {
            return;
        }
        let name = name.replace('#', "");
        let name = name.as_str();
        let name = "#".to_string() + name;
        let name = name.as_str();
        if user_limit.is_empty() {
            user_limit = "10";
        }

        let mut commands = "+".to_string();

        if is_topic_settable_only_by_operators {
            commands += "t";
        }
        if is_invite_only {
            commands += "i";
        }
        if is_private {
            commands += "p";
        }
        if is_secret {
            commands += "s";
        }
        if is_moderated {
            commands += "m";
        }


        let client_lock_result = client.lock();
        if let Ok(mut client_lock) = client_lock_result {

            // Send JOIN message to create channel
            let mut message = format!("JOIN {name}");
            if !key.is_empty() {
                message += format!(",{key}").as_str();
            }
            client_lock.msg(&message, &chat_history_label);

            // Change topic if it was specified
            if !topic.is_empty() {
                thread::sleep(std::time::Duration::from_millis(10));
                let message = format!("TOPIC {name} {topic}");
                //client_lock.pending_messages_queue.push_back(message);
                client_lock.msg(&message, &chat_history_label);
            }

            // Send MODE message to set user limit
            thread::sleep(std::time::Duration::from_millis(10));
            let message = format!("MODE {name} +l {user_limit}");
            //client_lock.pending_messages_queue.push_back(message);
            client_lock.msg(&message, &chat_history_label);

            // Send MODE message with other subcommands
            if commands.len() > 1 {
                thread::sleep(std::time::Duration::from_millis(10));
                let message = format!("MODE {name} {commands}");
                // client_lock.pending_messages_queue.push_back(message);
                client_lock.msg(&message, &chat_history_label);
            }
        }


        channel_creation_name_input.set_text("");
        channel_creation_key_input.set_text("");
        channel_creation_topic_input.set_text("");
        channel_creation_user_limit_input.set_text("");
        channel_creation_topic_checkbox.set_active(false);
        channel_creation_invite_checkbox.set_active(false);
        channel_creation_private_checkbox.set_active(false);
        channel_creation_secret_checkbox.set_active(false);
        channel_creation_moderated_checkbox.set_active(false);
        channel_creation_window.hide();


    }));

    channel_creation_cancel_button.connect_clicked(
        glib::clone!(@weak channel_creation_window, @weak channel_creation_name_input, @weak channel_creation_key_input, @weak channel_creation_topic_input, @weak channel_creation_user_limit_input, @weak channel_creation_topic_checkbox, @weak channel_creation_invite_checkbox, @weak channel_creation_private_checkbox, @weak channel_creation_secret_checkbox, @weak channel_creation_moderated_checkbox => move |_| {
            channel_creation_name_input.set_text("");
            channel_creation_key_input.set_text("");
            channel_creation_topic_input.set_text("");
            channel_creation_user_limit_input.set_text("");
            channel_creation_topic_checkbox.set_active(false);
            channel_creation_invite_checkbox.set_active(false);
            channel_creation_private_checkbox.set_active(false);
            channel_creation_secret_checkbox.set_active(false);
            channel_creation_moderated_checkbox.set_active(false);
            channel_creation_window.hide();
        }),
    );

    //
    // nickname_collision_window events
    //
    nickname_collision_button.connect_clicked(
        glib::clone!(@weak client, @weak main_error_window, @weak register_nickname_input, @weak submit_register_button => move |_|{
            let nickname = nickname_collision_input.text().to_string();
            if nickname.is_empty() || !is_a_valid_nickname(&nickname){
                main_error_window.show();
            }
            else {
                register_nickname_input.set_text(nickname.as_str());
                submit_register_button.emit_clicked();
                nickname_collision_window.hide();
            }
        }),
    );

    //
    // channel_key_window events
    //

    channel_key_accept_button.connect_clicked(glib::clone!(@weak client, @weak channel_creation_name_input, @weak channel_key_window, @weak chat_history_label => move |_| {
        if let Ok(mut client) = client.lock() {
            if let Some(channel_name) = client.get_current_selected_chat() {
                let key = channel_key_input.text();
                let message = format!("JOIN {channel_name},{key}");
                client.msg(message.as_str(), &chat_history_label);
                channel_key_window.hide();
            }
        };
    }));

    channel_key_cancel_button.connect_clicked(glib::clone!(@weak channel_key_window => move |_| {
        channel_key_window.hide();
    }));
}
