use crate::{
    client_handler::handler_client::Client,
    message::Message,
    parser::{command::Command, parser},
    threads::thread_pool::Signal,
};
use std::{
    io::Write,
    sync::{
        mpsc,
        mpsc::{Receiver, Sender},
        MutexGuard,
    },
};

#[derive(PartialEq, Eq, Debug)]
pub struct WhoIsQueryMessage {
    pub command: Command,
    pub server: Option<String>,
    pub nickmasks: Option<Vec<String>>,
    pub params: Vec<String>,
}

impl Message for WhoIsQueryMessage {
    fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_data(stream, &self.command, &self.params)?;
        Ok(())
    }

    fn write_data(
        &self,
        stream: &mut dyn Write,
        command: &Command,
        data: &Vec<String>,
    ) -> Result<(), std::io::Error> {
        let message = parser::message_to_write(command, data);
        stream.write_all(message.as_bytes())?;
        Ok(())
    }

    fn validate_params_amount(params: Vec<String>) -> bool {
        params.is_empty()
    }
}

impl WhoIsQueryMessage {
    pub fn get_info_from(
        nicks: Vec<String>,
        db_sender: MutexGuard<Sender<Signal>>,
    ) -> Option<Vec<Client>> {
        println!("entre a git info from");
        let (sender, receiver) = mpsc::channel();
        if let Err(err) = db_sender.send(Signal::GetData((nicks, sender))) {
            println!("Error when requesting data from database {:?}", err);
        }
        println!("pre unwrap de receiver");
        if let Ok(result) = receiver.recv() {
            println!("Estoy esperando respuesta");
            if result.is_empty() {
                return None;
            }
            Some(result)
        } else {
            None
        }
    }

    pub fn build_client_response_from(data: Vec<Client>) -> String {
        println!("arranco a armar respuesta de clientes a partir del vector");
        let res: Vec<String> = data
            .iter()
            .map(|client| Client::client_data_as_str(client))
            .collect();
        res.join("\n")
    }
}
