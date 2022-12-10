use crate::{
    errors::error::{self, Error},
    message::Message,
    parser::{self, command::Command},
    server::Server,
    threads::signals::Signal,
    utils::constants::ROOT_PORT,
};
use std::{
    io::Write,
    sync::{mpsc::Sender, MutexGuard},
};

/// This struct models nicknames message in our server.  
/// `command`: a command representing the action to be performed.  
/// `params`: the params of the given message.  
#[derive(PartialEq, Eq, Debug)]
pub struct ServerMsg {
    pub command: Command,
    pub server_port: String,
    pub hop_count: String,
    pub name: String,
    pub params: Vec<String>,
}

/// This is the common trait for Nicknames Message.  
impl Message for ServerMsg {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &[String],
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        !params.is_empty()
    }
}

impl ServerMsg {
    pub fn handle_server(
        current_server: &Server,
        is_oper: &Option<bool>,
        server_name: &str,
        hopcount: &str,
        port: &str,
    ) -> Result<(), Error> {
        // check if root
        Self::validate_is_oper_or_root(is_oper, current_server.is_root)?;
        Self::validate_root_connection_loop(port, current_server.is_root)?;
        println!("la data es: {} {} {}", server_name, hopcount, port);
        if let Ok(server_sender) = current_server.sender.lock() {
            if current_server.is_root {
                Self::send_server_to_root(server_sender, server_name, hopcount, port)?;
            } else {
                println!("entre al else");
                let current_hopcount = current_server.hopcount.to_string();
                println!("casteo hopcount: {:?}", current_hopcount);
                println!("en el else la data es: {} {} {}", current_server.name, current_hopcount, current_server.port);
                Self::send_server_to_root(
                    server_sender,
                    &current_server.name,
                    &current_hopcount,
                    &current_server.port,
                )?;
                println!("salgo de send server to root");
            }
        }
        Ok(())
    }

    fn validate_is_oper_or_root(is_oper: &Option<bool>, is_root: bool) -> Result<(), Error> {
        match is_oper {
            Some(is_oper) => {
                if *is_oper || is_root {
                    return Ok(());
                }
                println!("err 1");
                Err(error::no_oper_host())
            }
            None => {
                println!("err 2");
                Err(error::no_oper_host())
            }
        }
    }

    fn validate_root_connection_loop(port: &str, is_root: bool) -> Result<(), Error> {
        if port == ROOT_PORT && is_root {
            return Err(error::root_connection_loop());
        }
        Ok(())
    }

    fn send_server_to_root(
        sender: MutexGuard<Sender<Signal>>,
        name: &str,
        hopcount: &str,
        port: &str,
    ) -> Result<(), Error> {
        println!("entre a send SERVER to root");
        let server_msg = format!("SERVER {} {} {}", name, hopcount, port);
        let signal = Signal::ServerSignal(server_msg);
        Self::send_signal(sender, signal)?;
        Ok(())
    }

    fn send_signal(sender: MutexGuard<Sender<Signal>>, signal: Signal) -> Result<(), Error> {
        if sender.send(signal).is_err() {
            return Err(error::server_msg_failed());
        }
        println!("envie señal SERVER");
        Ok(())
    }
}

#[cfg(test)]
mod server_msg_tests {}
