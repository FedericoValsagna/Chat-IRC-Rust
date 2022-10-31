use std::{
    io::{BufRead, BufReader},
    net::TcpStream,
    str, thread,
    time::Duration,
};

use gtk::glib::{self, Receiver};

use crate::{
    parser::parser,
    utils::{Message, ServerMessage},
};

pub struct InterfaceHandler {
    pub socket: Option<TcpStream>,
    nickname: Option<String>,
}

impl InterfaceHandler {
    pub fn new() -> Self {
        Self {
            socket: None,
            nickname: None,
        }
    }

    pub fn client_run(&mut self, address: &String) -> Result<Receiver<String>, std::io::Error> {
        let socket = TcpStream::connect(address)?;
        // Reads constantly from buffer until connection to server is lost
        // TODO: move this to its own function
        let mut reader = BufReader::new(socket.try_clone().unwrap());

        let (sender, receiver) = glib::MainContext::channel(glib::PRIORITY_DEFAULT);
        std::thread::spawn(move || loop {
            let mut buf = Vec::new();
            match reader.read_until(b'\0', &mut buf) {
                Err(e) => {
                    println!("Error while reading from socket!: {}", e);
                    break;
                }
                Ok(m) => {
                    // if m > 0 i have something to read from the socket
                    if m > 0 {
                        let mut msg = str::from_utf8(&buf).unwrap().to_owned();
                        msg.pop();

                        println!("recibi {:?}", msg);
                        sender.send(msg).unwrap();
                    } else {
                        // the server was closed, therefor to socket is broken
                        sender.send("ERR_SERVERCLOSED".to_string()).unwrap();
                        println!("Connection to the server lost");
                        break;
                    }
                }
            };
        });
        self.socket = Some(socket);
        return Ok(receiver);
    }

    pub fn set_nickname(&mut self, nickname: &String) {
        self.nickname = Some(nickname.to_string());
    }

    pub fn get_nickname(&self) -> Option<&String> {
        match self.nickname.as_ref() {
            Some(nickname) => {
                return Some(nickname);
            }
            None => {
                return None;
            }
        }
    }

    pub fn send_message(&mut self, command: &str, value: &str) -> Result<(), std::io::Error> {
        match &mut self.socket {
            Some(socket) => {
                println!(
                    "The command is: {:?} and the value is: {:?}",
                    command, value
                );
                let message = parser::new_message(command, value);
                match message {
                    Ok(msg) => match msg {
                        ServerMessage::Operator(msg) => {
                            msg.write_to(socket).unwrap();
                        }
                        ServerMessage::Nick(msg) => {
                            msg.write_to(socket).unwrap();
                        }
                        ServerMessage::Pass(msg) => {
                            msg.write_to(socket).unwrap();
                        }
                        ServerMessage::User(msg) => {
                            msg.write_to(socket).unwrap();
                        }
                        ServerMessage::Quit(msg) => {
                            msg.write_to(socket).unwrap();
                        }
                        ServerMessage::PrivMsg(msg) => {
                            msg.write_to(socket).unwrap();
                        }
                        _ => {
                            println!("error")
                        }
                    },
                    _ => {
                        println!("error");
                    }
                }
                return Ok(());
            }
            None => {
                return Ok(());
            }
        }
    }

    pub fn login(
        &mut self,
        username: &String,
        nickname: &String,
        password: &String,
        hostname: &String,
        server: &String,
    ) -> std::io::Result<()> {
        //
        // Send Pass message
        //
        let message_parameters = format!("{}", password);
        match self.send_message("PASS", &message_parameters) {
            Ok(_) => {}
            Err(error) => {
                return Err(error);
            }
        }

        //
        // Send Nick message
        //
        let message_parameters = format!("{} {}", nickname, 0); //Verificar que esté correcto que hardcodee un 0 en el hopcount
        match self.send_message("NICK", &message_parameters) {
            Ok(_) => {}
            Err(error) => {
                return Err(error);
            }
        }

        //
        // Send User message
        //

        // let message_parameters = format!("{} {} {} {}", username, hostname, server, username);  //TODO: Aparentemente hay que poner un realname tmb (Ahora mismo estoy poniendo el username 2 veces)
        // match self.send_message("USER", &message_parameters){
        //     Ok(_) => {

        //     }
        //     Err(error) =>{
        //         return Err(error);
        //     }
        // };
        Ok(())
    }
}
