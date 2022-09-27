use std::io::{Read, Write};

#[derive(Debug)]
pub struct User {
    pub nickname: String,
    pub hostname: String,
    pub username: String,
    pub server: String
}

impl User {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_nickname(stream)?;
        self.write_hostname(stream)?;
        self.write_username(stream)?;
        self.write_server(stream)?;
        Ok(())
    }

    fn write_server(&self, stream: &mut dyn Write) -> Result<(), std::io::Error> {
        let size_server_be = (self.server.len() as u32).to_be_bytes();
        stream.write(&size_server_be)?;
        stream.write(&self.server.as_bytes())?;
        Ok(())
    }

    fn write_username(&self, stream: &mut dyn Write) -> Result<(), std::io::Error> {
        let size_username_be = (self.username.len() as u32).to_be_bytes();
        stream.write(&size_username_be)?;
        stream.write(&self.username.as_bytes())?;
        Ok(())
    }

    fn write_hostname(&self, stream: &mut dyn Write) -> Result<(), std::io::Error> {
        let size_hostname_be = (self.hostname.len() as u32).to_be_bytes();
        stream.write(&size_hostname_be)?;
        stream.write(&self.hostname.as_bytes())?;
        Ok(())
    }

    fn write_nickname(&self, stream: &mut dyn Write) -> Result<(), std::io::Error> {
        let size_nickname_be = (self.nickname.len() as u32).to_be_bytes();
        stream.write(&size_nickname_be)?;
        stream.write(&self.nickname.as_bytes())?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<User> {
        let (mut num_buffer, nickname) = deserialize_nickname(stream)?;
        let hostname = deserialize_hostname(stream, &mut num_buffer)?;
        let username = deserialize_username(stream, &mut num_buffer)?;
        let server = deserialize_server(stream, num_buffer)?;
        let user = User {nickname, hostname, username, server};
        Ok(user)
    }
}

fn deserialize_server(stream: &mut dyn Read, mut num_buffer: [u8; 4]) -> Result<String, std::io::Error> {
    stream.read_exact(&mut num_buffer)?;
    let size = u32::from_be_bytes(num_buffer);
    let mut server_buf = vec![0; size as usize];
    stream.read_exact(&mut server_buf)?;
    let server_str = std::str::from_utf8(&server_buf).expect("Error al leer server");
    let server = server_str.to_owned();
    Ok(server)
}

fn deserialize_username(stream: &mut dyn Read, num_buffer: &mut [u8; 4]) -> Result<String, std::io::Error> {
    stream.read_exact(num_buffer)?;
    let size = u32::from_be_bytes(*num_buffer);
    let mut username_buf = vec![0; size as usize];
    stream.read_exact(&mut username_buf)?;
    let username_str = std::str::from_utf8(&username_buf).expect("Error al leer username");
    let username = username_str.to_owned();
    Ok(username)
}

fn deserialize_hostname(stream: &mut dyn Read, num_buffer: &mut [u8; 4]) -> Result<String, std::io::Error> {
    stream.read_exact(num_buffer)?;
    let size = u32::from_be_bytes(*num_buffer);
    let mut hostname_buf = vec![0; size as usize];
    stream.read_exact(&mut hostname_buf)?;
    let hostname_str = std::str::from_utf8(&hostname_buf).expect("Error al leer hostname");
    let hostname = hostname_str.to_owned();
    Ok(hostname)
}

fn deserialize_nickname(stream: &mut dyn Read) -> Result<([u8; 4], String), std::io::Error> {
    let mut num_buffer = [0u8; 4];
    stream.read_exact(&mut num_buffer)?;
    let size = u32::from_be_bytes(num_buffer);
    let mut nickname_buf = vec![0; size as usize];
    stream.read_exact(&mut nickname_buf)?;
    let nickname_str = std::str::from_utf8(&nickname_buf).expect("Error al leer nickname");
    let nickname = nickname_str.to_owned();
    Ok((num_buffer, nickname))
}
