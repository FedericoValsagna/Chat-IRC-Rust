use std::fs::File;
use std::io::Write;

use crate::user::User;

pub struct UserDatabase<'a> {
    file_name: &'a str,
    data: User
}

impl<'a> UserDatabase<'a> {
    pub fn new (file_name: &'a str, data: User) -> Self {
        Self {
            file_name,
            data
        }
    }

    /// Parse data provided by client and store it in a text file
    pub fn parse_data(&self) -> std::io::Result<File> {
        let mut file = File::create(self.file_name)?;
        let User { nickname, hostname, username, server } = &self.data;
        let line_to_write = format!("{},{},{},{}", nickname, hostname, username, server);
        file.write_all(line_to_write.as_bytes())?;
        Ok(file)
    }
}
