use gtk::glib;
use gtk::prelude::*;
use gtk::{self as gtk, ApplicationWindow, Button, Entry, Label, MenuBar, Viewport};
use krusty_krab::parser::parser;

fn main() {
    let application = gtk::Application::new(Some("com.github.taller"), Default::default());
    application.connect_activate(build_ui);
    application.run();
}

fn build_ui(application: &gtk::Application) {
    let builder = gtk::Builder::from_string(include_str!("../../interface/Krusty_krab_tp.glade"));

    //Windows
    let (
        login_register_window,
        main_register_window,
        main_login_window,
        main_error_window,
        main_chatroom_window,
    ) = create_windows(&builder);

    //login_register_window widgets
    let (register_button, login_button) = login_register_window_widgets(&builder);

    //main_register_window widgets
    let (
        register_nickname_input,
        register_username_input,
        register_hostname_input,
        register_server_input,
        register_password_input,
        submit_register_button,
    ) = main_register_window_widgets(&builder);

    // main_login_window widgets
    let (login_nickname_input, login_username_input, login_password_input, submit_login_button) =
        main_login_window_widgets(&builder);

    // main_error_window widgets
    let (error_explaination_label, close_error_button) = main_error_window_widgets(&builder);

    // main_chatroom_box widgets
    let (_chat_menu_bar, _chatlog_viewport, _chat_input) = main_chatroom_window_widgets(&builder);

    // Setting up the windows and running the login/register window
    windows_application_setup(
        application,
        &login_register_window,
        &main_register_window,
        &main_login_window,
        &main_error_window,
        &main_chatroom_window,
    );

    //
    // Button events
    //

    //
    // login_register_window buttons
    //
    login_button.connect_clicked(
        glib::clone!(@weak login_register_window, @weak main_login_window => move |_|{
            login_register_window.close();
            main_login_window.show();
        }),
    );

    register_button.connect_clicked(
        glib::clone!(@weak login_register_window, @weak main_register_window=> move |_|{
            login_register_window.close();
            main_register_window.show();
        }),
    );

    //
    // main_register_window buttons
    //
    submit_register_button.connect_clicked(glib::clone!(@weak main_chatroom_window, @weak main_error_window, @weak error_explaination_label => move |_|{
        let nickname = register_nickname_input.text().to_string();
        let username = register_username_input.text().to_string();
        let hostname = register_hostname_input.text().to_string();
        let server = register_server_input.text().to_string();
        let password = register_password_input.text().to_string();

        //
        // Client side validations
        //
        if nickname.is_empty() || username.is_empty() || hostname.is_empty() || server.is_empty() || password.is_empty() || !is_a_valid_nickname(&nickname) || !is_valid_ip_v4(&hostname) || !is_valid_ip_v4(&server) {
            error_explaination_label.set_label("Error loading data!!");
            main_error_window.show();
            return;
        }

        //
        // Send Pass message
        //
        let message_parameters = format!("{}", password);
        match parser::new_message("PASS", &message_parameters){
            Ok(_) => {

            }
            Err(error) => {
                match error {
                    _err_need_more_params => {
                        error_explaination_label.set_label("Please enter a password");
                    }
                    _err_already_registred => {
                        error_explaination_label.set_label("Error loading data!!"); // Tampoco sé que va acá
                    }
                }
                main_error_window.show();
                return;
            }
        }
        println!("Registrado!");
        main_chatroom_window.show();
        main_register_window.hide();

        //
        // Send User message
        //
        let message_parameters = format!("{} {} {} {}", username, hostname, server, username);  //TODO: Aparentemente hay que poner un realname tmb (Ahora mismo estoy poniendo el username 2 veces)
        match parser::new_message("USER", &message_parameters){
            Ok(_) => {

            }
            Err(error) =>{
                match error {
                    _err_need_more_params => {
                        error_explaination_label.set_label("Error loading data!!");
                    }
                    _err_already_registred => {
                        error_explaination_label.set_label("Couldn't create account. This account already exists");
                    }
                }
                main_error_window.show();
                return;
            }
        };

        //
        // Send Nick message
        //
        let message_parameters = format!("{} {}", nickname, 0);     //Verificar que esté correcto que hardcodee un 0 en el hopcount
        match parser::new_message("NICK", &message_parameters){
            Ok(_) => {

            }
            Err(error) => {
                match error {
                    _err_no_nickname_given =>{
                        error_explaination_label.set_label("Please enter a nickname");
                    }
                    _err_erroneus_nickname =>{
                        error_explaination_label.set_label("Nickname length can't be greather than 9 characters");
                    }
                    _err_nickname_in_use => {
                        error_explaination_label.set_label("Please enter another nickname, thiserror_explanataion_label one is already in use");
                    }
                    _err_nick_collision => {
                        error_explaination_label.set_label("Please enter another nickname, this one is already in use"); // No se si es esto lo que tengo que hacer acá
                    }
                }
                main_error_window.show();
                return;
            }
        }
    }));

    //
    // main_login_window buttons
    //
    submit_login_button.connect_clicked(glib::clone!(@weak main_chatroom_window, @weak main_login_window, @weak main_error_window, @weak error_explaination_label => move |_|{
        let nickname = login_nickname_input.text().to_string();
        let username = login_username_input.text().to_string();
        let password = login_password_input.text().to_string();
        if nickname.is_empty() || username.is_empty() || password.is_empty() || !is_a_valid_nickname(&nickname){
            error_explaination_label.set_label("Error loading data!!");
            main_error_window.show();
        }
        else{
            //Client.login(nickname,username,password)
            println!("Logeado");
            main_chatroom_window.show();
            main_login_window.close();
        }

    }));

    //
    // main_chatroom buttons
    //

    //
    // main_error_window buttons
    //
    close_error_button.connect_clicked(glib::clone!(@weak main_error_window => move |_|{
        main_error_window.hide();
    }));
}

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
    ApplicationWindow,
) {
    let login_register_window: ApplicationWindow = builder.object("login_register_window").unwrap();
    let main_register_window: ApplicationWindow = builder.object("main_register_window").unwrap();
    let main_login_window: ApplicationWindow = builder.object("main_login_window").unwrap();
    let main_error_window: ApplicationWindow = builder.object("main_error_window").unwrap();
    let main_chatroom_window: ApplicationWindow = builder.object("main_chatroom_window").unwrap();

    (
        login_register_window,
        main_register_window,
        main_login_window,
        main_error_window,
        main_chatroom_window,
    )
}

