use std::io::{self, Write};

pub struct MockTcpStream {
    pub write_data: Vec<u8>,
    pub read_data: Vec<u8>,
}

impl Write for MockTcpStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_data.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.write_data.flush()
    }
}

impl Default for MockTcpStream {
    fn default() -> Self {
        Self::new()
    }
}

impl MockTcpStream {
    pub fn new() -> MockTcpStream {
        MockTcpStream {
            write_data: Vec::new(),
            read_data: Vec::new(),
        }
    }
}
