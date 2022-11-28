use gtk::glib::{self};
use gtk::TreeView;
use gtk::{gio, CellRendererText, ListStore, TreeViewColumn};
use krusty_krab::message::ServerMessage;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::Mutex;

use gtk::prelude::*;
use gtk::{self as gtk, Label};
use krusty_krab::parser::{self, cmd_params_from};

use krusty_krab::interface::{
    display_modes::NamesDisplayMode, interface_handler::*, widget_creator::*,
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
    ) = create_windows(&builder);

    //login_register_window widgets
    let register_button = login_register_window_widgets(&builder);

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
    ) = main_register_window_widgets(&builder);

    // main_error_window widgets
    let (error_explaination_label, close_error_button) = main_error_window_widgets(&builder);

    // main_chatroom_box widgets
    let (
        _chat_menu_bar,
        _chatlog_viewport,
        chat_history_label,
        chat_input,
        chat_input_button,
        chatbox_sidepanels_box,
        chatlog_display_label,
        list_users_button,
        channel_join_button,
        channels_box,
        nicks_box,
    ) = main_chatroom_window_widgets(&builder);

    let (nickname_collision_input, nickname_collision_button) =
        nickname_collision_window_widgets(&builder);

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
    channels_box.reorder_child(&channel_join_button, -1);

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
    windows_application_setup(
        application,
        &login_register_window,
        &main_register_window,
        &main_error_window,
        &main_chatroom_window,
        &nickname_collision_window,
    );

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
    // main_register_window buttons
    //
    submit_register_button.connect_clicked(glib::clone!(@weak client ,@weak main_chatroom_window, @weak main_error_window, @weak error_explaination_label, @weak register_hostname_input, @weak chat_history_label, @weak channels_tree, @weak nicks_tree, @weak channel_join_button => move |_| {
        let nickname = register_nickname_input.text().to_string();
        let username = register_username_input.text().to_string();
        let realname = register_realname_input.text().to_string();
        let server = register_server_input.text().to_string();
        let password = register_password_input.text().to_string();
        let hostname = register_hostname_input.text().to_string();
        let address = server.to_string() + ":" + &register_port_input.text();

        if nickname.is_empty() || username.is_empty() || server.is_empty()|| password.is_empty() || !is_a_valid_nickname(&nickname) || !is_valid_ip_v4(&server) ||  !is_valid_ip_v4(&hostname) {
            error_explaination_label.set_label("Check out there aren't any empty fields, the IP is valid and Nick has less than 9 characters");
            main_error_window.show();
        } else {
            {
                let mut client_lock = client.lock().unwrap();
                match client_lock.client_run(&address){
                    Ok(receiver) => {
                        match client_lock.login(&username, &realname, &nickname, &password, &hostname, &server){
                            Ok(()) => {
                                client_lock.set_nickname(&nickname);
                                client_lock.set_names_display_modes(&NamesDisplayMode::JoinedChannels);
                                _ = client_lock.send_message("NAMES ");
                                _ = client_lock.send_message("NICKNAMES  ");
                                main_chatroom_window.show_all();
                                main_register_window.hide();
                            }
                            Err(e) => {
                                println!("{:?}", e);
                            }
                        }

                        let client_clone = client.clone();
                        receiver.attach(None, move |text| {
                            println!("Incoming text from server to client: {:?}", text);
                            if text_is_an_error(&text){
                                let error = text.as_str();
                                    println!("SERVER ERROR REPLY: {:?}", error);
                                match error {
                                    "ERR_SERVERCLOSED" => {
                                        //Custom error
                                        error_explaination_label.set_label("Server closed");
                                        main_error_window.show();
                                    }
                                    "ERR_ALREADYREGISTRED" => {
                                        println!("You may not reregister");
                                        error_explaination_label.set_label("You may not reregister");
                                        main_error_window.show();
                                    }
                                    "ERR_NEEDMOREPARAMS" => {
                                        println!("<command> :Not enough parameters"); // Can't know the sender command with current implementation
                                    }
                                    "ERR_NONICKNAMEGIVEN" => {
                                        println!("No nickname given");
                                        error_explaination_label.set_label("No nickname given");
                                        main_error_window.show();
                                    }
                                    "ERR_PASSNEEDEDFIRST" =>{
                                        //Custom error
                                        println!("");
                                    }
                                    "ERR_NICKNAMEINUSE" => {
                                        println!("{:?} :Nickname is already in use", nickname);
                                    }
                                    "ERR_ERRONEUSNICKNAME" => {
                                        //Implement "Invalid characters "
                                        println!("<nick> :Erroneus nickname");
                                    }
                                    "ERR_NICKCOLLISION" => {
                                        // Implement nick collision mechanicserror_explaination_label.set_label("No such nick/channel");
                                        println!("<nick> :Nickname collision KILL");
                                    }
                                    "ERR_NORECIPIENT" => {
                                        println!("No recipient given (<command>)");
                                    }
                                    "ERR_CANNOTSENDTOCHAN" => {
                                        println!("<channel name> :Cannot send to channel");
                                    }
                                    "ERR_WILDTOPLEVEL" => {
                                        println!("<mask> :Wildcard in toplevel domain");
                                    }
                                    "ERR_NOSUCHNICK" => {
                                        //<nickname> :No such nick/channel
                                        println!("No such nick/channel"); //Can't know the nickname with current implementation
                                        error_explaination_label.set_label("No such nick/channel");
                                        main_error_window.show();
                                    }
                                    "ERR_NOTEXTTOSEND" => {
                                        println!("No text to send");
                                        error_explaination_label.set_label("No text to send");
                                        main_error_window.show();
                                    }
                                    "ERR_NOTOPLEVEL" => {
                                        println!("<mask> :No toplevel domain specified");
                                    }
                                    "ERR_TOOMANYTARGETS" => {
                                        println!("<mask> :Wildcard in toplevel domain");
                                    }
                                    "ERR_USERONCHANNEL" => {
                                        println!("The user is already on the channel");
                                        error_explaination_label.set_label("The user is already on the channel");
                                        main_error_window.show();
                                    }
                                    "ERR_NOTONCHANNEL" => {
                                        println!("You are not on the channel");
                                        error_explaination_label.set_label("You are not on the channel");
                                        main_error_window.show();
                                    }
                                    "ERR_CHANOPRIVSNEEDED" => {
                                        println!("You're not channel operator");
                                        error_explaination_label.set_label("You're not channel operator");
                                        main_error_window.show();
                                    }
                                    "ERR_NOSUCHCHANNEL" => {
                                        println!("Channel doesn't exist");
                                        error_explaination_label.set_label("Channel doesn't exist");
                                        main_error_window.show();
                                    }
                                    "ERR_UNKNOWNMODE" => {
                                        println!("Invalid Mode");
                                        error_explaination_label.set_label("Invalid Mode");
                                        main_error_window.show();
                                    }

                                    _ => {
                                        println!("Error: {error}");
                                    }
                                }
                                println!("Error output: {:?}", text);
                                return glib::Continue(true);
                            }

                            if text_is_a_reply(&text){
                                let reply = cmd_params_from(&text);
                                match reply[0].as_str() {
                                    "RPL_TOPIC" => {
                                        let chan_topic = reply[1..].join(" ");
                                        update_viewport(&chat_history_label, &chan_topic);
                                        {
                                            let mut client_clone_lock = client_clone.lock().unwrap();
                                            client_clone_lock.set_names_display_modes(&NamesDisplayMode::JoinedChannels);
                                            _ = client_clone_lock.send_message("NAMES ");
                                        }
                                    }
                                    "RPL_INVITING" => {
                                        update_viewport(&chat_history_label, &String::from("Inviting friend to the channel"));
                                        {
                                            let mut client_clone_lock = client_clone.lock().unwrap();
                                            _ = client_clone_lock.send_message("NAMES ");
                                        }
                                    }
                                    "RPL_LIST" => {
                                        let channels_list = format!("{:?}", &reply[1..]);
                                        let channels_list = get_channels_from_list_message(&channels_list);
                                        let channels_model = create_and_fill_model(&channels_list);
                                        channels_tree.set_model(Some(&channels_model));
                                    }
                                    "RPL_NAMREPLY" => {
                                        {
                                            let client_clone_lock = client_clone.lock().unwrap();
                                            let names_display_mode = client_clone_lock.get_names_display_modes().unwrap();
                                            match &names_display_mode {
                                                NamesDisplayMode::NicksOfChannels => {
                                                    if reply.len() > 2{
                                                        let users_list = get_users_from_names_message(&reply[2..reply.len() - 1]);
                                                        let nicks_model = create_and_fill_model(&users_list);
                                                        nicks_tree.set_model(Some(&nicks_model));
                                                    }
                                                }
                                                NamesDisplayMode::JoinedChannels => {
                                                    if reply.len() > 2 {
                                                        let channels_list = client_is_member_channels(reply[1..reply.len()].join(" ") , &client_clone_lock.get_nickname().unwrap());
                                                        let channels_model = create_and_fill_model(&channels_list);
                                                        channels_tree.set_model(Some(&channels_model));
                                                    }
                                                }
                                                NamesDisplayMode::AvailableChannels => {
                                                    if reply.len() > 2 {
                                                        let channels_list = joinable_channels(reply[1..reply.len()].join(" ") , &client_clone_lock.get_nickname().unwrap());
                                                        let channels_model = create_and_fill_model(&channels_list);
                                                        channels_tree.set_model(Some(&channels_model));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    "RPL_NICKNAMES" => {
                                        let users_list = get_users_from_nicknames_message(&reply[1..]);
                                        let nicks_model = create_and_fill_model(&users_list);
                                        nicks_tree.set_model(Some(&nicks_model));
                                    }
                                    "RPL_UMODE" => {
                                        update_viewport(&chat_history_label, &"Mode updated".to_string());
                                    }
                                    _ => {
                                        update_viewport(&chat_history_label, &text);
                                    }
                                }
                                return glib::Continue(true);
                            }


                            match parser::message_from_str(text.as_str()){
                                Ok(message) => match message {
                                    ServerMessage::PrivMsg(msg) => {
                                        {
                                            let mut client_clone_lock = client_clone.lock().unwrap();
                                            if msg.channel_receivers.is_empty() {
                                                let parameters = msg.params;
                                                let sender = &parameters[0];
                                                let message = msg.text;
                                                client_clone_lock.update_chat(sender.to_string(), message.to_string(), sender.to_string());
                                                if let Some(current_selected_chat) = client_clone_lock.get_current_selected_chat() {
                                                    if &current_selected_chat == sender {
                                                        let line_to_write = format!("{}: {}", sender, message.to_string());
                                                        update_viewport(&chat_history_label, &line_to_write);
                                                    }
                                                }
                                            } else {
                                                if let Some(my_nickname) = client_clone_lock.get_nickname() {
                                                    let parameters = msg.params;
                                                    let channel = &parameters[0];
                                                    let sender = &parameters[1];
                                                    let message = &parameters[2..].join(" ").to_string();

                                                    if &my_nickname == sender {
                                                        return glib::Continue(true);
                                                    } 
                                                    if let Some(current_selected_chat) = client_clone_lock.get_current_selected_chat() {
                                                        if &current_selected_chat == channel {
                                                            let line_to_write = format!("{}: {}", sender, message.to_string());
                                                            update_viewport(&chat_history_label, &line_to_write);
                                                        }
                                                    }
                                                    client_clone_lock.update_chat(sender.to_string(), message.to_string(), channel.to_string());
                                                }
                                            }
                                        }
                                    }
                                    ServerMessage::Notice(msg) => {
                                        {
                                            let parameters = msg.params;
                                            let client_clone_lock = client_clone.lock().unwrap();
                                            let line_to_write = format!("NOTICE:: {} => {}: {}", parameters[0], client_clone_lock.get_nickname().unwrap(), parameters[1..parameters.len()].join(" "));
                                            update_viewport(&chat_history_label, &line_to_write);
                                        }
                                    }
                                    ServerMessage::Quit(msg) => {
                                        {
                                            let parameters = msg.params;
                                            let client_clone_lock = client_clone.lock().unwrap();
                                            let line_to_write = format!("QUIT:: {} => {}: {}", parameters[0], client_clone_lock.get_nickname().unwrap(), parameters[1..parameters.len()].join(" "));
                                            update_viewport(&chat_history_label, &line_to_write);
                                            main_chatroom_window.close();
                                        }
                                    }
                                    _ => {
                                        println!("Message received from server is not being parsed correctly");
                                    }
                                },
                                Err(error) => {
                                    println!("Encountered this error:  {:?}", error);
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
        }
    }));

    //
    // main_chatroom buttons
    //
    chat_input_button.connect_clicked(glib::clone!(@weak client, @weak main_chatroom_window, @weak chat_history_label,  => move |_|{
        let chat_to_send = &chat_input.text().to_string();

        if !chat_to_send.is_empty() {
            {
                let mut client_clone = client.lock().unwrap();
                let splitted_chat = parser::cmd_params_from(chat_to_send);
                if splitted_chat[0] == "PRIVMSG" || splitted_chat[0] == "NOTICE" {
                    let receiver = client_clone.get_current_selected_chat().unwrap();
                    let sender = client_clone.get_nickname().unwrap();
                    let receiver = receiver.as_str();
                    let chat_message = splitted_chat[1..].join(" ");
                    let chat_message = chat_message.as_str();
                    let mut message_to_send = splitted_chat[0].clone();
                    message_to_send += " ";
                    message_to_send += receiver;
                    message_to_send += " ";
                    message_to_send += chat_message;
                    let line_to_write_on_chat = client_clone.send_message(message_to_send.as_str());
                    if let Ok(Some(line_to_write_on_chat)) = line_to_write_on_chat {
                        client_clone.update_chat(sender.to_string(), chat_message.to_string(), receiver.to_string());
                        update_viewport(&chat_history_label, &line_to_write_on_chat);
                    }
                }
                else {
                    match client_clone.send_message(chat_to_send) {
                        Ok(line_option) => {
                            if let Some(line_to_write) =  line_option {
                                update_viewport(&chat_history_label, &line_to_write);
                            }
                        },
                        Err(e) => {
                            println!("{:?}", e);
                        }
                    }
                }
            }
            chat_input.delete_text(0, 99999);
        }
    }));

    channels_tree.connect_cursor_changed(
        glib::clone!(@weak client, @weak chatlog_display_label, @weak chat_history_label, @weak channel_join_button => move |tree_view| {
            let selection = tree_view.selection();
            if let Some((model, iter)) = selection.selected() {
                let selected_channel = model.value(&iter, 1).get::<String>().unwrap();
                {
                    // if let Some(join_button_label) = channel_join_button.label() {
                    //     let join_button_label = join_button_label.as_str();
                        // match join_button_label {
                        //     "Join?" => {
                        //         let mut client_lock = client.lock().unwrap();
                        //         client_lock.set_current_selected_chat(&selected_channel);
                        //         client_lock.set_names_display_modes(&NamesDisplayMode::NicksOfChannels);
                        //         let line_to_send = format!("NAMES {}", &selected_channel);
                        //         client_lock.send_message(&line_to_send).unwrap();
            
                        //         let chat_to_show = client_lock.show_chat_from(&selected_channel);
                        //         set_chat_on_label(&chat_history_label, &chat_to_show);
                        //     }
                        //     "<-" => {
                        //         let mut client_lock = client.lock().unwrap();
                        //         let message = format!("JOIN {}", selected_channel);
                        //         client_lock.send_message(&message).unwrap();
                        //         channel_join_button.clicked();
                        //     }
                        //     _ => {

                        //     }
                        // }
                    // }

                    let mut client_lock = client.lock().unwrap();
                    client_lock.set_current_selected_chat(&selected_channel);
                    client_lock.set_names_display_modes(&NamesDisplayMode::NicksOfChannels);
                    let line_to_send = format!("NAMES {}", &selected_channel);
                    client_lock.send_message(&line_to_send).unwrap();

                    let chat_to_show = client_lock.show_chat_from(&selected_channel);
                    set_chat_on_label(&chat_history_label, &chat_to_show);
                }

                chatlog_display_label.set_text(selected_channel.as_str());


            }
        }),
    );

    nicks_tree.connect_cursor_changed(
        glib::clone!(@weak client, @weak chatlog_display_label, @weak chat_history_label  => move |tree_view| {
            let selection = tree_view.selection();
            if let Some((model, iter)) = selection.selected() {
                let selected_nickname = model.value(&iter, 1).get::<String>().unwrap();
                {
                    let mut client_lock = client.lock().unwrap();
                    client_lock.set_current_selected_chat(&selected_nickname);
                    let chat_to_show = client_lock.show_chat_from(&selected_nickname);
                    set_chat_on_label(&chat_history_label, &chat_to_show);
                }

                chatlog_display_label.set_text(selected_nickname.as_str());
            }
        }),
    );

    channel_join_button.connect_clicked(glib::clone!(@weak client => move |button| {
        println!("ESTA CLICKEANDO EL BOTON");
        if let Some(button_label) = button.label() {
            let button_label = button_label.as_str();
            match client.lock() {
                Ok(mut client_lock) => {
                    match button_label {
                        "Join?" => {
                            client_lock.set_names_display_modes(&NamesDisplayMode::AvailableChannels);
                            client_lock.send_message("NAMES ").unwrap();
                            button.set_label("<-");
                        }
                        "<-" => {
                            client_lock.set_names_display_modes(&NamesDisplayMode::JoinedChannels);
                            client_lock.send_message("NAMES ").unwrap();
                            button.set_label("Join?");
                        }
                        _ => {}
                    }
                }
                Err(err) => {
                    println!("{:?}", err);
                }
            }
        }
    }));

    list_users_button.connect_clicked(glib::clone!(@weak nicks_tree, @weak client => move |_| {
        {
            let mut client = client.lock().unwrap();
            _ = client.send_message("NICKNAMES  ");
        }
    }));

    //
    // main_error_window buttons
    //
    close_error_button.connect_clicked(glib::clone!(@weak main_error_window => move |_|{
        main_error_window.hide();
    }));

    //
    // nickname_collision_window buttons
    //

    nickname_collision_button.connect_clicked(
        glib::clone!(@weak client, @weak main_error_window => move |_|{
            let nickname = nickname_collision_input.text().to_string();
            if nickname.is_empty() || !is_a_valid_nickname(&nickname){
                main_error_window.show();
            }
            else{
                {
                    let mut client_lock = client.lock().unwrap();
                    let parameters = format!("{} {:?}", &nickname, 0);
                    let message = format!("NICK {}", &parameters);
                    match client_lock.send_message(&message){
                        Ok(_) => {
                            client_lock.set_nickname(&nickname);
                            nickname_collision_window.hide();
                        }
                        Err(e) => {
                            println!("{:?}", e);
                        }
                    }
                }
            }
        }),
    );
}

//
// Complementary functions
//
fn text_is_an_error(text: &String) -> bool {
    if text.len() < 4 {
        return false;
    }
    text[..4] == *"ERR_"
}

fn text_is_a_reply(text: &String) -> bool {
    if text.len() < 4 {
        return false;
    }
    text[..4] == *"RPL_"
}

fn is_a_valid_nickname(nickname: &str) -> bool {
    let nickname_length = nickname.chars().count();

    if !(nickname_length < 9 && nickname_length > 0) {
        return false;
    }

    !nickname.contains(' ')
}

fn is_valid_ip_v4(ip_string: &str) -> bool {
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

pub fn update_viewport(chat_history_label: &Label, line_to_write: &String) {
    let chat_until_now = &chat_history_label.text().to_string();
    let new_chat = chat_until_now.to_owned() + "\n" + line_to_write;
    chat_history_label.set_label(&new_chat);
}
pub fn set_chat_on_label(chat_label: &Label, chat_to_write: &String) {
    chat_label.set_label(&chat_to_write.to_string());
}

//
// Setting up GTK Widgets
//

fn create_and_fill_model(entries: &[String]) -> ListStore {
    // Creation of a model with two rows.
    let model = ListStore::new(&[u32::static_type(), String::static_type()]);

    // Filling up the tree view.
    for (i, entry) in entries.iter().enumerate() {
        model.insert_with_values(None, &[(0, &(i as u32 + 1)), (1, &entry)]);
    }
    model
}

fn append_column(tree: &TreeView, id: i32) {
    let column = TreeViewColumn::new();
    let cell = CellRendererText::new();

    TreeViewColumnExt::pack_start(&column, &cell, true);
    // Association of the view's column with the model's `id` column.
    TreeViewColumnExt::add_attribute(&column, &cell, "text", id);
    tree.append_column(&column);
}

fn create_and_setup_view() -> TreeView {
    // Creating the tree view.
    let tree = TreeView::new();

    tree.set_headers_visible(false);
    tree.set_is_focus(false);
    tree.set_has_focus(false);
    tree.set_expand(true);
    // Creating the two columns inside the view.
    append_column(&tree, 0);
    append_column(&tree, 1);
    tree
}

/// Receives a string which contains the LIST reply without the reply keyword and returns a vector of strings with the names of the channels
fn get_channels_from_list_message(message: &str) -> Vec<String> {
    let mut channel_names = Vec::<String>::new();
    let words = message.split('\\');
    for word in words {
        if word.chars().nth(1) != Some('#') {
            continue;
        }
        let word_without_initial_quote = &word[1..]; // "#channel -> #channel
        channel_names.push(word_without_initial_quote.to_string());
    }
    channel_names.sort();
    channel_names
}

/// Receives a vector of strings which contains the NAMES reply, used when NAMES is given a channel and doesn't list all available channels.
/// Splitted by spacebar without the reply keyword and returns the nicknames of the
/// members of the channel sorted alphabetically.
fn get_users_from_names_message(string_vector: &[String]) -> Vec<String> {
    let mut users = Vec::<String>::new();

    for word in string_vector {
        users.push(word.to_string());
    }
    users.sort();
    users
}

/// Receives a vector of strings which contains the NICKNAMES reply, splitted by spacebar without the reply keyword.
/// Returns the list of nicknames sorted alphabetically
fn get_users_from_nicknames_message(string_vector: &[String]) -> Vec<String> {
    let mut users = Vec::<String>::new();

    for word in string_vector {
        users.push(word.to_string());
    }
    users.sort();
    users
}

/// Receives a string which contains the NAMES reply without the reply keyword and returns a vector of strings with the channels in which the user is a part of.
fn client_is_member_channels(message: String, client_nickname: &str) -> Vec<String> {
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
fn joinable_channels(message: String, client_nickname: &str) -> Vec<String> {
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
fn clear_empty_parameters(parameters: &Vec<&str>) -> Vec<String> {
    let mut filtered_parameters = Vec::<String>::new();
    for parameter in parameters {
        if parameter != &"" {
            filtered_parameters.push(parameter.to_string());
        }
    }

    filtered_parameters
}
