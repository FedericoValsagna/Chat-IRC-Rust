use std::{
    collections::{HashMap, VecDeque},
    io::{BufRead, BufReader},
    net::TcpStream,
    str,
    sync::{mpsc, Arc, Mutex},
    thread,
};

use gtk::{
    glib::{self, Receiver, Sender},
    Label,
};

use crate::{
    dcc::{connection::*, get_type, is_dcc_msg, wrap_dcc_message, DccSendData, DccTypes},
    interface::{
        display_modes::NamesDisplayMode, receivers::message_receiver::file_extension_from,
    },
    message::{Message, ServerMessage},
    parser,
    utils::utility_functions::line_ends_with_crlf,
};

use super::complementary_functions::{is_message_a, update_viewport};
const ERROR_RESPONSE: &str = "ERR_";
const REPLY_RESPONSE: &str = "RPL_";

pub type ServerMessagesChannelsReceivers =
    Result<(Receiver<ServerMessage>, Receiver<String>, Receiver<String>), std::io::Error>;
/// This struct handles the connection to the server, and it also keeps useful information to the client side application.
/// socket: Is the TCPStream that handles the connection to the server
/// nickname: nickname of the client
/// current_selected_chat: Keeps the focused chat of the UI
/// names_display_mode: Keeps the mode in which the UI interprets the Names message
/// chats: Keeps the conversations of the channels and users with this client
/// nickname_collision: Tells if a nickname collision is happening
pub struct InterfaceHandler {
    pub socket: Option<TcpStream>,
    pub nickname: Option<String>,
    pub hostname: Option<String>,
    current_selected_chat: Option<String>,
    names_display_modes: Option<NamesDisplayMode>,
    chats: HashMap<String, Vec<ChatMessage>>,
    pub pending_messages_queue: VecDeque<String>,
    pub nickname_collision: bool,
    pub private_chat_channels: HashMap<String, mpsc::Sender<String>>,
    pub file_channels: HashMap<String, mpsc::Sender<String>>,
    pub address_to_dcc: Option<String>,
    pub nickname_to_dcc: Option<String>,
    _sender_to_ui: Option<Arc<Mutex<Sender<String>>>>,
    pub nick_sending_file: Option<String>,
    pub file_path: Option<String>,
    pub file_size: Option<usize>,
    pub file_position: Option<usize>,
    pub dcc_send_data: HashMap<String, DccSendData>,
}

/// This struct helps to save messages, keeping both the message itself and its sender
/// sender: Sender of the message
/// message: The message itself
#[derive(Debug)]
pub struct ChatMessage {
    sender: String,
    message: String,
}

impl Default for InterfaceHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl InterfaceHandler {
    /// Creates a new instance of Interface Handler
    pub fn new() -> Self {
        Self {
            socket: None,
            nickname: None,
            hostname: None,
            current_selected_chat: None,
            names_display_modes: Some(NamesDisplayMode::NicksOfChannels),
            chats: HashMap::<String, Vec<ChatMessage>>::new(),
            pending_messages_queue: VecDeque::<String>::new(),
            nickname_collision: false,
            private_chat_channels: HashMap::new(),
            file_channels: HashMap::new(),
            address_to_dcc: None,
            nickname_to_dcc: None,
            _sender_to_ui: None,
            file_path: None,
            file_size: None,
            file_position: None,
            dcc_send_data: HashMap::new(),
            nick_sending_file: None,
        }
    }

    /// Receives the sender of a message, the message itself and the chatting entity, which is either a client or a channel and saves the new chat
    pub fn update_chat(&mut self, sender: &String, message: &String, chatting_entity: &String) {
        match self.chats.get_mut(chatting_entity) {
            Some(chat) => {
                chat.push(ChatMessage {
                    sender: sender.to_string(),
                    message: message.to_string(),
                });
            }
            None => {
                let chat = vec![ChatMessage {
                    sender: sender.to_string(),
                    message: message.to_string(),
                }];
                self.chats.insert(chatting_entity.to_string(), chat);
            }
        }
    }

    /// Receives the chatting entity, either a client or a channel and shows the chat history
    pub fn show_chat_from(&self, user: &String) -> String {
        let chat = self.chats.get(user);
        let mut reply = "".to_string();
        if let Some(chat) = chat {
            for message in chat {
                let line = format!("{}: {} \n", message.sender, message.message);
                reply += line.as_str();
            }
            reply = reply[..reply.len() - 1].to_string();
        }
        reply
    }

