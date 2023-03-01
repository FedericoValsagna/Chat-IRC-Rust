use gtk::{glib, traits::WidgetExt, ApplicationWindow};
use gtk::{Label};
use std::sync::{Arc, Mutex};

use crate::{
    errors::error_res::*,
    interface::{
        complementary_functions::*, errors::error_message_from_error,
        interface_handler::InterfaceHandler,
    },
};

pub fn error_receiver_function(
    client: Arc<Mutex<InterfaceHandler>>,
    text: String,
    nickname_collision_window: ApplicationWindow,
    channel_key_window: ApplicationWindow,
    error_label: Label,
    error_window: ApplicationWindow,
) -> glib::Continue {
    match text.as_str() {
        ERR_NICKCOLLISION => {
            if let Ok(mut client) = client.lock() {
                client.nickname_collision = true;
                nickname_collision_window.show();
            }
        }
        ERR_BADCHANNELKEY => {
            channel_key_window.show();
        }
        _ => {
            if let Some(response) = error_message_from_error(&text) {
                // error_label.set_label(&response);
                // error_window.show();
                show_error(&response, &error_window, &error_label);
            }
        }
    }
    glib::Continue(true)
}
