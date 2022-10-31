use std::sync::Arc;
use std::sync::Mutex;
use gtk::gio;
use gtk::glib::MainContext;
use gtk::glib::{self};

use gtk::prelude::*;
use gtk::{self as gtk, ApplicationWindow, Button, Entry, Label, MenuBar, Viewport};
use krusty_krab::utils::{utils};


use krusty_krab::interface::interface_handler::*;



fn main() {
    let client  = Arc::new(Mutex::new(InterfaceHandler::new()));
    let application = gtk::Application::new(Some("com.github.taller"), gio::ApplicationFlags::NON_UNIQUE,);
    let copy_client = client.clone();
    application.connect_activate(move |app|{
        build_ui(app, copy_client.clone());
    });
    application.run();
}

fn build_ui(application: &gtk::Application,client:Arc<Mutex<InterfaceHandler>>) {
    let builder = gtk::Builder::from_string(include_str!("../../interface/Krusty_krab_tp.glade"));
    //Windows
    let (login_register_window, main_register_window, main_error_window, main_chatroom_window) =
        create_windows(&builder);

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
    let (_chat_menu_bar, _chatlog_viewport, chat_history_label, chat_input, chat_input_button) =
        main_chatroom_window_widgets(&builder);

    // Setting up the windows and running the login/register window
    windows_application_setup(
        application,
        &login_register_window,
        &main_register_window,
        &main_error_window,
        &main_chatroom_window,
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
    submit_register_button.connect_clicked(glib::clone!(@weak client ,@weak main_chatroom_window, @weak main_error_window, @weak error_explaination_label, @weak register_hostname_input, @weak chat_history_label => move |_|{
        let nickname = register_nickname_input.text().to_string();
        let username = register_username_input.text().to_string();
        let server = register_server_input.text().to_string();
        let password = register_password_input.text().to_string();
        let hostname = register_hostname_input.text().to_string();
        let address = server.to_string() + ":8080";


        if nickname.is_empty() || username.is_empty() || server.is_empty() || password.is_empty() || !is_a_valid_nickname(&nickname) || !is_valid_ip_v4(&server) {
            error_explaination_label.set_label("Error loading data!!");
            main_error_window.show();
            return;
        }
        else{
            println!("Registrado!");
            {
                let mut client_lock = client.lock().unwrap();
                let receiver = client_lock.client_run(&address).unwrap();
                match client_lock.login(&username, &nickname, &password, &hostname, &server){
                    Ok(()) => {
                        main_chatroom_window.show();
                        main_register_window.hide();
                    }
                    Err(_e) =>{
                        
                    }
                }

                // let client_clone = client.clone();
                receiver.attach(None, move |text| {
                    // let mut client_clone_lock = client_clone.lock().unwrap();
                    // client_clone_lock.send_message("PASS", "fede123");
                    println!("Está llegando el siguiente texto del server al client: {:?}", text);
                    let chat_until_now = &chat_history_label.text().to_string();
                    let new_chat = chat_until_now.to_owned() + "\n" + &text;
                    chat_history_label.set_label(&new_chat);

                    glib::Continue(true)
                });
            }
            
        }
    }));

    //
    // main_chatroom buttons
    //
    chat_input_button.connect_clicked(glib::clone!(@weak client, @weak main_chatroom_window, @weak chat_history_label,  => move |_|{
        let chat_to_send = &chat_input.text().to_string();
        let _hostname = register_hostname_input.text().to_string();

        if chat_to_send.is_empty() {
        } else {
            let index = utils::get_space_index(&chat_to_send);
            let command = utils::command_from_line(&chat_to_send, index);
            //println!("{:?}",command);
            let value = utils::value_from_line(&chat_to_send, index);
            //println!("{:?}",value);
            chat_input.delete_text(0, 99999);

            {
                let mut client_clone = client.lock().unwrap();
                client_clone.send_message(&command, &value).unwrap();
            }
        }
    }));


    //
    // main_error_window buttons
    //
    close_error_button.connect_clicked(glib::clone!(@weak main_error_window => move |_|{
        main_error_window.hide();
    }));
}



//
// Complementary functions
//

fn is_a_valid_nickname(nickname: &String) -> bool {
    let nickname_length = nickname.chars().count();

    nickname_length < 9 && nickname_length > 0
}

fn is_valid_ip_v4(ip_string: &String) -> bool {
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

fn create_windows(
    builder: &gtk::Builder,
) -> (
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
) {
    let login_register_window: ApplicationWindow = builder.object("login_register_window").unwrap();
    let main_register_window: ApplicationWindow = builder.object("main_register_window").unwrap();
    let main_error_window: ApplicationWindow = builder.object("main_error_window").unwrap();
    let main_chatroom_window: ApplicationWindow = builder.object("main_chatroom_window").unwrap();

    (
        login_register_window,
        main_register_window,
        main_error_window,
        main_chatroom_window,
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

fn main_chatroom_window_widgets(builder: &gtk::Builder) -> (MenuBar, Viewport, Label, Entry, Button) {
    let _chat_menu_bar: MenuBar = builder.object("chat_menu_bar").unwrap();
    let _chatlog_viewport: Viewport = builder.object("chatlog_viewport").unwrap();
    let chat_history_label: Label = builder.object("chat_history_label").unwrap();
    let chat_input: Entry = builder.object("chat_input").unwrap();
    let chat_input_button: Button = builder.object("chat_input_button").unwrap();

    (
        _chat_menu_bar,
        _chatlog_viewport,
        chat_history_label,
        chat_input,
        chat_input_button,
    )
}

fn windows_application_setup(
    application: &gtk::Application,
    login_register_window: &gtk::ApplicationWindow,
    main_register_window: &gtk::ApplicationWindow,
    main_error_window: &gtk::ApplicationWindow,
    main_chatroom_window: &gtk::ApplicationWindow,
) {
    login_register_window.set_application(Some(application));
    main_register_window.set_application(Some(application));
    main_error_window.set_application(Some(application));
    main_chatroom_window.set_application(Some(application));
    login_register_window.show();
}