    /// Sets the client associated nickname
    pub fn set_nickname(&mut self, nickname: &String) {
        self.nickname = Some(nickname.to_string());
    }

    /// Gets the client associated nickname
    pub fn get_nickname(&self) -> Option<String> {
        self.nickname.as_ref().map(|nick| nick.to_string())
    }

    /// Sets the chat to be shown in the display
    pub fn set_current_selected_chat(&mut self, nickname: Option<&String>) {
        if let Some(nickname) = nickname {
            self.current_selected_chat = Some(nickname.to_string());
        } else {
            self.current_selected_chat = None;
        }
    }

    /// Gets the chat to be shown at the display
    pub fn get_current_selected_chat(&self) -> Option<String> {
        self.current_selected_chat
            .as_ref()
            .map(|current_selected_nickname| current_selected_nickname.to_string())
    }

    /// Sets the mode in which is to be used the Names message
    pub fn set_names_display_modes(&mut self, names_display_modes: &NamesDisplayMode) {
        self.names_display_modes = Some(names_display_modes.clone());
    }

    /// Gets the mode in which is to be used the Names message
    pub fn get_names_display_modes(&self) -> Option<&NamesDisplayMode> {
        match self.names_display_modes.as_ref() {
            Some(names_display_mode) => Some(names_display_mode),
            None => None,
        }
    }

    /// Creates a connection with the address provided by parameter. Returns a channel receiver in which the messages sent by the server
    /// are received.
    pub fn client_run(&mut self, address: &String) -> ServerMessagesChannelsReceivers {
        let socket = TcpStream::connect(address)?;
        let mut reader = BufReader::new(socket.try_clone()?);

        let (sender_message, receiver_message) = glib::MainContext::channel(glib::PRIORITY_DEFAULT);
        let (sender_error, receiver_error) = glib::MainContext::channel(glib::PRIORITY_DEFAULT);
        let (sender_reply, receiver_reply) = glib::MainContext::channel(glib::PRIORITY_DEFAULT);
        std::thread::spawn(move || loop {
            let mut buf = String::new();
            match reader.read_line(&mut buf) {
                Err(e) => {
                    println!("Error while reading from socket!: {}", e);
                    break;
                }
                Ok(m) => {
                    // if m > 0 i have something to read from the socket
                    if m > 0 && line_ends_with_crlf(buf.as_bytes()) {
                        buf.pop();
                        buf.pop();

                        println!("Incoming server message: {:?}", buf);

                        if is_message_a(ERROR_RESPONSE, &buf) {
                            if let Err(error) = sender_error.send(buf.clone()) {
                                println!("{}", error);
                            }
                        }

                        if is_message_a(REPLY_RESPONSE, &buf) {
                            if let Err(error) = sender_reply.send(buf.clone()) {
                                println!("{}", error);
                            }
                        }

                        if let Ok(message) = parser::message_from_str(buf.as_str()) {
                            if let Err(error) = sender_message.send(message) {
                                println!("{}", error);
                            }
                        }
                    } else {
                        // the server was closed, therefore the socket is broken
                        if let Err(error) = sender_error.send("ERR_SERVERCLOSED".to_string()) {
                            println!("{}", error);
                        }
                        break;
                    }
                }
            };
        });
        self.socket = Some(socket);
        Ok((receiver_message, receiver_error, receiver_reply))
    }

    /// Function to be called in order to send a message.
    /// line: Message to be sent
    /// chat_history_label: The label in which the messages are being displayed
    pub fn msg(&mut self, line: &str, chat_history_label: &Label) {
        match self.send_message(line) {
            Ok(Some(reply)) => update_viewport(chat_history_label, &reply),
            Ok(None) => {}
            Err(_) => {
                let reply = "Conection failed when sending the message".to_string();
                update_viewport(chat_history_label, &reply)
            }
        }
    }

