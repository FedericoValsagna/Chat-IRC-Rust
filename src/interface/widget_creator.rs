use gtk::{prelude::*, CellRendererText, CheckButton, ListStore, TreeView, TreeViewColumn};
use gtk::{ApplicationWindow, Button, Entry, Label, MenuBar, Viewport};

/// Returns all the ApplicationWindows of the application
pub fn create_windows(
    builder: &gtk::Builder,
) -> (
    ApplicationWindow,
    ApplicationWindow,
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
    let channel_creation_window: ApplicationWindow =
        builder.object("channel_creation_window").unwrap();
    let channel_key_window: ApplicationWindow = builder.object("channel_key_window").unwrap();

    (
        login_register_window,
        main_register_window,
        main_error_window,
        main_chatroom_window,
        nickname_collision_window,
        channel_creation_window,
        channel_key_window,
    )
}

/// Returns all the widgets of the login_register_window
pub fn login_register_window_widgets(builder: &gtk::Builder) -> Button {
    let register_button: Button = builder.object("register_button").unwrap();

    register_button
}

/// Returns all the widgets of the main_register_window
pub fn main_register_window_widgets(
    builder: &gtk::Builder,
) -> (Entry, Entry, Entry, Entry, Entry, Entry, Entry, Button) {
    let register_nickname_input: Entry = builder.object("register_nickname_input").unwrap();
    let register_username_input: Entry = builder.object("register_username_input").unwrap();
    let register_realname_input: Entry = builder.object("register_realname_input").unwrap();
    let register_hostname_input: Entry = builder.object("register_hostname_input").unwrap();
    let register_server_input: Entry = builder.object("register_server_input").unwrap();
    let register_port_input: Entry = builder.object("register_port_input").unwrap();
    let register_password_input: Entry = builder.object("register_password_input").unwrap();
    let submit_register_button: Button = builder.object("submit_register_button").unwrap();

    (
        register_nickname_input,
        register_username_input,
        register_realname_input,
        register_hostname_input,
        register_server_input,
        register_port_input,
        register_password_input,
        submit_register_button,
    )
}

/// Returns all the widgets of the main_error_window
pub fn main_error_window_widgets(builder: &gtk::Builder) -> (Label, Button) {
    let error_explaination_label: Label = builder.object("error_explanation_label").unwrap();
    let close_error_button: Button = builder.object("close_error_button").unwrap();

    (error_explaination_label, close_error_button)
}

pub type MainchatroomWidgets = (
    MenuBar,
    Viewport,
    Label,
    Entry,
    Button,
    gtk::Box,
    Label,
    Button,
    Button,
    Button,
    gtk::Box,
    gtk::Box,
    gtk::Box,
);
/// Returns all the widgets of the main_chatroom_window
pub fn main_chatroom_window_widgets(
    builder: &gtk::Builder,
) -> MainchatroomWidgets {
    let _chat_menu_bar: MenuBar = builder.object("chat_menu_bar").unwrap();
    let _chatlog_viewport: Viewport = builder.object("chatlog_viewport").unwrap();
    let chat_history_label: Label = builder.object("chat_history_label").unwrap();
    let chat_input: Entry = builder.object("chat_input").unwrap();
    let chat_input_button: Button = builder.object("chat_input_button").unwrap();
    let chatbox_sidepanels_box: gtk::Box = builder.object("chatbox_sidepanels_box").unwrap();
    let chatlog_display_label: Label = builder.object("chatlog_display_label").unwrap();
    let channels_box: gtk::Box = builder.object("channels_box").unwrap();
    let nicks_box: gtk::Box = builder.object("nicks_box").unwrap();
    let list_users_button: Button = builder.object("list_users_button").unwrap();
    let channel_join_button: Button = builder.object("channel_join_button").unwrap();
    let channel_new_button: Button = builder.object("channel_new_button").unwrap();
    let channel_buttons_box: gtk::Box = builder.object("channel_buttons_box").unwrap();
    (
        _chat_menu_bar,
        _chatlog_viewport,
        chat_history_label,
        chat_input,
        chat_input_button,
        chatbox_sidepanels_box,
        chatlog_display_label,
        list_users_button,
        channel_join_button,
        channel_new_button,
        channels_box,
        nicks_box,
        channel_buttons_box,
    )
}

