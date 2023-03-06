use gtk::{prelude::*, CellRendererText, CheckButton, ListStore, TreeView, TreeViewColumn};
use gtk::{ApplicationWindow, Button, Entry, Label, Viewport};

pub type AppsWindows = (
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
);
/// Returns all the ApplicationWindows of the application
pub fn create_windows(builder: &gtk::Builder) -> Option<AppsWindows> {
    let login_register_window = builder.object("login_register_window")?;
    let main_register_window = builder.object("main_register_window")?;
    let main_error_window = builder.object("main_error_window")?;
    let main_chatroom_window = builder.object("main_chatroom_window")?;
    let nickname_collision_window = builder.object("nickname_collision_window")?;
    let channel_creation_window = builder.object("channel_creation_window")?;
    let channel_key_window = builder.object("channel_key_window")?;
    let dcc_main_connection = builder.object("DCC_main_connection")?;
    let dcc_chat_main_window = builder.object("DCC_chat_main")?;
    let dcc_port_enter_window = builder.object("dcc_port_enter_window")?;
    let main_login_window = builder.object("main_login_window")?;
    let dcc_main_choose_file_window = builder.object("DCC_main_choose_file")?;
    let dcc_main_downloading_window = builder.object("DCC_main_downloading")?;
    let dcc_main_save_file_window = builder.object("DCC_main_save_file")?;
    Some((
        login_register_window,
        main_register_window,
        main_error_window,
        main_chatroom_window,
        nickname_collision_window,
        channel_creation_window,
        channel_key_window,
        dcc_main_connection,
        dcc_chat_main_window,
        dcc_port_enter_window,
        main_login_window,
        dcc_main_choose_file_window,
        dcc_main_downloading_window,
        dcc_main_save_file_window,
    ))
}

pub fn main_login_window_widgets(
    builder: &gtk::Builder,
) -> Option<(Button, Button, Entry, Entry, Entry, Entry)> {
    let nick_login_entry = builder.object("nick_login_entry")?;
    let pass_login_entry = builder.object("pass_login_entry")?;
    let address_login_entry = builder.object("address_login_entry")?;
    let general_login_button = builder.object("general_login_button")?;
    let general_register_button = builder.object("general_register_button")?;
    let hostname_login_entry = builder.object("hostname_login_entry")?;
    Some((
        general_login_button,
        general_register_button,
        nick_login_entry,
        pass_login_entry,
        address_login_entry,
        hostname_login_entry,
    ))
}

/// Returns all the widgets of the login_register_window
pub fn login_register_window_widgets(builder: &gtk::Builder) -> Option<Button> {
    let register_button: Button = builder.object("register_button")?;
    Some(register_button)
}

pub type MainRegisterWindowWidgets = (Entry, Entry, Entry, Entry, Entry, Entry, Entry, Button);
/// Returns all the widgets of the main_register_window
pub fn main_register_window_widgets(builder: &gtk::Builder) -> Option<MainRegisterWindowWidgets> {
    let register_nickname_input: Entry = builder.object("register_nickname_input")?;
    let register_username_input: Entry = builder.object("register_username_input")?;
    let register_realname_input: Entry = builder.object("register_realname_input")?;
    let register_hostname_input: Entry = builder.object("register_hostname_input")?;
    let register_server_input: Entry = builder.object("register_server_input")?;
    let register_port_input: Entry = builder.object("register_port_input")?;
    let register_password_input: Entry = builder.object("register_password_input")?;
    let submit_register_button: Button = builder.object("submit_register_button")?;

    Some((
        register_nickname_input,
        register_username_input,
        register_realname_input,
        register_hostname_input,
        register_server_input,
        register_port_input,
        register_password_input,
        submit_register_button,
    ))
}

/// Returns all the widgets of the main_error_window
pub fn main_error_window_widgets(builder: &gtk::Builder) -> Option<(Label, Button)> {
    let error_label: Label = builder.object("error_explanation_label")?;
    let close_error_button: Button = builder.object("close_error_button")?;

    Some((error_label, close_error_button))
}