    /// Sends to the server the message associated with the string passed by parameter. If the given message has a client side response is returned in this function.
    fn send_message(&mut self, line: &str) -> Result<Option<String>, std::io::Error> {
        println!("Sending Server message: {:?}", line);
        match self.socket.as_mut() {
            Some(socket) => {
                let message = parser::new_message(line.to_string());
                match message {
                    Ok(msg) => match msg {
                        ServerMessage::Operator(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Nick(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Pass(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::User(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Quit(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::PrivMsg(msg) => {
                            if let Some(nick) = self.nickname.as_ref() {
                                let line_to_write =
                                    format!("{}: {}", nick, msg.params[1..].join(" "));
                                msg.write_to(socket)?;
                                if is_dcc_msg(&msg.params[1..].join(" ")) {
                                    Ok(None)
                                } else {
                                    Ok(Some(line_to_write))
                                }
                            } else {
                                Ok(None)
                            }
                        }
                        ServerMessage::Notice(msg) => {
                            if let Some(nick) = self.nickname.as_ref() {
                                let line_to_write = format!(
                                    "NOTICE:: {} => {}: {}",
                                    nick,
                                    msg.params[0],
                                    msg.params[1..].join(" ")
                                );
                                msg.write_to(socket)?;
                                Ok(Some(line_to_write))
                            } else {
                                Ok(None)
                            }
                        }
                        ServerMessage::Join(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Part(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Invite(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::List(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Names(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Who(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::WhoIs(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Nicknames(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Topic(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Mode(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Kick(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::Away(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        ServerMessage::ServerQuit(msg) => {
                            msg.write_to(socket)?;
                            Ok(None)
                        }
                        _ => Ok(None),
                    },
                    _ => Ok(Some("Couldn't find message type".to_string())),
                }
            }
            None => Ok(None),
        }
    }

    /// Sends the PASS, NICK and USER message to the server with the values passed in the function parameters.
    pub fn login(&mut self, nickname: &String, password: &String) -> std::io::Result<()> {
        self.nickname = Some(nickname.clone());
        // Send Pass message
        let message = format!("PASS {}", password);
        thread::sleep(std::time::Duration::from_millis(10));
        self.send_message(&message)?;
        // Send Nick message
        let message_parameters = format!("{} {}", nickname, 0);
        let message = format!("NICK {}", &message_parameters);
        thread::sleep(std::time::Duration::from_millis(10));
        self.send_message(&message)?;
        Ok(())
    }

    /// Receives the chat to be sent and the label that displays it and performs a Private message
    pub fn send_privmsg(&mut self, chat_to_send: &String, chat_history_label: &Label) {
        let command = "PRIVMSG";
        if let Some(receiver) = self.current_selected_chat.clone() {
            let message = format!("{} {} {}", command, receiver, chat_to_send);
            self.msg(&message, chat_history_label);
            if let Some(nickname) = self.get_nickname() {
                self.update_chat(&nickname, chat_to_send, &receiver);
            }
        } else {
            update_viewport(chat_history_label, &"No chat selected".to_string());
        }
    }

    pub fn start_private_chat(&mut self, port: String) -> Option<(Receiver<String>, String)> {
        if let (Some(nick), Some(ip)) =
            (&self.current_selected_chat.clone(), &self.hostname.clone())
        {
            let (sender_ih, receiver_dcc) = mpsc::channel();
            let (sender_dcc, receiver_ih) = mpsc::channel();
            let (sender_ui, receiver_ui) =
                glib::MainContext::channel::<String>(glib::PRIORITY_DEFAULT);

            let sender_to_ui = Arc::new(Mutex::new(sender_ui));
            thread::spawn(move || {
                while let Ok(peer_message) = receiver_ih.recv() {
                    if let Ok(sender_to_ui) = sender_to_ui.lock() {
                        _ = sender_to_ui.send(peer_message);
                    }
                }
            });

            let message = build_dcc_chat_msg(nick.to_string(), ip.to_string(), port.clone());

            self.send_message(&message).unwrap();
            self.private_chat_channels
                .insert(nick.to_string(), sender_ih);
            let address = format!("{}:{}", ip, port);
            let dcc_type = get_type("DCC CHAT").unwrap();
            if let Ok(()) = await_peer_connection(&address, dcc_type, (receiver_dcc, sender_dcc)) {
                return Some((receiver_ui, nick.to_string()));
            }
            return None;
        }
        None
    }

    pub fn accept_private_chat(&mut self) -> Option<Receiver<String>> {
        println!("Entra en apc");
        if let (Some(address), Some(nickname)) =
            (&self.address_to_dcc.clone(), &self.nickname_to_dcc.clone())
        {
            let (sender_ih, receiver_dcc) = mpsc::channel();
            let (sender_dcc, receiver_ih) = mpsc::channel();
            let (sender_ui, receiver_ui) =
                glib::MainContext::channel::<String>(glib::PRIORITY_DEFAULT);

            let sender_to_ui = Arc::new(Mutex::new(sender_ui));
            thread::spawn(move || {
                while let Ok(peer_message) = receiver_ih.recv() {
                    if let Ok(sender_to_ui) = sender_to_ui.lock() {
                        _ = sender_to_ui.send(peer_message);
                    }
                }
            });
            self.private_chat_channels
                .insert(nickname.to_string(), sender_ih);
            let dcc_type = get_type("DCC CHAT").unwrap();
            if let Ok(()) = connect_to_peer(address, dcc_type, (receiver_dcc, sender_dcc)) {
                return Some(receiver_ui);
            }
            println!("Falla 1");
            return None;
        }
        println!("Falla 2");
        None
    }

    pub fn start_file_sending(
        &mut self,
        file_path: String,
        file_size: usize,
        port: String,
        have_to_zip: bool,
    ) -> Option<(Receiver<String>, String)> {
        if let (Some(nick), Some(ip)) =
            (&self.current_selected_chat.clone(), &self.hostname.clone())
        {
            let (_sender_ih, receiver_dcc) = mpsc::channel();
            let (sender_dcc, receiver_ih) = mpsc::channel();
            let (sender_ui, receiver_ui) =
                glib::MainContext::channel::<String>(glib::PRIORITY_DEFAULT);

            let sender_to_ui = Arc::new(Mutex::new(sender_ui));
            thread::spawn(move || {
                while let Ok(peer_message) = receiver_ih.recv() {
                    if let Ok(sender_to_ui) = sender_to_ui.lock() {
                        _ = sender_to_ui.send(peer_message);
                    }
                }
            });
            let mut message;
            if have_to_zip {
                let file_path_extentionless = file_path.split('.').next().unwrap();
                let sending_file_path = format!("{}.zip", file_path_extentionless);
                message = build_dcc_send_msg(
                    nick.to_string(),
                    ip.to_string(),
                    port.clone(),
                    sending_file_path.to_string(),
                    &file_size,
                );
            } else {
                message = build_dcc_send_msg(
                    nick.to_string(),
                    ip.to_string(),
                    port.clone(),
                    file_path.to_string(),
                    &file_size,
                );
            }
            self.send_message(&message).unwrap();
            let address = format!("{}:{}", ip, port);
            println!("FILE SENDING BEGINS");
            println!("PATH: {:?}", file_path);
            let dcc_type = DccTypes::SEND((Some(file_path), Some(file_size), None, have_to_zip));
            if let Ok(()) = await_peer_connection(&address, dcc_type, (receiver_dcc, sender_dcc)) {
                return Some((receiver_ui, nick.to_string()));
            }
            return None;
        }
        None
    }

    pub fn accept_file(&mut self, file_path: String) -> Option<(Receiver<String>, String)> {
        if let (Some(address), Some(sender_file_path), Some(file_size), Some(sender_nickname)) = (
            &self.address_to_dcc,
            &self.file_path.clone(),
            &self.file_size,
            &self.nick_sending_file,
        ) {
            let (_, receiver_dcc) = mpsc::channel();
            let (sender_dcc, receiver_ih) = mpsc::channel();
            let (sender_ui, receiver_ui) =
                glib::MainContext::channel::<String>(glib::PRIORITY_DEFAULT);

            let sender_to_ui = Arc::new(Mutex::new(sender_ui));
            thread::spawn(move || {
                while let Ok(peer_message) = receiver_ih.recv() {
                    if let Ok(sender_to_ui) = sender_to_ui.lock() {
                        _ = sender_to_ui.send(peer_message);
                    }
                }
            });
            let file_extension = file_extension_from(sender_file_path).unwrap();
            let file_path = format!("{}.{}", file_path, file_extension);
            println!("EL PATH QUE SE ESTA GUARDANDO ES: {:?}", file_path);
            let dcc_type = DccTypes::SEND((Some(file_path), Some(*file_size), None, false));
            if let Ok(()) = connect_to_peer(address, dcc_type, (receiver_dcc, sender_dcc)) {
                return Some((receiver_ui, sender_nickname.to_string()));
            }
            return None;
        }
        None
    }

    pub fn start_dcc_resume(
        &mut self,
        file_path: String,
        port: String,
        file_size: usize,
        file_position: usize,
    ) -> Option<(Receiver<String>, String)> {
        if let (Some(nick), Some(ip)) =
            (&self.current_selected_chat.clone(), &self.hostname.clone())
        {
            let (_sender_ih, receiver_dcc) = mpsc::channel();
            let (sender_dcc, receiver_ih) = mpsc::channel();
            let (sender_ui, receiver_ui) =
                glib::MainContext::channel::<String>(glib::PRIORITY_DEFAULT);
            let sender_to_ui = Arc::new(Mutex::new(sender_ui));
            thread::spawn(move || {
                while let Ok(peer_message) = receiver_ih.recv() {
                    if let Ok(sender_to_ui) = sender_to_ui.lock() {
                        _ = sender_to_ui.send(peer_message);
                    }
                }
            });

            let message = build_dcc_accept_msg(
                nick.to_string(),
                file_path.to_string(),
                port.clone(),
                &file_position,
            );
            self.send_message(&message).unwrap();

            println!("INFO PREAWAIT");
            println!("PATH: {:?}", file_path);
            println!("SIZE: {:?}", file_size);
            println!("POSITION: {:?}", file_position);

            let address = format!("{}:{}", ip, port);
            let dcc_type = DccTypes::RESUME((
                Some(file_path),
                Some(file_size),
                Some(file_position.try_into().unwrap()),
                false
            ));
            if let Ok(()) = await_peer_connection(&address, dcc_type, (receiver_dcc, sender_dcc)) {
                return Some((receiver_ui, nick.to_string()));
            }
            return None;
        }
        None
    }

    pub fn dcc_accept(
        &mut self,
        address: String,
        own_file_path: String,
        whole_file_size: usize,
        file_position: u64,
    ) -> Option<Receiver<String>> {
        let (_, receiver_dcc) = mpsc::channel();
        let (sender_dcc, receiver_ih) = mpsc::channel();
        let (sender_ui, receiver_ui) = glib::MainContext::channel::<String>(glib::PRIORITY_DEFAULT);

        let sender_to_ui = Arc::new(Mutex::new(sender_ui));
        thread::spawn(move || {
            while let Ok(peer_message) = receiver_ih.recv() {
                if let Ok(sender_to_ui) = sender_to_ui.lock() {
                    _ = sender_to_ui.send(peer_message);
                }
            }
        });

        let dcc_type = DccTypes::RESUME((
            Some(own_file_path),
            Some(whole_file_size),
            Some(file_position),
            false
        ));
        if let Ok(()) = connect_to_peer(&address, dcc_type, (receiver_dcc, sender_dcc)) {
            return Some(receiver_ui);
        }
        None
    }

    pub fn send_dcc_msg(&mut self, msg: String, nick: String) {
        let sender = self.private_chat_channels.get(&nick).unwrap();
        println!("Sending DCC message: {:?}", msg);
        sender.send(msg).unwrap();
    }
}

pub fn build_dcc_chat_msg(nick: String, ip: String, port: String) -> String {
    let dcc_msg = format!("DCC CHAT chat {} {}", ip, port);
    let dcc_msg = wrap_dcc_message(&dcc_msg).unwrap();
    let msg = format!("PRIVMSG {} {}", nick, dcc_msg);
    msg
}

pub fn build_dcc_close_msg(nick: String) -> String {
    let dcc_msg = "DCC CLOSE".to_string();
    let dcc_msg = wrap_dcc_message(&dcc_msg).unwrap();
    let msg = format!("PRIVMSG {} {}", nick, dcc_msg);
    msg
}

pub fn build_dcc_send_msg(
    nick: String,
    ip: String,
    port: String,
    file_path: String,
    file_size: &usize,
) -> String {
    let dcc_msg = format!("DCC SEND {} {} {} {}", file_path, ip, port, file_size);
    let dcc_msg = wrap_dcc_message(&dcc_msg).unwrap();
    let msg = format!("PRIVMSG {} {}", nick, dcc_msg);
    msg
}

pub fn build_dcc_resume_msg(
    nick: String,
    file_path: String,
    port: String,
    file_position: &usize,
    // have_to_compress: bool,
) -> String {
    // if have_to_compress {
    //     let mut file_parts = file_path.split('.');
    //     let file_extensionless = file_parts.next().unwrap();
    //     // file_path = format!("{}.zip", file_extensionless);
    // }
    let dcc_msg = format!("DCC RESUME {} {} {}", file_path, port, file_position);
    let dcc_msg = wrap_dcc_message(&dcc_msg).unwrap();
    let msg = format!("PRIVMSG {} {}", nick, dcc_msg);
    println!("dcc_res: {:?}", msg);
    println!("Nick is: {:?}", nick);
    msg
}

pub fn build_dcc_accept_msg(
    nick: String,
    file_path: String,
    port: String,
    file_position: &usize,
) -> String {
    let dcc_msg = format!("DCC ACCEPT {} {} {}", file_path, port, file_position);
    let dcc_msg = wrap_dcc_message(&dcc_msg).unwrap();
    let msg = format!("PRIVMSG {} {}", nick, dcc_msg);
    msg
}
