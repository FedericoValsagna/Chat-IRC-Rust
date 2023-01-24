use crate::channel::{Channel, ChannelMap};
use crate::errors::error::Error;
use crate::errors::error_res::{
    ERR_CHANOPRIVSNEEDED, ERR_NEEDMOREPARAMS, ERR_NOSUCHCHANNEL, ERR_NOTONCHANNEL,
};
use crate::message::Message;
use crate::parser;
use crate::parser::command::Command;
use crate::server::Server;
use crate::threads::signals::Signal;
use crate::utils::constants::{RPL_NOTOPIC, RPL_TOPIC};
use std::collections::HashMap;
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(PartialEq, Eq, Debug)]

/// This struct models a Topic Message inside our server.  
/// Params:  
/// `command`: message type  
/// `channel`: the channel whose topic we will call or change  
/// `topic`: if blank, we will read the topic, if filled, we will set it as the new topic (as long as security measures are OK)  
/// `params`: list of all of the params sent in the message  
pub struct TopicMessage {
    pub command: Command,
    pub channel: String,
    pub topic: Option<String>,
    pub is_broadcast: bool,
    pub broadcast_sender: Option<String>,
    pub params: Vec<String>,
}

/// This is the common trait for Topic Message.  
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
        if params.is_empty() {
            return true;
        }
        false
    }
}

impl TopicMessage {
    /// Checks if the user is a member of the channel mentioned in the message
    pub fn check_member(
        channels: &mut HashMap<String, Option<Channel>>,
        nickname: &Option<String>,
        channel: &String,
    ) -> bool {
        if let Some(Some(chan_called)) = &mut channels.get_mut(channel) {
            if let Some(nickname) = nickname {
                if chan_called.members.contains(nickname) {
                    return true;
                }
            }
        }
        false
    }

    /// Sets or reads the topic, depending on the existance or  lack thereof the topic param.  
    /// If the topic is to be replaced, then the user must be an oper to be able to do so,
    /// otherwise wee need to send an error.
    pub fn set_topic(
        channels: &mut HashMap<String, Option<Channel>>,
        oper_check: bool,
        topic: &Option<String>,
        channel: &String,
    ) -> Result<(String, bool), Error> {
        if let Some(Some(chan_called)) = channels.get_mut(channel) {
            if let Some(new_topic) = topic {
                if !oper_check {
                    return Err(Error {
                        name: ERR_CHANOPRIVSNEEDED.to_string(),
                        message: "Topic message failed: needs oper priviligies".to_string(),
                    });
                }
                let res_msg = format!("{} {}", RPL_TOPIC, &new_topic);
                chan_called.topic = new_topic.to_string();
                return Ok((res_msg, true));
            } else if chan_called.topic.is_empty() {
                return Ok((RPL_NOTOPIC.to_string(), false));
            } else {
                let res_msg = format!("{} {}", RPL_TOPIC, chan_called.topic);
                return Ok((res_msg, false));
            }
        }
        Err(Error {
            name: ERR_NOTONCHANNEL.to_string(),
            message: "Topic message failed: user not on channel".to_string(),
        })
    }

    /// Handles the flow when the topic message is called.
    pub fn execute_topicmsg(
        data: TopicMessage,
        nickname: Option<String>,
        channels: ChannelMap,
        server: &Arc<Mutex<Server>>,
    ) -> Result<String, Error> {
        if Self::validate_params_amount(data.params.to_owned()) {
            return Err(Error {
                name: ERR_NEEDMOREPARAMS.to_string(),
                message: "Topic message failed: needs more params".to_string(),
            });
        }

        let mut channels = channels.lock().unwrap();

        let nick = if data.is_broadcast {
            &data.broadcast_sender
        } else {
            &nickname
        };

        if let Ok(server) = server.lock() {
            if !Self::check_member(&mut channels, nick, &data.channel) && !server.is_root {
                return Err(Error {
                    name: ERR_NOTONCHANNEL.to_string(),
                    message: "Topic message failed: not on channel".to_string(),
                });
            }
        }

        if let Some(nick) = nick {
            if let Some(Some(channel)) = channels.get(&data.channel) {
                let oper_check = channel.operators.contains(nick);
                match Self::set_topic(&mut channels, oper_check, &data.topic, &data.channel) {
                    Err(error) => Err(error),
                    Ok(res) => {
                        if res.1 {
                            Self::broadcast_message(&data, server, nick);
                        }
                        Ok(res.0)
                    }
                }
            } else {
                Err(Error {
                    name: ERR_NOSUCHCHANNEL.to_string(),
                    message: "There is not a channel with that name".to_string(),
                })
            }
        } else {
            Err(Error {
                name: "connection_no_nick".to_string(),
                message: "There is not a nickname in the connection".to_string(),
            })
        }
    }