/// All the widgets of the Main chatroom window
pub type MainchatroomWidgets = (
    Viewport,
    Label,
    Entry,
    Button,
    Button,
    gtk::Box,
    Label,
    Button,
    Button,
    Button,
    gtk::Box,
    gtk::Box,
    gtk::Box,
    Button,
);

/// Returns all the widgets of the main_chatroom_window
pub fn main_chatroom_window_widgets(builder: &gtk::Builder) -> Option<MainchatroomWidgets> {
    let _chatlog_viewport: Viewport = builder.object("chatlog_viewport")?;
    let chat_history_label: Label = builder.object("chat_history_label")?;
    let chat_input: Entry = builder.object("chat_input")?;
    let chat_input_button: Button = builder.object("chat_input_button")?;
    let chat_input_image_selector: Button = builder.object("chat_input_image_selector")?;
    let chatbox_sidepanels_box: gtk::Box = builder.object("chatbox_sidepanels_box")?;
    let chatlog_display_label: Label = builder.object("chatlog_display_label")?;
    let channels_box: gtk::Box = builder.object("channels_box")?;
    let nicks_box: gtk::Box = builder.object("nicks_box")?;
    let list_users_button: Button = builder.object("list_users_button")?;
    let channel_join_button: Button = builder.object("channel_join_button")?;
    let channel_new_button: Button = builder.object("channel_new_button")?;
    let channel_buttons_box: gtk::Box = builder.object("channel_buttons_box")?;
    let chat_input_private_chat: Button = builder.object("chat_input_private_chat")?;
    Some((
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
        chat_input_private_chat,
    ))
}

/// Returns all the widgets of the nickname_collision_window
pub fn nickname_collision_window_widgets(builder: &gtk::Builder) -> Option<(Entry, Button)> {
    let nickname_collision_input: Entry = builder.object("nickname_collision_input")?;
    let nickname_collision_button: Button = builder.object("nickname_collision_button")?;

    Some((nickname_collision_input, nickname_collision_button))
}

/// Returns all the widgets of the channel_key_window
pub fn channel_key_window_widgets(builder: &gtk::Builder) -> Option<(Entry, Button, Button)> {
    let channel_key_input: Entry = builder.object("channel_key_input")?;
    let channel_key_accept_button: Button = builder.object("channel_key_accept_button")?;
    let channel_key_cancel_button: Button = builder.object("channel_key_cancel_button")?;
    Some((
        channel_key_input,
        channel_key_accept_button,
        channel_key_cancel_button,
    ))
}

/// All the widgets of the Channel creation window
type ChannelCreationWindowWidgets = (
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
);

/// Returns all the widgets of the channel_creation_window
pub fn channel_creation_window_widgets(
    builder: &gtk::Builder,
) -> Option<ChannelCreationWindowWidgets> {
    let channel_creation_name_input: Entry = builder.object("channel_creation_name_input")?;
    let channel_creation_key_input: Entry = builder.object("channel_creation_key_input")?;
    let channel_creation_topic_input: Entry = builder.object("channel_creation_topic_input")?;
    let channel_creation_user_limit_input: Entry =
        builder.object("channel_creation_user_limit_input")?;
    let channel_creation_topic_checkbox: CheckButton =
        builder.object("channel_creation_topic_checkbox")?;
    let channel_creation_invite_checkbox: CheckButton =
        builder.object("channel_creation_invite_checkbox")?;
    let channel_creation_private_checkbox: CheckButton =
        builder.object("channel_creation_private_checkbox")?;
    let channel_creation_secret_checkbox: CheckButton =
        builder.object("channel_creation_secret_checkbox")?;
    let channel_creation_moderated_checkbox: CheckButton =
        builder.object("channel_creation_moderated_checkbox")?;
    let channel_creation_accept_button: Button =
        builder.object("channel_creation_accept_button")?;
    let channel_creation_cancel_button: Button =
        builder.object("channel_creation_cancel_button")?;

    Some((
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
    ))
}

