use gtk::{prelude::*, CellRendererText, CheckButton, ListStore, TreeView, TreeViewColumn};
use gtk::{ApplicationWindow, Button, Entry, Label, Viewport};

/// Returns all the ApplicationWindows of the application
pub fn create_windows(
    builder: &gtk::Builder,
) -> Option<(
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
    ApplicationWindow,
)> {
    let login_register_window: ApplicationWindow = builder.object("login_register_window")?;
    let main_register_window: ApplicationWindow = builder.object("main_register_window")?;
    let main_error_window: ApplicationWindow = builder.object("main_error_window")?;
    let main_chatroom_window: ApplicationWindow = builder.object("main_chatroom_window")?;
    let nickname_collision_window: ApplicationWindow =
        builder.object("nickname_collision_window")?;
    let channel_creation_window: ApplicationWindow = builder.object("channel_creation_window")?;
    let channel_key_window: ApplicationWindow = builder.object("channel_key_window")?;

    Some((
        login_register_window,
        main_register_window,
        main_error_window,
        main_chatroom_window,
        nickname_collision_window,
        channel_creation_window,
        channel_key_window,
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
    let error_explaination_label: Label = builder.object("error_explanation_label")?;
    let close_error_button: Button = builder.object("close_error_button")?;

    Some((error_explaination_label, close_error_button))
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
    let chat_input_start_private_chat: Button = builder.object("chat_input_start_private_chat")?;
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
        chat_input_start_private_chat,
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
