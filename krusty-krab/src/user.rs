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
        let size_nickname_be = (self.nickname.len() as u32).to_be_bytes();
        stream.write(&size_nickname_be)?;
        stream.write(&self.nickname.as_bytes())?;

        let size_hostname_be = (self.hostname.len() as u32).to_be_bytes();
        stream.write(&size_hostname_be)?;
        stream.write(&self.hostname.as_bytes())?;

        let size_username_be = (self.username.len() as u32).to_be_bytes();
        stream.write(&size_username_be)?;
        stream.write(&self.username.as_bytes())?;

        let size_server_be = (self.server.len() as u32).to_be_bytes();
        stream.write(&size_server_be)?;
        stream.write(&self.server.as_bytes())?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<User> {
        let mut num_buffer = [0u8; 4];
        stream.read_exact(&mut num_buffer)?;
        // Una vez que leemos los bytes, los convertimos a un u32
        let size = u32::from_be_bytes(num_buffer);
        // Creamos un buffer para el nickname
        let mut nickname_buf = vec![0; size as usize];
        stream.read_exact(&mut nickname_buf)?;
        // Convierto de bytes a string.
        let nickname_str = std::str::from_utf8(&nickname_buf).expect("Error al leer nickname");
        let nickname = nickname_str.to_owned();

        stream.read_exact(&mut num_buffer)?;
        // Una vez que leemos los bytes, los convertimos a un u32
        let size = u32::from_be_bytes(num_buffer);
        // Creamos un buffer para el hostName
        let mut hostname_buf = vec![0; size as usize];
        stream.read_exact(&mut hostname_buf)?;
        // Convierto de bytes a string.
        let hostname_str = std::str::from_utf8(&hostname_buf).expect("Error al leer hostname");
        let hostname = hostname_str.to_owned();

        stream.read_exact(&mut num_buffer)?;
        // Una vez que leemos los bytes, los convertimos a un u32
        let size = u32::from_be_bytes(num_buffer);
        // Creamos un buffer para el userName
        let mut username_buf = vec![0; size as usize];
        stream.read_exact(&mut username_buf)?;
        // Convierto de bytes a string.
        let username_str = std::str::from_utf8(&username_buf).expect("Error al leer username");
        let username = username_str.to_owned();

        stream.read_exact(&mut num_buffer)?;
        // Una vez que leemos los bytes, los convertimos a un u32
        let size = u32::from_be_bytes(num_buffer);
        // Creamos un buffer para el server
        let mut server_buf = vec![0; size as usize];
        stream.read_exact(&mut server_buf)?;
        // Convierto de bytes a string.
        let server_str = std::str::from_utf8(&server_buf).expect("Error al leer server");
        let server = server_str.to_owned();

        let user = User{nickname, hostname, username, server};
        Ok(user)
    }
}