    fn broadcast_message(data: &TopicMessage, server: &Arc<Mutex<Server>>, client_nick: &str) {
        if let Ok(server) = server.lock() {
            if !Self::should_broadcast(data, &server) {
                return;
            }
            let msg = Self::build_msg_to_broadcast(data, client_nick);
            Self::send_signal_to_server(msg, &server.sender, client_nick);
        }
    }

    fn should_broadcast(data: &TopicMessage, server: &MutexGuard<Server>) -> bool {
        !data.is_broadcast || server.is_root
    }

    fn build_msg_to_broadcast(data: &TopicMessage, client_nick: &str) -> String {
        format!(
            ":{} {} {}",
            client_nick,
            data.command,
            data.params.join(" ")
        )
    }

    fn send_signal_to_server(msg: String, sender: &Arc<Mutex<Sender<Signal>>>, nick: &str) {
        if let Ok(server_sender) = sender.lock() {
            if server_sender
                .send(Signal::ServerBroadcast((nick.to_owned(), msg)))
                .is_err()
            {
                println!("Error sending signal to server at join");
            }
        }
    }
}

#[cfg(test)]
mod topic_tests {

    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::channel::Channel;
    use crate::channel::ChannelMap;

    #[test]
    fn test_check_member() {
        let mut foo = Channel::new(None, &"bob".to_string());
        foo.topic = "this is a topic".to_string();

        let channels: ChannelMap = Arc::new(Mutex::new(HashMap::from(
            [("#foo".to_string(), Some(foo)); 1],
        )));
        let mut channels = channels.lock().unwrap();

        let bob: Option<String> = Some("bob".to_string());

        assert_eq!(
            TopicMessage::check_member(&mut channels, &bob, &"#foo".to_string()),
            true
        );
    }

    #[test]
    fn test_check_not_member() {
        let mut bar = Channel::new(None, &"bob".to_string());
        bar.topic = "this is a topic".to_string();

        let channels: ChannelMap = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));
        let mut channels = channels.lock().unwrap();

        let another_bob: Option<String> = Some("bob2".to_string());

        assert_eq!(
            TopicMessage::check_member(&mut channels, &another_bob, &"#bar".to_string()),
            false
        );
    }

    #[test]
    fn test_set_topic_not_oper() {
        let mut bar = Channel::new(None, &"bob".to_string());
        bar.topic = "this_is_a_topic".to_string();

        let channels: ChannelMap = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));
        let mut channels = channels.lock().unwrap();

        let topic: Option<String> = Some("new topic".to_string());
        let result: String;
        match TopicMessage::set_topic(&mut channels, false, &topic, &"#bar".to_string()) {
            Err(error) => {
                result = error.name;
            }
            Ok(res) => {
                result = res.0;
            }
        }
        assert_eq!(result, "ERR_CHANOPRIVSNEEDED");
    }

    #[test]
    fn test_set_topic_ok() {
        let mut bar = Channel::new(None, &"bob".to_string());
        bar.topic = "this_is_a_topic".to_string();

        let channels: ChannelMap = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));
        let mut channels = channels.lock().unwrap();

        let topic: Option<String> = Some("new topic".to_string());
        let result: String;
        match TopicMessage::set_topic(&mut channels, true, &topic, &"#bar".to_string()) {
            Err(error) => {
                result = error.name;
            }
            Ok(res) => {
                result = res.0;
            }
        }
        assert_eq!(result, "RPL_TOPIC new topic");
    }

    #[test]
    fn test_set_topic_no_topic() {
        let bar = Channel::new(None, &"bob".to_string());

        let channels: ChannelMap = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));
        let mut channels = channels.lock().unwrap();

        let topic: Option<String> = None;
        let result: String;
        match TopicMessage::set_topic(&mut channels, false, &topic, &"#bar".to_string()) {
            Err(error) => {
                result = error.name;
            }
            Ok(res) => {
                result = res.0;
            }
        }
        assert_eq!(result, "RPL_NOTOPIC");
    }

    #[test]
    fn test_set_topic_get() {
        let mut bar = Channel::new(None, &"bob".to_string());
        bar.topic = "this is a topic".to_string();

        let channels: ChannelMap = Arc::new(Mutex::new(HashMap::from(
            [("#bar".to_string(), Some(bar)); 1],
        )));
        let mut channels = channels.lock().unwrap();

        let topic: Option<String> = None;
        let result: String;
        match TopicMessage::set_topic(&mut channels, false, &topic, &"#bar".to_string()) {
            Err(error) => {
                result = error.name;
            }
            Ok(res) => {
                result = res.0;
            }
        }
        assert_eq!(result, "RPL_TOPIC this is a topic");
    }
}
