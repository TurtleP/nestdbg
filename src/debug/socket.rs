use std::{
    io::{Read, Result},
    net::{Shutdown, SocketAddr, TcpStream},
    time::Duration,
};

pub struct Socket {
    stream: TcpStream,
    buffer: Vec<u8>,
}

const SOCKET_BUFFER_SIZE: usize = 0x1000;

impl Drop for Socket {
    fn drop(&mut self) {
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

impl Socket {
    pub fn connect(address: impl Into<SocketAddr>, timeout: Option<Duration>) -> Result<Self> {
        let address = address.into();
        let timeout = timeout.unwrap_or(Duration::from_secs(3));
        let stream = TcpStream::connect_timeout(&address, timeout)?;
        Ok(Self {
            stream,
            buffer: vec![0; SOCKET_BUFFER_SIZE],
        })
    }

    pub fn read(&mut self) -> Result<Option<&[u8]>> {
        match self.stream.read(&mut self.buffer) {
            Ok(0) => Ok(None),
            Ok(n) => Ok(Some(&self.buffer[..n])),
            Err(e) => Err(e),
        }
    }
}
