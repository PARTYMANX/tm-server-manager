use std::{io::{Read, Write}, net, time};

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

        // authenticate
        let auth_data = xml_rpc::Method::Call(xml_rpc::Call {
            name: "Authenticate".to_owned(),
            params: vec![
                xml_rpc::Value::String("SuperAdmin".to_owned()),
                xml_rpc::Value::String("SuperAdmin".to_owned()),
            ],
        });
        Self::send_packet(auth_data, 0x80000000, &mut socket);

        let (handler, response) = Self::recv_packet(&mut socket);

        if let xml_rpc::Method::Response(resp) = response {
            match resp {
                xml_rpc::Response::Success { params } => {
                    if let xml_rpc::Value::Bool(auth_result) = params[0] {
                        println!("Auth response: {}", auth_result);
                    }
                },
                xml_rpc::Response::Fault { code, string } => {
                    println!("Fault returned: Code: {}, String: \"{}\"", code, string);
                },
            }
        }

        // send chat message
        let auth_data = xml_rpc::Method::Call(xml_rpc::Call {
            name: "ChatSendServerMessage".to_owned(),
            params: vec![
                xml_rpc::Value::String("Hello from tm-server-manager!".to_owned()),
            ],
        });
        Self::send_packet(auth_data, 0x80000001, &mut socket);

        let (handler, response) = Self::recv_packet(&mut socket);

        if let xml_rpc::Method::Response(resp) = response {
            match resp {
                xml_rpc::Response::Success { params } => {
                    if let xml_rpc::Value::Bool(auth_result) = params[0] {
                        println!("Chat response: {}", auth_result);
                    }
                },
                xml_rpc::Response::Fault { code, string } => {
                    println!("Fault returned: Code: {}, String: \"{}\"", code, string);
                },
            }
        }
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

    fn send_packet(data: xml_rpc::Method, handler: u32, socket: &mut net::TcpStream) -> bool {
        let bytes = match data.to_bytes() {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Failed to serialize data!");
                return false;
            }
        };

        let size = bytes.len() as u32;

        socket.write(&size.to_le_bytes());
        socket.write(&handler.to_le_bytes());
        socket.write(&bytes);

        true
    }

    fn recv_packet(socket: &mut net::TcpStream) -> (u32, xml_rpc::Method) {
        // get size of packet
        let mut u32_buf = [0u8; 4];

        socket.read_exact(&mut u32_buf).unwrap();
        let size = u32::from_le_bytes(u32_buf) as usize;

        socket.read_exact(&mut u32_buf).unwrap();
        let handler = u32::from_le_bytes(u32_buf);

        let mut data_buf = Vec::with_capacity(size);
        data_buf.resize(size, 0u8);
        socket.read_exact(&mut data_buf).unwrap();

        let data = xml_rpc::Method::from_bytes(&data_buf).unwrap();

        (handler, data)
    }
}
