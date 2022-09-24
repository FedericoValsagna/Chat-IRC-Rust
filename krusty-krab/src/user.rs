use std::io::{Read, Write};

#[derive(Debug)]
pub struct User {
    pub nickname: String,
    pub hostName: String,
    pub userName: String,
    pub server: String
}

impl User {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<User> {
    }
}
