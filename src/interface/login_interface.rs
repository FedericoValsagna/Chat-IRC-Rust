use gtk::glib::{self};
use gtk::TreeView;
use gtk::{gio, CellRendererText, ListStore, Orientation, TreeViewColumn};
use krusty_krab::message::ServerMessage;
use std::sync::Arc;
use std::sync::Mutex;

use gtk::prelude::*;
use gtk::{self as gtk, ApplicationWindow, Button, Entry, Label, MenuBar, Viewport};
use krusty_krab::parser::parser::{self, cmd_params_from};

use krusty_krab::interface::interface_handler::*;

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
        register_hostname_input,
        register_server_input,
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
        //_channels_treeview,
        //_nicknames_treeview,
        chatbox_sidepanels_box,
        chatlog_display_label,
    ) = main_chatroom_window_widgets(&builder);

    let (nickname_collision_input, nickname_collision_button) =
        nickname_collision_window_widgets(&builder);

    // Listview setups

    let channels_box = gtk::Box::new(Orientation::Vertical, 0);
    let channel_label = Label::new(Some("Channels"));
    let channels_tree = create_and_setup_view();
    let channels = Vec::<&str>::new();
    let channels_model = create_and_fill_model(channels);
    channels_tree.set_model(Some(&channels_model));

    channels_box.add(&channel_label);
    channels_box.add(&channels_tree);
    chatbox_sidepanels_box.add(&channels_box);

    let nicks_box = gtk::Box::new(Orientation::Vertical, 0);
    let nicks_label = Label::new(Some("Connected users"));
    let nicks_tree = create_and_setup_view();
    let mut nicks = Vec::<&str>::new();
    nicks.push("Fede");
    nicks.push("Santi");
    nicks.push("Erne");
    nicks.push("Naza");
    let nicks_model = create_and_fill_model(nicks);
    nicks_tree.set_model(Some(&nicks_model));

    nicks_box.add(&nicks_label);
    nicks_box.add(&nicks_tree);
    chatbox_sidepanels_box.add(&nicks_box);

    chatbox_sidepanels_box.reorder_child(&channels_box, 0);
    chatbox_sidepanels_box.reorder_child(&nicks_box, -1);

    channels_tree.connect_cursor_changed(
        glib::clone!(@weak client, @weak chatlog_display_label => move |tree_view| {
            // let selection = tree_view.selection();
            // if let Some((model, iter)) = selection.selected() {
            //     // Now getting back the values from the row corresponding to the
            //     // iterator `iter`.
            //     //
            //     // The `get_value` method do the conversion between the gtk type and Rust.
            //     channel_label.set_text(&format!(
            //         "Hello '{}' from row {}",
            //         model
            //             .value(&iter, 1)
            //             .get::<String>()
            //             .expect("Treeview selection, column 1"),
            //         model
            //             .value(&iter, 0)
            //             .get::<u32>()
            //             .expect("Treeview selection, column 0"),
            //     ));
            // }

            let selection = tree_view.selection();
            if let Some((model, iter)) = selection.selected() {
                let selected_channel = model.value(&iter, 1).get::<String>().unwrap();
                {
                    let mut client_lock = client.lock().unwrap();
                    client_lock.set_current_selected_chat(&selected_channel);
                }

                chatlog_display_label.set_text(selected_channel.as_str());
            }
        }),
    );

    nicks_tree.connect_cursor_changed(
        glib::clone!(@weak client, @weak chatlog_display_label  => move |tree_view| {
            let selection = tree_view.selection();
            if let Some((model, iter)) = selection.selected() {
                let selected_nickname = model.value(&iter, 1).get::<String>().unwrap();
                {
                    let mut client_lock = client.lock().unwrap();
                    client_lock.set_current_selected_chat(&selected_nickname);
                }

                chatlog_display_label.set_text(selected_nickname.as_str());
            }
        }),
    );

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
    submit_register_button.connect_clicked(glib::clone!(@weak client ,@weak main_chatroom_window, @weak main_error_window, @weak error_explaination_label, @weak register_hostname_input, @weak chat_history_label, @weak channels_tree => move |_| {
        let nickname = register_nickname_input.text().to_string();
        let username = register_username_input.text().to_string();
        let server = register_server_input.text().to_string();
        let password = register_password_input.text().to_string();
        let hostname = register_hostname_input.text().to_string();
        let address = server.to_string() + ":8080";

        if nickname.is_empty() || username.is_empty() || server.is_empty()|| password.is_empty() || !is_a_valid_nickname(&nickname) || !is_valid_ip_v4(&server) ||  !is_valid_ip_v4(&hostname) {
            error_explaination_label.set_label("Check out there aren't any empty fields, the IP is valid and Nick has less than 9 characters");
            main_error_window.show();
        } else {
            {
                let mut client_lock = client.lock().unwrap();
                match client_lock.client_run(&address){
                    Ok(receiver) => {
                        match client_lock.login(&username, &nickname, &password, &hostname, &server){
                            Ok(()) => {
                                client_lock.set_nickname(&nickname);
                                _ = client_lock.send_message("LIST  ");
                                main_chatroom_window.show_all();
                                main_register_window.hide();
                            }
                            Err(e) => {
                                println!("{:?}", e);
                            }
                        }

                        let client_clone = client.clone();
                        receiver.attach(None, move |text| {
                            println!("Está llegando el siguiente texto del server al client: {:?}", text);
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

                                    _ => {

                                    }
                                }
                                println!("Lo siguiente es un error, y es: {:?}", text);
                                return glib::Continue(true);
                            }

                            if text_is_a_reply(&text){
                                let reply = cmd_params_from(&text);
                                match reply[0].as_str() {
                                    "RPL_TOPIC" => {
                                        update_chat(&chat_history_label, &String::from("You succesfully joined the channel"));
                                        {
                                            let mut client_clone_lock = client_clone.lock().unwrap();
                                            _ = client_clone_lock.send_message("LIST  ");
                                        }
                                    }
                                    "RPL_INVITING" => {
                                        update_chat(&chat_history_label, &String::from("Inviting friend to the channel"));
                                        {
                                            let mut client_clone_lock = client_clone.lock().unwrap();
                                            _ = client_clone_lock.send_message("LIST  ");
                                        }
                                    }
                                    "RPL_LIST" => {
                                        let channels_list = format!("{:?}", &reply[1..]);
                                        let channels_list = get_channels_from_list_message(&channels_list);
                                        let channels_model = create_and_fill_model(channels_list);
                                        channels_tree.set_model(Some(&channels_model));
                                    }
                                    "RPL_NAMREPLY" => {
                                        let channel_list = format!("{:?}", &reply[1..]);
                                        update_chat(&chat_history_label, &channel_list);
                                    }
                                    _ => {
                                        update_chat(&chat_history_label, &text);
                                    }
                                }
                                return glib::Continue(true);
                            }


                            match parser::message_from_str(text.as_str()){
                                Ok(message) => match message {
                                    ServerMessage::PrivMsg(msg) => {
                                        {
                                            let parameters = msg.params;
                                            let client_clone_lock = client_clone.lock().unwrap();
                                            let line_to_write = format!("PRIVMSG:: {} => {}: {}", parameters[0], client_clone_lock.get_nickname().unwrap(), parameters[1..parameters.len()].join(" "));
                                            update_chat(&chat_history_label, &line_to_write);
                                        }
                                    }
                                    ServerMessage::Notice(msg) => {
                                        {
                                            let parameters = msg.params;
                                            let client_clone_lock = client_clone.lock().unwrap();
                                            let line_to_write = format!("NOTICE:: {} => {}: {}", parameters[0], client_clone_lock.get_nickname().unwrap(), parameters[1..parameters.len()].join(" "));
                                            update_chat(&chat_history_label, &line_to_write);
                                        }
                                    }
                                    ServerMessage::Quit(msg) => {
                                        {
                                            let parameters = msg.params;
                                            let client_clone_lock = client_clone.lock().unwrap();
                                            let line_to_write = format!("QUIT:: {} => {}: {}", parameters[0], client_clone_lock.get_nickname().unwrap(), parameters[1..parameters.len()].join(" "));
                                            update_chat(&chat_history_label, &line_to_write);
                                            main_chatroom_window.close();
                                        }
                                    }
                                    _ => {
                                        println!("Message received from server is not being parsed correctly");
                                    }
                                },
                                Err(error) => {
                                    println!("Está ocurriendo el siguiente error:  {:?}", error);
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
                // match client_clone.send_message(chat_to_send) {
                //     Ok(line_option) => {
                //         if let Some(line_to_write) =  line_option {
                //             update_chat(&chat_history_label, &line_to_write);
                //         }
                //     },
                //     Err(e) => {
                //         println!("{:?}", e);
                //     }
                // }

                let splitted_chat = parser::cmd_params_from(chat_to_send);
                if splitted_chat[0] == "PRIVMSG" || splitted_chat[0] == "NOTICE" {
                    let mut message_to_send = splitted_chat[0].clone();
                    message_to_send += " ";
                    message_to_send += client_clone.get_current_selected_chat().unwrap().as_str();
                    message_to_send += " ";
                    message_to_send += splitted_chat[1..].join(" ").as_str();
                    let line_to_write_on_chat = client_clone.send_message(message_to_send.as_str());
                    if let Ok(Some(line_to_write_on_chat)) = line_to_write_on_chat {
                        update_chat(&chat_history_label, &line_to_write_on_chat);
                    }
                }
                else {
                    match client_clone.send_message(chat_to_send) {
                        Ok(line_option) => {
                            if let Some(line_to_write) =  line_option {
                                update_chat(&chat_history_label, &line_to_write);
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

pub fn update_chat(chat_history_label: &Label, line_to_write: &String) {
    let chat_until_now = &chat_history_label.text().to_string();
    let new_chat = chat_until_now.to_owned() + "\n" + line_to_write;
    chat_history_label.set_label(&new_chat);
}

//
// Setting up GTK Widgets
//

fn create_windows(
    builder: &gtk::Builder,
) -> (
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
) {
    let login_register_window: ApplicationWindow = builder.object("login_register_window").unwrap();
    let main_register_window: ApplicationWindow = builder.object("main_register_window").unwrap();
    let main_error_window: ApplicationWindow = builder.object("main_error_window").unwrap();
    let main_chatroom_window: ApplicationWindow = builder.object("main_chatroom_window").unwrap();
    let nickname_collision_window: ApplicationWindow =
        builder.object("nickname_collision_window").unwrap();

    (
        login_register_window,
        main_register_window,
        main_error_window,
        main_chatroom_window,
        nickname_collision_window,
    )
}

fn login_register_window_widgets(builder: &gtk::Builder) -> Button {
    let register_button: Button = builder.object("register_button").unwrap();

    register_button
}

fn main_register_window_widgets(
    builder: &gtk::Builder,
) -> (Entry, Entry, Entry, Entry, Entry, Button) {
    let register_nickname_input: Entry = builder.object("register_nickname_input").unwrap();
    let register_username_input: Entry = builder.object("register_username_input").unwrap();
    let register_hostname_input: Entry = builder.object("register_hostname_input").unwrap();
    let register_server_input: Entry = builder.object("register_server_input").unwrap();
    let register_password_input: Entry = builder.object("register_password_input").unwrap();
    let submit_register_button: Button = builder.object("submit_register_button").unwrap();

    (
        register_nickname_input,
        register_username_input,
        register_hostname_input,
        register_server_input,
        register_password_input,
        submit_register_button,
    )
}

fn main_error_window_widgets(builder: &gtk::Builder) -> (Label, Button) {
    let error_explaination_label: Label = builder.object("error_explanation_label").unwrap();
    let close_error_button: Button = builder.object("close_error_button").unwrap();

    (error_explaination_label, close_error_button)
}

fn main_chatroom_window_widgets(
    builder: &gtk::Builder,
) -> (MenuBar, Viewport, Label, Entry, Button, gtk::Box, Label) {
    let _chat_menu_bar: MenuBar = builder.object("chat_menu_bar").unwrap();
    let _chatlog_viewport: Viewport = builder.object("chatlog_viewport").unwrap();
    let chat_history_label: Label = builder.object("chat_history_label").unwrap();
    let chat_input: Entry = builder.object("chat_input").unwrap();
    let chat_input_button: Button = builder.object("chat_input_button").unwrap();
    //let channels_treeview: TreeView = builder.object("channels_treeview").unwrap();
    //let nicknames_treeview: TreeView = builder.object("nicknames_treeview").unwrap();
    let chatbox_sidepanels_box: gtk::Box = builder.object("chatbox_sidepanels_box").unwrap();
    let chatlog_display_label: Label = builder.object("chatlog_display_label").unwrap();
    (
        _chat_menu_bar,
        _chatlog_viewport,
        chat_history_label,
        chat_input,
        chat_input_button,
        //channels_treeview,
        //nicknames_treeview,
        chatbox_sidepanels_box,
        chatlog_display_label,
    )
}

fn nickname_collision_window_widgets(builder: &gtk::Builder) -> (Entry, Button) {
    let nickname_collision_input: Entry = builder.object("nickname_collision_input").unwrap();
    let nickname_collision_button: Button = builder.object("nickname_collision_button").unwrap();

    (nickname_collision_input, nickname_collision_button)
}

fn windows_application_setup(
    application: &gtk::Application,
    login_register_window: &gtk::ApplicationWindow,
    main_register_window: &gtk::ApplicationWindow,
    main_error_window: &gtk::ApplicationWindow,
    main_chatroom_window: &gtk::ApplicationWindow,
    nickname_collision_window: &gtk::ApplicationWindow,
) {
    login_register_window.set_application(Some(application));
    main_register_window.set_application(Some(application));
    main_error_window.set_application(Some(application));
    main_chatroom_window.set_application(Some(application));
    nickname_collision_window.set_application(Some(application));
    login_register_window.show();
}

fn create_and_fill_model(entries: Vec<&str>) -> ListStore {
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
    // Creating the two columns inside the view.
    append_column(&tree, 0);
    append_column(&tree, 1);
    tree
}

fn get_channels_from_list_message(message: &String) -> Vec<&str> {
    let mut channel_names = Vec::<&str>::new();
    let words = message.split('\\');
    for word in words {
        if word.chars().nth(1) != Some('#') {
            continue;
        }
        let word_without_initial_quote = &word[1..]; // "#channel -> #channel
        channel_names.push(word_without_initial_quote);
    }
    channel_names
}
