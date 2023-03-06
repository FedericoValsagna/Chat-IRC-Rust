use gtk::gio;
use gtk::glib;
use gtk::prelude::*;
use gtk::ApplicationWindow;
use gtk::Label;
use krusty_krab::dcc::file_manager::compress_file;
use krusty_krab::interface::events::*;
use krusty_krab::interface::receivers::message_receiver::create_resume_window;
use krusty_krab::interface::receivers::message_receiver::file_extension_from_path;
use std::fs;
use std::sync::Arc;
use std::sync::Mutex;

use krusty_krab::interface::{complementary_functions::*, interface_handler::*, widget_creator::*};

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
        dcc_main_connection_window,
        dcc_chat_main_window,
        dcc_port_enter_window,
        main_login_window,
        dcc_main_choose_file_window,
        dcc_main_downloading_window,
        dcc_main_save_file_window,
    ) = create_windows(&builder).expect("Corrupt XML File");

    //login_register_window widgets
    let register_button = login_register_window_widgets(&builder).expect("Corrupt XML File");

    //main_login_window

    let (
        general_login_button,
        general_register_button,
        nick_login_entry,
        pass_login_entry,
        address_login_entry,
        hostname_login_entry,
    ) = main_login_window_widgets(&builder).expect("Corrupt XML File");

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

    let (dcc_button_accept, dcc_button_cancel) =
        dcc_main_connection_widgets(&builder).expect("Corrupt XML File");

    let (dcc_port_entry, dcc_port_accept, dcc_port_cancel) =
        dcc_port_enter_window_widgets(&builder).expect("Corrupt XML File");

    let (choose_file_port_entry, choose_file_entry, choose_file_accept, choose_file_cancel) =
        dcc_main_choose_file_widgets(&builder).expect("Corrupt XML File");
    let (dcc_porcentage_label, dcc_download_pause) =
        dcc_main_downloading_widgets(&builder).expect("Corrupt XML File");
    let (
        save_file_entry,
        save_file_button,
        save_file_cancel_button,
        save_file_zip_checkbutton,
        save_file_from_label,
        save_file_at_label,
    ) = dcc_main_save_file(&builder).expect("Corrupt XML File");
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
        &dcc_main_connection_window,
        &dcc_chat_main_window,
        &dcc_port_enter_window,
        &main_login_window,
        &dcc_main_choose_file_window,
        &dcc_main_downloading_window,
        &dcc_main_save_file_window,
    ];
    windows_application_setup(application, windows, &main_login_window);

    //
    //
    // Events
    //
    //
    register_button.connect_clicked(
        glib::clone!(@weak login_register_window, @weak main_register_window=> move |_|{
            register_button_event(&login_register_window, &main_register_window);
        }),
    );

    //
    // main_login_window events
    //

    general_login_button.connect_clicked(glib::clone!(@weak client, @weak save_file_from_label, @weak save_file_at_label, @weak dcc_main_downloading_window, @weak application, @weak dcc_porcentage_label, @weak hostname_login_entry, @weak dcc_main_save_file_window, @weak register_port_input, @weak register_username_input, @weak register_realname_input, @weak register_server_input, @weak register_hostname_input, @weak main_login_window, @weak nick_login_entry,@weak pass_login_entry, @weak address_login_entry, @weak error_explaination_label, @weak main_error_window, @weak main_chatroom_window, @weak main_register_window, @weak chat_history_label, @weak nicks_tree, @weak channels_tree, @weak nickname_collision_window, @weak channel_key_window, @weak dcc_main_connection_window,=> move |_| {
        let widgets = (
            nick_login_entry,
            pass_login_entry,
            address_login_entry,
            hostname_login_entry,
            error_explaination_label,
            main_error_window,
            main_chatroom_window,
            main_register_window,
            chat_history_label,
            nicks_tree,
            channels_tree,
            nickname_collision_window,
            channel_key_window,
            dcc_main_connection_window,
            main_login_window,
            register_username_input,
            register_realname_input,
            register_server_input,
            register_hostname_input,
            register_port_input,
            dcc_main_save_file_window,
            dcc_main_downloading_window,
            application,
            dcc_porcentage_label,
            save_file_from_label,
            save_file_at_label
        );

        login_button_event(&client, &widgets);
    }));

    general_register_button.connect_clicked(
        glib::clone!(@weak client, @weak main_login_window, @weak main_register_window => move |_|{
            main_login_window.hide();
            main_register_window.show();
        }),
    );

    //
    // main_register_window events
    //

    submit_register_button.connect_clicked(glib::clone!(@weak client, @weak save_file_from_label, @weak save_file_at_label, @weak dcc_main_downloading_window, @weak dcc_porcentage_label, @weak application, @weak dcc_main_save_file_window, @weak main_login_window,@weak dcc_main_connection_window, @weak register_username_input, @weak register_realname_input, @weak register_server_input, @weak register_port_input, @weak main_register_window, @weak register_password_input ,@weak main_chatroom_window, @weak main_error_window, @weak register_nickname_input, @weak error_explaination_label, @weak register_hostname_input, @weak chat_history_label, @weak channels_tree, @weak nicks_tree, @weak channel_join_button, @weak nickname_collision_window, @weak channel_key_window => move |_| {
        let widgets = (
            register_nickname_input,
            register_username_input,
            register_realname_input,
            register_server_input,
            register_password_input,
            register_hostname_input,
            register_port_input,
            error_explaination_label,
            main_error_window,
            main_chatroom_window,
            main_register_window,
            chat_history_label,
            nicks_tree,
            channels_tree,
            nickname_collision_window,
            channel_key_window,
            dcc_main_connection_window,
            main_login_window,
            dcc_main_save_file_window,
            dcc_main_downloading_window,
            application,
            dcc_porcentage_label,
            save_file_from_label,
            save_file_at_label
        );
        submit_register_button_event(&client, &widgets);
    }));

    //
    // main_chatroom events
    //

    chat_input_button.connect_clicked(glib::clone!(@weak client, @weak main_chatroom_window, @weak chat_history_label, @weak chat_input, @weak chatlog_display_label  => move |_|{
        chat_input_button_event(&client, &chat_input, &chat_history_label, &chatlog_display_label, &main_chatroom_window);
    }));

    channels_tree.connect_cursor_changed(
        glib::clone!(@weak client, @weak chatlog_display_label, @weak chat_history_label, @weak channel_join_button => move |tree_view| {
            channels_tree_event(&client, tree_view, &chat_history_label, &channel_join_button, &chatlog_display_label);
        }),
    );

    nicks_tree.connect_cursor_changed(
        glib::clone!(@weak client, @weak chatlog_display_label, @weak chat_history_label  => move |tree_view| {
            nicks_tree_event(&client, tree_view, &chat_history_label, &chatlog_display_label);
        }),
    );

    channel_join_button.connect_clicked(
        glib::clone!(@weak client, @weak chat_history_label => move |button| {
            channel_join_button_event(&client, button, &chat_history_label);
        }),
    );

    channel_new_button.connect_clicked(glib::clone!(@weak channel_creation_window => move |_| {
        channel_new_button_event(&channel_creation_window);
    }));

    list_users_button.connect_clicked(
        glib::clone!(@weak nicks_tree, @weak client, @weak chat_history_label => move |_| {
                list_users_button_event(&client, &chat_history_label);
        }),
    );

    main_chatroom_window.connect_delete_event(glib::clone!(@weak chat_input, @weak client, @weak chat_history_label => @default-return gtk::Inhibit(false), move |window,_| {
        main_chatroom_window_delete_event(&client, &chat_history_label, &chat_input, window)
    }));

    //
    // main_error_window events
    //

    close_error_button.connect_clicked(
        glib::clone!(@weak main_error_window, @weak error_explaination_label => move |_|{
            close_error_button_event(&error_explaination_label, &main_error_window, &main_chatroom_window);
        }),
    );

    //
    // channel_creation_window events
    //

    channel_creation_accept_button.connect_clicked(glib::clone!(@weak client, @weak channel_creation_window, @weak chat_history_label, @weak channel_creation_name_input, @weak channel_creation_key_input, @weak channel_creation_topic_input, @weak channel_creation_user_limit_input, @weak channel_creation_topic_checkbox, @weak channel_creation_invite_checkbox, @weak channel_creation_private_checkbox, @weak channel_creation_secret_checkbox, @weak channel_creation_moderated_checkbox => move |_| {
        let widgets: ChannelCreationAcceptButtonWidgets = (channel_creation_name_input, channel_creation_key_input, channel_creation_topic_input, channel_creation_user_limit_input, channel_creation_topic_checkbox, channel_creation_invite_checkbox, channel_creation_private_checkbox, channel_creation_secret_checkbox, channel_creation_moderated_checkbox, channel_creation_window);
        channel_creation_accept_button_event(&client, &chat_history_label, &widgets);
    }));

    channel_creation_cancel_button.connect_clicked(
        glib::clone!(@weak channel_creation_window, @weak channel_creation_name_input, @weak channel_creation_key_input, @weak channel_creation_topic_input, @weak channel_creation_user_limit_input, @weak channel_creation_topic_checkbox, @weak channel_creation_invite_checkbox, @weak channel_creation_private_checkbox, @weak channel_creation_secret_checkbox, @weak channel_creation_moderated_checkbox => move |_| {
            let widgets = (channel_creation_name_input,
                channel_creation_key_input,
                channel_creation_topic_input,
                channel_creation_user_limit_input,
                channel_creation_topic_checkbox,
                channel_creation_invite_checkbox,
                channel_creation_private_checkbox,
                channel_creation_secret_checkbox,
                channel_creation_moderated_checkbox,
                channel_creation_window);
            channel_creation_cancel_button_event(&widgets);
        }),
    );

    //
    // nickname_collision_window events
    //
    nickname_collision_button.connect_clicked(
        glib::clone!(@weak client, @weak main_error_window, @weak register_nickname_input, @weak submit_register_button => move |_|{
            nickname_collision_button_event(&nickname_collision_input, &main_error_window, &register_nickname_input, &submit_register_button, &nickname_collision_window);
        }),
    );

    //
    // channel_key_window events
    //

    channel_key_accept_button.connect_clicked(glib::clone!(@weak client, @weak channel_creation_name_input, @weak channel_key_window, @weak chat_history_label => move |_| {
        channel_key_accept_button_event(&client, &channel_key_input, &chat_history_label, &channel_key_window);
    }));

    channel_key_cancel_button.connect_clicked(glib::clone!(@weak channel_key_window => move |_| {
        channel_key_window.hide();
    }));

    //
    // DCC
    //

    chat_input_image_selector.connect_clicked(
        glib::clone!(@weak client, @weak dcc_main_choose_file_window, @weak main_error_window, @weak error_explaination_label => move |_| {
            if let Ok(client) = client.lock() {
                if client.get_current_selected_chat().is_some() {
                    dcc_main_choose_file_window.show();
                } else {
                    show_error("No nickname selected", &main_error_window, &error_explaination_label);
                }
            };
        }),
    );

    chat_input_start_private_chat.connect_clicked(
        glib::clone!(@weak client, @weak main_error_window, @weak error_explaination_label, @weak dcc_port_enter_window => move |_| {
            if let Ok(client) = client.lock() {
                if client.get_current_selected_chat().is_some() {
                    dcc_port_enter_window.show();
                } else {
                    show_error("No nickname selected", &main_error_window, &error_explaination_label);
                }
            };
        }),
    );

    dcc_button_accept.connect_clicked(glib::clone!(@weak application, @weak dcc_main_connection_window, @weak client => move |_| {
        let client_clone = client.clone();
        if let Ok(mut client) = client.lock() {
            if let (Some(receiver), Some(nickname)) = (client.accept_private_chat(), client.nickname_to_dcc.clone()) {
                let (window, dcc_chats, top_nick) = create_dcc_chat_window(client_clone, &application, &nickname);
                window.show();
                dcc_main_connection_window.hide();
                receiver.attach(None, move |message| {
                    if message == "DCC CLOSE" {
                        window.close();
                        return glib::Continue(true);
                    }
                    println!("Incoming DCC message: {:?}", message);
                    let line_to_write = format!("{}: {}", top_nick.text(), message);
                    update_viewport(&dcc_chats, &line_to_write);
                    glib::Continue(true)
                });
            };
        };
    }));

    dcc_button_cancel.connect_clicked(
        glib::clone!(@weak client, @weak dcc_main_connection_window, @weak chat_history_label => move |_| {
            dcc_main_connection_window.hide();
            if let Ok(mut client) = client.lock() {
                if let Some(nick) = client.get_current_selected_chat() {
                    let msg = build_dcc_close_msg(nick.clone());
                    client.msg(&msg, &chat_history_label);
                    client.send_dcc_msg(msg, nick, true);
                }
            };
        }),
    );

    dcc_port_accept.connect_clicked(glib::clone!(@weak client, @weak application, @weak dcc_port_entry, @weak dcc_port_enter_window =>  move |_| {
        let client_clone = client.clone();
        if let Ok(mut client) = client.lock() {
            dcc_port_enter_window.hide();
            let receiver = client.start_private_chat(dcc_port_entry.text().to_string());
            dcc_port_entry.set_text("");
            if let Some((receiver, nickname)) = receiver {
                let (window, dcc_chats, top_nick) = create_dcc_chat_window(client_clone, &application, &nickname);
                receiver.attach(None, glib::clone!(@weak window, @weak dcc_chats, @weak top_nick => @default-return glib::Continue(false), move |message| {
                    if message == "DCC CLOSE" {
                        window.close();
                        return glib::Continue(true);
                    }
                    if message == "DCC CHAT" {
                        top_nick.set_text(&nickname);
                        window.show();
                        return glib::Continue(true);
                    }
                    println!("Incoming DCC message: {:?}", message);
                    let line_to_write = format!("{}: {}", top_nick.text(), message);
                    update_viewport(&dcc_chats, &line_to_write);
                    glib::Continue(true)
                }));
            }

        };
    }));
    dcc_port_cancel.connect_clicked(
        glib::clone!(@weak dcc_port_enter_window, @weak dcc_port_entry => move |_|{
            dcc_port_entry.set_text("");
            dcc_port_enter_window.hide();
        }),
    );

    save_file_button.connect_clicked(glib::clone!(@weak application ,@weak client, @weak dcc_main_save_file_window, @weak chat_history_label, @weak save_file_entry, @weak dcc_porcentage_label, @weak dcc_main_downloading_window => move |_| {
        let client_clone = client.clone();
        if let Ok(mut client) = client.lock() {
            dcc_main_save_file_window.hide();
            dcc_porcentage_label.set_text("0%");
            dcc_main_downloading_window.show();
            let mut own_file_path = save_file_entry.text().to_string();
            save_file_entry.set_text("");
            let receiver = client.accept_file(own_file_path.to_string());
            if let Some((receiver, sender_nick)) = receiver {
                if let Some(client_data) = client.dcc_send_data.get_mut(&sender_nick) {
                    let file_extension = file_extension_from_path(&client_data.sender_file_path);
                    own_file_path = format!("{}{}", own_file_path, file_extension);
                    client_data.own_file_path = Some(own_file_path);
                }
                receiver.attach(None, move |message| {
                    if message == "DCC RESUME" {
                        create_resume_window(&application, sender_nick.clone(), client_clone.clone(), chat_history_label.clone());

                        dcc_main_downloading_window.hide();
                        return glib::Continue(false);
                    }
                    let text = format!("{}%", message);
                    dcc_porcentage_label.set_text(&text);
                    if message == "100" {
                        dcc_main_downloading_window.hide();
                    }
                    glib::Continue(true)
                });
            }

        };
    }));

    save_file_cancel_button.connect_clicked(glib::clone!(@weak client, @weak chat_history_label, @weak dcc_main_save_file_window => move|_| {
        if let Ok(mut client) = client.lock() {
            if let Some(nick_sending_file) = client.nick_sending_file.clone() {
                let msg = build_dcc_close_msg(nick_sending_file);
                client.msg(&msg, &chat_history_label);
                dcc_main_save_file_window.hide();
            }
        };
    }));

    choose_file_accept.connect_clicked(glib::clone!(@weak client, @weak dcc_main_choose_file_window, @weak save_file_zip_checkbutton, @weak choose_file_entry, @weak main_error_window, @weak error_explaination_label => move|_| {
        dcc_main_choose_file_window.hide();
        let port = choose_file_port_entry.text().to_string();
        let mut file_name = choose_file_entry.text().to_string();
        let have_to_zip = save_file_zip_checkbutton.is_active();
        save_file_zip_checkbutton.set_active(false);
        choose_file_entry.set_text("");
        choose_file_port_entry.set_text("");
        if have_to_zip {
            if let Ok(new_file_name) = compress_file(&file_name) {
                file_name = new_file_name;
            } else {
                show_error("Couldn't compress into Zip", &main_error_window, &error_explaination_label);
                return;
            }
        }
        if let (Ok(file_metadata), Ok(mut client)) = (fs::metadata(&file_name), client.lock()) {
            let file_size = file_metadata.len() as usize;
            if let Some((receiver, _nickname)) = client.start_file_sending(file_name, file_size, port) {
                receiver.attach(None, move |_| {
                    glib::Continue(true)
                });
            };
        } else {
            show_error("Invalid file path", &main_error_window, &error_explaination_label);
        };
    }));

    choose_file_cancel.connect_clicked(glib::clone!(@weak dcc_main_choose_file_window => move |_|{
        dcc_main_choose_file_window.hide();
    }));

    dcc_download_pause.connect_clicked(
        glib::clone!(@weak client, @weak chat_history_label => move |_| {
            if let Ok(mut client) = client.lock() {
                if let Some(sender_nick) = client.nick_sending_file.clone() {
                    client.send_dcc_msg("DCC CLOSE".to_string(), sender_nick.to_string(), false);
                    let msg = build_dcc_close_msg(sender_nick);
                    client.msg(&msg, &chat_history_label);
                }
            };
        }),
    );
}

