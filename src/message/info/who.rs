use crate::{
    client_handler::handler_client::ClientMap,
    message::Message,
    parser::{command::Command, parser_file},
};
use std::io::Write;

#[derive(PartialEq, Eq, Debug)]
pub struct WhoQueryMessage {
    pub command: Command,
    pub query: String,
    pub oper_flag: bool,
    pub params: Vec<String>,
}

impl Message for WhoQueryMessage {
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
        let message = parser_file::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        params.is_empty()
    }
}

impl WhoQueryMessage {
    pub fn get_users_from_query(query: &str, clients: &ClientMap) -> Vec<Option<String>> {
        // TODO: add logic to get all client info
        let clients = clients.lock().unwrap();
        clients
            .iter()
            .map(|(nick, _)| {
                if !nick.contains(query) {
                    return None;
                }
                Some(nick.to_string())
            })
            .collect()
    }

    pub fn build_response(users: Vec<Option<String>>) -> String {
        let mut res = vec![];
        res.push("RPL_WHOREPLY");
        users.iter().for_each(|nick| {
            if let Some(nick) = nick {
                res.push(nick);
            }
        });
        let mut res = res.join(" ");
        res.push_str(" RPL_ENDOFWHO");
        res
    }
}
