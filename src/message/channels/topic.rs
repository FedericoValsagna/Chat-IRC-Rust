use crate::client_handler::handler_client::ClientHandler;
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use std::io::Write;


#[derive(PartialEq, Eq, Debug)]

pub struct TopicMessage {
    pub command: Command,
    pub channel: String,
    pub topic: Option<String>,
    pub params: Vec<String>,
}

impl Message for TopicMessage {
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
        let params_needed = 1;
        params.len() != params_needed
    }
}

impl TopicMessage {

    pub fn check_member(handler: &mut ClientHandler, data: &TopicMessage) -> bool {
        let mut channels = handler.channels.lock().unwrap();
        if let Some(Some(chan_called)) = &mut channels.get_mut(&data.channel) {
            if let Some(member_check) = &mut handler.client_connection.nickname {
                if !chan_called.members.contains(&member_check) {
                    return false
                }
            }
        }
        true
    }

    pub fn set_topic(handler: &mut ClientHandler, data: TopicMessage) -> String {
        let mut channels = handler.channels.lock().unwrap();
        if let Some(Some(chan_called)) = channels.get_mut(&data.channel) {
            if let Some(new_topic) = data.topic {
                if let Some(oper_check) = handler.client_connection.is_operator {
                    if !oper_check {
                        return ClientHandler::response_from("ERR_CHANOPRIVSNEEDED")
                    }
                }
                let res_msg = format!("RPL_TOPIC {}", &new_topic);
                chan_called.topic = new_topic;
                return ClientHandler::response_from(&res_msg)
            } else {
                if chan_called.topic.is_empty() {
                    let res_msg = format!("RPL_NOTOPIC");
                    return ClientHandler::response_from(&res_msg)
                } else {
                    let res_msg = format!("RPL_TOPIC {}", chan_called.topic);
                    return ClientHandler::response_from(&res_msg)
                }
            }
        }
        let res_msg = format!("ERR_NOTONCHANNEL");
        return ClientHandler::response_from(&res_msg)
    }
    
    pub fn handle_topicmsg(handler: &mut ClientHandler, data: TopicMessage) -> Option<String> {

        if Self::validate_params_amount(data.params.to_owned()) {
            return Some(ClientHandler::response_from("ERR_NEEDMOREPARAMS"))
        }
        
        if !Self::check_member(handler, &data) {
            return Some(ClientHandler::response_from("ERR_NOTONCHANNEL"))
        }
        
        return Some(Self::set_topic(handler, data));
    }
}