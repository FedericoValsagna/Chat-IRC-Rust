use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct ModeMessage {
    pub command: Command,
    pub params: Vec<String>,
    // Maybe more params?
}

impl Message for ModeMessage {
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
    fn validate_params_amount(_params: Vec<String>) -> bool {
        // Needs implementation
        false
    }
}

impl ModeMessage {
    pub fn handle_modemsg(&self,handler: &mut ClientHandler, data: ModeMessage) {
        if data.params.len() < 2 {
            // SEND ERR_NEEDMOREPARAMS
            return;
        }

        if let Some(channel_identifier_character) = data.params[0].chars().next() {
            if channel_identifier_character == '#' {
                self.channel_mode(handler, &data);
            }
            
            if channel_identifier_character == '&' {
                // ??!?
            }
            else {
                if let Some(nickname) = &handler.client_connection.nickname {
                    if nickname != &data.params[0] {
                        // SEND ERR_USERSDONTMATCH
                    }
                    self.user_mode(handler, &data);
                }
                // La conexión no tiene un nickname registrado ??!?
            }
        }
        else {
            // El canal/user es cadena vacía
        }
    }

    fn user_mode (&self, handler: &mut ClientHandler, data: &ModeMessage) {
        if let Some(plus_minus_character) = data.params[1].chars().next() {
            if !(plus_minus_character == '+' || plus_minus_character == '-') {
                // Mensaje invalido
            }
            let toggle_option = plus_minus_character == '+'; // Will be true if char is '+' and false if char is '-'
            let character_commands = &data.params[1][1..];
            for character_command in character_commands.chars() {
                match character_command {
                    'i' => {

                    }
                    's' => {

                    }
                    'w' => {

                    }
                    'o' => {

                    }
                    _ => {

                    }
                }
            }
        }
        // Error on parameter of commands
    }

    fn channel_mode (&self, handler: &mut ClientHandler, data: &ModeMessage) {
        if let Some(plus_minus_character) = data.params[1].chars().next() {
            let character_commands = &data.params[1][1..];
            for character_command in character_commands.chars() {
                match character_command {
                    'o' => {

                    }
                    'p' => {

                    }
                    's' => {

                    }
                    'i' => {

                    }
                    't' => {

                    }
                    'n' => {

                    }
                    'm' => {

                    }
                    'l' => {

                    }
                    'b' => {

                    }
                    'v' => {

                    }
                    'k' => {

                    }
                    _ => {

                    }
                }
            }
        }
        // Error on parameter of commands
    }
}