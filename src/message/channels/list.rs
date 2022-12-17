use crate::channel::{Channel, ChannelMap};
use crate::client_handler::handler_client::ClientHandler;
use crate::errors::error_res::ERR_NEEDMOREPARAMS;
use crate::logger::Logger;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::utils::constants::{RPL_LIST, RPL_LISTEND};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::MutexGuard;

/// This struct models a List operation in our server.  
/// `command`: a command representing the action to be performed.  
/// `channels`: the channels to be listed.  
/// `params`: the params of the given message  
#[derive(PartialEq, Eq, Debug)]
pub struct ListMessage {
    pub command: Command,
    pub channels: Option<Vec<String>>,
    // pub server: Option<i32>, TODO: add when we have multiple servers
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for List Message.  
impl Message for ListMessage {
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
        false
    }
}

impl ListMessage {
    /// This function is in charge of processing the list message.  
    pub fn handle_listmsg(
        data: ListMessage,
        logger: &mut Logger,
        stream: &mut TcpStream,
        channels: ChannelMap,
        nickname: Option<String>,
    ) -> bool {
        if ListMessage::validate_params_amount(data.params.to_owned()) {
            let error = ClientHandler::response_from(ERR_NEEDMOREPARAMS);
            Self::log_need_more_params(logger, &error);
            stream.write_all(error.as_bytes()).unwrap();
            return false;
        }

        let channels = channels.lock().unwrap();
        if let (Some(cls), Some(client_nickname)) = (&data.channels, nickname) {
            if cls.len() == 1 && cls.contains(&"".to_string()) {
                let mut message = format!("{} ", RPL_LIST);

                for (channel_name, channel) in channels.iter() {
                    if let Some(channel) = channel {
                        if channel.is_secret && !channel.members.contains(&client_nickname) {
                            continue;
                        }
                        if channel.is_private && !channel.members.contains(&client_nickname) {
                            message += format!("{}-PRV|", channel_name).as_str();
                        } else {
                            message += format!("{}:{}|", channel_name, channel.topic).as_str();
                        }
                    }
                }
                //Remove the last pipe
                message = message[..message.len() - 1].to_string();

                let res = ClientHandler::response_from(message.as_str());
                stream.write_all(res.as_bytes()).unwrap();
                Self::log_list(logger);
                return false;
            }
            let res_msg = Self::list_channels(channels, cls);
            let res = ClientHandler::response_from(&res_msg);
            stream.write_all(res.as_bytes()).unwrap();
            Self::log_list(logger);
            return false;
        }
        true
    }

    /// This function is in charge of listing the channels.  
    fn list_channels(
        channels: MutexGuard<HashMap<String, Option<Channel>>>,
        cls: &[String],
    ) -> String {
        let mut channels_to_list = Vec::<String>::new();
        channels.iter().for_each(|(key, _)| {
            if cls.contains(key) {
                channels_to_list.push(key.to_string())
            }
        });
        format!("{} {:?}", RPL_LISTEND, channels_to_list)
    }

    fn log_list(logger: &mut Logger) {
        logger.info_log("Logged INFO for list input".to_string());
    }

    fn log_need_more_params(logger: &mut Logger, error: &str) {
        logger.error_log(
            error,
            format!("Logged {} for list input", ERR_NEEDMOREPARAMS),
        );
    }
}

#[cfg(test)]
mod lists_tests {

    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };

    use crate::{channel::Channel, message::channels::list::ListMessage};

    #[test]
    fn test_list_channels() {
        let mut bar = Channel::new(None, &"mickey_mouse".to_string());
        bar.topic = "this is a topic".to_string();

        let handler_channels = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));

        let channels = vec!["#bar".to_string()];

        let response = ListMessage::list_channels(handler_channels.lock().unwrap(), &channels);

        assert_eq!(response, "RPL_LISTEND [\"#bar\"]")
    }
}
