use std::{
    io::{BufRead, BufReader},
    net::TcpStream,
    str,
};

use gtk::glib::{self, Receiver};

use crate::{
    interface::display_modes::NamesDisplayMode,
    message::{Message, ServerMessage},
    parser,
    utils::utility_functions::{self, line_ends_with_crlf},
};

pub struct InterfaceHandler {
    pub socket: Option<TcpStream>,
    nickname: Option<String>,
    current_selected_chat: Option<String>,
    default_nicknames: Option<Vec<String>>,
    names_display_modes: Option<NamesDisplayMode>,
}

impl Default for InterfaceHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl InterfaceHandler {
    pub fn new() -> Self {
        Self {
            socket: None,
            nickname: None,
            current_selected_chat: None,
            default_nicknames: None,
            names_display_modes: Some(NamesDisplayMode::InNicknamesList),
        }
    }
    pub fn set_nickname(&mut self, nickname: &String) {
        self.nickname = Some(nickname.to_string());
    }

    pub fn get_nickname(&self) -> Option<&String> {
        match self.nickname.as_ref() {
            Some(nickname) => Some(nickname),
            None => None,
        }
    }

    pub fn set_current_selected_chat(&mut self, nickname: &String) {
        self.current_selected_chat = Some(nickname.to_string());
    }

    pub fn get_current_selected_chat(&self) -> Option<&String> {
        match self.current_selected_chat.as_ref() {
            Some(current_selected_nickname) => Some(current_selected_nickname),
            None => None,
        }
    }

    pub fn set_default_nicknames(&mut self, default_nicknames: &[String]) {
        self.default_nicknames = Some(default_nicknames.to_owned());
    }

    pub fn get_default_nicknames(&self) -> Option<&Vec<String>> {
        match self.default_nicknames.as_ref() {
            Some(default_nicknames) => Some(default_nicknames),
            None => None,
        }
    }

    pub fn set_names_display_modes(&mut self, names_display_modes: &NamesDisplayMode) {
        self.names_display_modes = Some(names_display_modes.clone());
    }

    pub fn get_names_display_modes(&self) -> Option<&NamesDisplayMode> {
        match self.names_display_modes.as_ref() {
            Some(names_display_mode) => Some(names_display_mode),
            None => None,
        }
    }

    pub fn client_run(&mut self, address: &String) -> Result<Receiver<String>, std::io::Error> {
        let socket = TcpStream::connect(address)?;
        // Reads constantly from buffer until connection to server is lost
        // TODO: move this to its own function
        let mut reader = BufReader::new(socket.try_clone().unwrap());

        let (sender, receiver) = glib::MainContext::channel(glib::PRIORITY_DEFAULT);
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
                        println!("recibi {:?}", buf);
                        sender.send(buf).unwrap();
                    } else {
                        // the server was closed, therefore the socket is broken
                        sender.send("ERR_SERVERCLOSED".to_string()).unwrap();
                        println!("Connection to the server lost");
                        break;
                    }
                }
            };
        });
        self.socket = Some(socket);
        Ok(receiver)
    }

    pub fn send_message(&mut self, line: &str) -> Result<Option<String>, std::io::Error> {
        match &mut self.socket {
            Some(socket) => {
                let index = utility_functions::get_space_index(line);
                let command = &utility_functions::command_from_line(line, index);
                let value = &utility_functions::value_from_line(line, index);
                println!(
                    "The command is: {:?} and the value is: {:?}",
                    command, value
                );
                let message = parser::new_message(command, value);
                match message {
                    Ok(msg) => match msg {
                        ServerMessage::Operator(msg) => {
                            msg.write_to(socket).unwrap();
                            Ok(None)
                        }
                        ServerMessage::Nick(msg) => {
                            msg.write_to(socket).unwrap();
                            Ok(None)
                        }
                        ServerMessage::Pass(msg) => {
                            msg.write_to(socket).unwrap();
                            Ok(None)
                        }
                        ServerMessage::User(msg) => {
                            msg.write_to(socket).unwrap();
                            Ok(None)
                        }
                        ServerMessage::Quit(msg) => {
                            msg.write_to(socket).unwrap();
                            let line_to_write = format!(
                                "QUIT:: {} => {}",
                                self.get_nickname().unwrap(),
                                msg.params[0..msg.params.len()].join(" ")
                            );
                            Ok(Some(line_to_write))
                        }
                        ServerMessage::PrivMsg(msg) => {
                            msg.write_to(socket).unwrap();
                            let line_to_write = format!(
                                "PRIVMSG:: {} => {}: {}",
                                self.get_nickname().unwrap(),
                                msg.params[0],
                                msg.params[1..msg.params.len()].join(" ")
                            );
                            println!("privmsg");
                            Ok(Some(line_to_write))
                        }
                        ServerMessage::Notice(msg) => {
                            msg.write_to(socket).unwrap();
                            let line_to_write = format!(
                                "NOTICE:: {} => {}: {}",
                                self.get_nickname().unwrap(),
                                msg.params[0],
                                msg.params[1..msg.params.len()].join(" ")
                            );
                            println!("notice");
                            Ok(Some(line_to_write))
                        }
                        ServerMessage::Join(msg) => {
                            msg.write_to(socket).unwrap();
                            let line_to_write = format!("Trying to join {:?} channel", msg.params);
                            Ok(Some(line_to_write))
                        }
                        ServerMessage::Invite(msg) => {
                            msg.write_to(socket).unwrap();
                            let line_to_write =
                                format!("INVITE:: {} to {}", msg.params[0], msg.params[1]);
                            Ok(Some(line_to_write))
                        }
                        ServerMessage::List(msg) => {
                            msg.write_to(socket).unwrap();
                            Ok(None)
                        }
                        ServerMessage::Names(msg) => {
                            msg.write_to(socket).unwrap();
                            Ok(None)
                        }
                        ServerMessage::Nicknames(msg) => {
                            msg.write_to(socket).unwrap();
                            Ok(None)
                        }
                        _ => {
                            println!("Couldn't find message type");
                            Ok(Some("Couldn't find message type".to_string()))
                        }
                    },
                    _ => {
                        println!("Couldn't find message type");
                        Ok(Some("Couldn't find message type".to_string()))
                    }
                }
            }
            None => Ok(None),
        }
    }

    pub fn login(
        &mut self,
        username: &String,
        realname: &String,
        nickname: &String,
        password: &String,
        hostname: &String,
        server: &String,
    ) -> std::io::Result<()> {
        //
        // Send Pass message
        //
        let command = format!("PASS {}", password);
        match self.send_message(&command) {
            Ok(_) => {}
            Err(error) => {
                return Err(error);
            }
        }

        //
        // Send Nick message
        //
        let message_parameters = format!("{} {}", nickname, 0); //Verificar que esté correcto que hardcodee un 0 en el hopcount
        let command = format!("NICK {}", &message_parameters);
        match self.send_message(&command) {
            Ok(_) => {}
            Err(error) => {
                return Err(error);
            }
        }

        //
        // Send User message
        //
        let message_parameters = format!("{} {} {} {}", username, hostname, server, realname);
        let command = format!("USER, {}", &message_parameters);
        match self.send_message(&command) {
            Ok(_) => {}
            Err(error) => {
                return Err(error);
            }
        };
        Ok(())
    }
}