fn create_dcc_chat_window(
    client: Arc<Mutex<InterfaceHandler>>,
    application: &gtk::Application,
    nickname: &str,
) -> (ApplicationWindow, Label, Label) {
    let builder = gtk::Builder::from_string(include_str!("../../interface/Krusty_krab_tp.glade"));
    let (top_nick, chat_history, chat_input, send_button) =
        dcc_chat_main_widgets(&builder).expect("Corrupt XML File");
    let window: ApplicationWindow = builder.object("DCC_chat_main").expect("Corrupt XML File");
    window.set_application(Some(application));
    top_nick.set_text(nickname);

    // Enviar msg
    send_button.connect_clicked(
        glib::clone!(@weak client, @weak top_nick, @weak chat_history, @weak chat_input => move |_| {
            if let Ok(mut client) = client.lock() {
                if let Some(own_nick) = client.get_nickname() {
                    // Get the message written
                    let message = chat_input.text().to_string();
                    let nick = top_nick.text().to_string();
                    // Format the line to write in the UI
                    let line_to_write = format!("{}: {}", own_nick, message);
                    update_viewport(&chat_history, &line_to_write);

                    // Send the DCC message
                    client.send_dcc_msg(message, nick, true);
                    chat_input.delete_text(0, 99999);
                }
            };
        }),
    );

    // Cerrar ventana
    window.connect_delete_event(glib::clone!(@weak chat_input, @weak client, @weak chat_history, @weak top_nick => @default-return gtk::Inhibit(false), move |window,_| {
        if let Ok(mut client) = client.lock() {
            let nick = top_nick.text().to_string();
            client.send_dcc_msg("DCC CLOSE".to_string(), nick, true);
        };
        window.close();
        gtk::Inhibit(false)
    }));
    (window, chat_history, top_nick)
}