pub fn dcc_main_connection_widgets(builder: &gtk::Builder) -> Option<(Button, Button)> {
    let dcc_button_accept: Button = builder.object("dcc_button_accept")?;
    let dcc_button_cancel: Button = builder.object("dcc_button_cancel")?;
    Some((dcc_button_accept, dcc_button_cancel))
}

pub fn dcc_chat_main_widgets(builder: &gtk::Builder) -> Option<(Label, Label, Entry, Button)> {
    let name_of_peer = builder.object("name_of_peer")?;
    let dcc_chat_history = builder.object("dcc_chat_history")?;
    let dcc_chat_input = builder.object("dcc_chat_input")?;
    let button_send_dcc = builder.object("button_send_dcc")?;

    Some((
        name_of_peer,
        dcc_chat_history,
        dcc_chat_input,
        button_send_dcc,
    ))
}

pub fn dcc_port_enter_window_widgets(builder: &gtk::Builder) -> Option<(Entry, Button, Button)> {
    let dcc_port_entry = builder.object("dcc_port_entry")?;
    let dcc_port_accept = builder.object("dcc_port_accept")?;
    let dcc_port_cancel = builder.object("dcc_port_cancel")?;
    Some((dcc_port_entry, dcc_port_accept, dcc_port_cancel))
}

pub fn dcc_main_choose_file_widgets(
    builder: &gtk::Builder,
) -> Option<(Entry, Entry, Button, Button)> {
    let choose_file_port_entry = builder.object("choose_file_port")?;
    let choose_file_entry = builder.object("choose_file_input")?;
    let choose_file_accept = builder.object("choose_file_accept")?;
    let choose_file_cancel = builder.object("choose_file_cancel")?;
    Some((
        choose_file_port_entry,
        choose_file_entry,
        choose_file_accept,
        choose_file_cancel,
    ))
}

pub fn dcc_main_downloading_widgets(builder: &gtk::Builder) -> Option<(Label, Button)> {
    let dcc_porcentage_label = builder.object("dcc_porcentage_label")?;
    let dcc_download_pause = builder.object("dcc_download_pause")?;
    Some((dcc_porcentage_label, dcc_download_pause))
}

pub fn dcc_main_save_file(
    builder: &gtk::Builder,
) -> Option<(Entry, Button, Button, CheckButton, Label, Label)> {
    let save_file_entry = builder.object("save_file_input")?;
    let save_file_button = builder.object("save_file_button")?;
    let save_file_cancel_button = builder.object("save_file_cancel")?;
    let save_file_zip_checkbutton = builder.object("save_file_zip_checkbutton")?;
    let save_file_from_label = builder.object("save_file_from_label")?;
    let save_file_at_label = builder.object("save_file_at_label")?;
    Some((
        save_file_entry,
        save_file_button,
        save_file_cancel_button,
        save_file_zip_checkbutton,
        save_file_from_label,
        save_file_at_label,
    ))
}
/// Sets the application for all the windows of the application
pub fn windows_application_setup(
    application: &gtk::Application,
    windows: Vec<&ApplicationWindow>,
    first_window: &ApplicationWindow,
) {
    for window in windows {
        window.set_application(Some(application));
    }
    first_window.show();
}

/// Creates the list store with the entries given by parameter
pub fn create_and_fill_model(entries: &[String]) -> ListStore {
    // Creation of a model with two rows.
    let model = ListStore::new(&[u32::static_type(), String::static_type()]);

    // Filling up the tree view.
    for (i, entry) in entries.iter().enumerate() {
        model.insert_with_values(None, &[(0, &(i as u32 + 1)), (1, &entry)]);
    }
    model
}

/// Appends a column to a treeview
pub fn append_column(tree: &TreeView, id: i32) {
    let column = TreeViewColumn::new();
    let cell = CellRendererText::new();

    TreeViewColumnExt::pack_start(&column, &cell, true);
    // Association of the view's column with the model's `id` column.
    TreeViewColumnExt::add_attribute(&column, &cell, "text", id);
    tree.append_column(&column);
}

/// Creates the treeview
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