/// Returns all the widgets of the nickname_collision_window
pub fn nickname_collision_window_widgets(builder: &gtk::Builder) -> (Entry, Button) {
    let nickname_collision_input: Entry = builder.object("nickname_collision_input").unwrap();
    let nickname_collision_button: Button = builder.object("nickname_collision_button").unwrap();

    (nickname_collision_input, nickname_collision_button)
}

pub fn channel_key_window_widgets(builder: &gtk::Builder) -> (Entry, Button, Button) {
    let channel_key_input: Entry = builder.object("channel_key_input").unwrap();
    let channel_key_accept_button: Button = builder.object("channel_key_accept_button").unwrap();
    let channel_key_cancel_button: Button = builder.object("channel_key_cancel_button").unwrap();
    (
        channel_key_input,
        channel_key_accept_button,
        channel_key_cancel_button,
    )
}

/// Returns all the widgets of the channel_creation_window
pub fn channel_creation_window_widgets(
    builder: &gtk::Builder,
) -> (
    Entry,
    Entry,
    Entry,
    Entry,
    CheckButton,
    CheckButton,
    CheckButton,
    CheckButton,
    CheckButton,
    Button,
    Button,
) {
    let channel_creation_name_input: Entry = builder.object("channel_creation_name_input").unwrap();
    let channel_creation_key_input: Entry = builder.object("channel_creation_key_input").unwrap();
    let channel_creation_topic_input: Entry =
        builder.object("channel_creation_topic_input").unwrap();
    let channel_creation_user_limit_input: Entry =
        builder.object("channel_creation_user_limit_input").unwrap();
    let channel_creation_topic_checkbox: CheckButton =
        builder.object("channel_creation_topic_checkbox").unwrap();
    let channel_creation_invite_checkbox: CheckButton =
        builder.object("channel_creation_invite_checkbox").unwrap();
    let channel_creation_private_checkbox: CheckButton =
        builder.object("channel_creation_private_checkbox").unwrap();
    let channel_creation_secret_checkbox: CheckButton =
        builder.object("channel_creation_secret_checkbox").unwrap();
    let channel_creation_moderated_checkbox: CheckButton = builder
        .object("channel_creation_moderated_checkbox")
        .unwrap();
    let channel_creation_accept_button: Button =
        builder.object("channel_creation_accept_button").unwrap();
    let channel_creation_cancel_button: Button =
        builder.object("channel_creation_cancel_button").unwrap();

    (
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
    )
}


/// Sets the application for all the windows of the application
pub fn windows_application_setup(
    application: &gtk::Application,
    // login_register_window: &gtk::ApplicationWindow,
    // main_register_window: &gtk::ApplicationWindow,
    // main_error_window: &gtk::ApplicationWindow,
    // main_chatroom_window: &gtk::ApplicationWindow,
    // nickname_collision_window: &gtk::ApplicationWindow,
    // channel_creation_window: &gtk::ApplicationWindow,
    // channel_key_window: &gtk::ApplicationWindow,
    windows: Vec<&ApplicationWindow>,
    first_window: &ApplicationWindow,
) {
    // login_register_window.set_application(Some(application));
    // main_register_window.set_application(Some(application));
    // main_error_window.set_application(Some(application));
    // main_chatroom_window.set_application(Some(application));
    // nickname_collision_window.set_application(Some(application));
    // channel_creation_window.set_application(Some(application));
    // channel_key_window.set_application(Some(application));
    // login_register_window.show();

    for window in windows {
        window.set_application(Some(application));
    }
    first_window.show();
}

pub fn create_and_fill_model(entries: &[String]) -> ListStore {
    // Creation of a model with two rows.
    let model = ListStore::new(&[u32::static_type(), String::static_type()]);

    // Filling up the tree view.
    for (i, entry) in entries.iter().enumerate() {
        model.insert_with_values(None, &[(0, &(i as u32 + 1)), (1, &entry)]);
    }
    model
}

pub fn append_column(tree: &TreeView, id: i32) {
    let column = TreeViewColumn::new();
    let cell = CellRendererText::new();

    TreeViewColumnExt::pack_start(&column, &cell, true);
    // Association of the view's column with the model's `id` column.
    TreeViewColumnExt::add_attribute(&column, &cell, "text", id);
    tree.append_column(&column);
}

pub fn create_and_setup_view() -> TreeView {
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