fn login_register_window_widgets(builder: &gtk::Builder) -> (Button, Button) {
    let register_button: Button = builder.object("register_button").unwrap();
    let login_button: Button = builder.object("login_button").unwrap();

    (register_button, login_button)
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

fn main_login_window_widgets(builder: &gtk::Builder) -> (Entry, Entry, Entry, Button) {
    let login_nickname_input: Entry = builder.object("login_nickname_input").unwrap();
    let login_username_input: Entry = builder.object("login_username_input").unwrap();
    let login_password_input: Entry = builder.object("login_password_input").unwrap();
    let submit_login_button: Button = builder.object("submit_login_button").unwrap();

    (
        login_nickname_input,
        login_username_input,
        login_password_input,
        submit_login_button,
    )
}

fn main_error_window_widgets(builder: &gtk::Builder) -> (Label, Button) {
    let error_explaination_label: Label = builder.object("error_explanation_label").unwrap();
    let close_error_button: Button = builder.object("close_error_button").unwrap();

    (error_explaination_label, close_error_button)
}

fn main_chatroom_window_widgets(builder: &gtk::Builder) -> (MenuBar, Viewport, Entry) {
    let _chat_menu_bar: MenuBar = builder.object("chat_menu_bar").unwrap();
    let _chatlog_viewport: Viewport = builder.object("chatlog_viewport").unwrap();
    let _chat_input: Entry = builder.object("chat_input").unwrap();

    (_chat_menu_bar, _chatlog_viewport, _chat_input)
}

fn windows_application_setup(
    application: &gtk::Application,
    login_register_window: &gtk::ApplicationWindow,
    main_register_window: &gtk::ApplicationWindow,
    main_login_window: &gtk::ApplicationWindow,
    main_error_window: &gtk::ApplicationWindow,
    main_chatroom_window: &gtk::ApplicationWindow,
) {
    login_register_window.set_application(Some(application));
    main_register_window.set_application(Some(application));
    main_login_window.set_application(Some(application));
    main_error_window.set_application(Some(application));
    main_chatroom_window.set_application(Some(application));
    login_register_window.show();
}
