use std::{io::Read, net, time};

mod xml_rpc;
mod packet;

pub struct GbxCommunicator {
}

impl GbxCommunicator {
    pub fn new() {
        // TODO: accept ip/port
        let addr = "127.0.0.1:5000".parse().unwrap();
        let mut socket = net::TcpStream::connect_timeout(
            &addr,
            time::Duration::from_secs(10),
        ).unwrap();

        if !Self::validate_server(&mut socket) {
            println!("Server validation failure!");
            return;
        }

        println!("Validated server");

        // TODO: authenticate
    }

    fn validate_server(socket: &mut net::TcpStream) -> bool {
        // get size of header
        let mut header_buf = [0u8; 4];
        socket.read_exact(&mut header_buf).unwrap();

        let size = u32::from_le_bytes(header_buf) as usize;
        let mut buf = Vec::with_capacity(size);
        buf.resize(size, 0u8);
        socket.read_exact(&mut buf).unwrap();

        buf == b"GBXRemote 2"
    }
}
