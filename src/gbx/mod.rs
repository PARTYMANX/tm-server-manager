use std::{io::{Read, Write}, net::{self, SocketAddr}, sync::{Arc, Mutex}, time};

use tokio::io::{AsyncReadExt, AsyncWriteExt};

mod xml_rpc;
mod packet;

pub struct GbxRemoteConnection {
    handler: Arc<Mutex<u32>>,
    rq_tx: tokio::sync::mpsc::Sender<Request>,
    rs_tx: tokio::sync::broadcast::Sender<Response>,
}

impl GbxRemoteConnection {
    pub async fn new() {
        // TODO: accept ip/port
        let (rq_tx, rs_tx, handler) = GbxCommunicator::new().await;

        let mut result = Self {
            rq_tx,
            rs_tx,
            handler,
        };

        // authenticate
        let auth_data = xml_rpc::Method::Call(xml_rpc::Call {
            name: "Authenticate".to_owned(),
            params: vec![
                xml_rpc::Value::String("SuperAdmin".to_owned()),
                xml_rpc::Value::String("SuperAdmin".to_owned()),
            ],
        });
        let auth_response = result.send_request(auth_data).await;

        match auth_response {
            xml_rpc::Response::Success { params } => {
                if let xml_rpc::Value::Bool(auth_result) = params[0] {
                    println!("Auth response: {}", auth_result);
                }
            },
            xml_rpc::Response::Fault { code, string } => {
                println!("Fault returned: Code: {}, String: \"{}\"", code, string);
            },
        }

        // send chat message
        let chat_data = xml_rpc::Method::Call(xml_rpc::Call {
            name: "ChatSendServerMessage".to_owned(),
            params: vec![
                xml_rpc::Value::String("Hello from tm-server-manager!".to_owned()),
            ],
        });
        let chat_response = result.send_request(chat_data).await;

        match chat_response {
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

    pub async fn send_request(&mut self, data: xml_rpc::Method) -> xml_rpc::Response {
        let handler = {
            let mut handler_lock = self.handler.lock().unwrap();
            let handler = *handler_lock;
            *handler_lock += 1;
            handler
        };

        let request = Request {
            handler,
            data,
        };

        let mut sub = self.rs_tx.subscribe();
        self.rq_tx.send(request).await.unwrap();

        loop {
            let v = sub.recv().await.unwrap();
            if handler == v.handler {
                // got our response
                return v.data;
            }
        }
    }
}

pub struct GbxCommunicator {
    server_socket: tokio::net::TcpStream,
    handler: Arc<Mutex<u32>>,
    rq_rx: tokio::sync::mpsc::Receiver<Request>,
    rs_tx: tokio::sync::broadcast::Sender<Response>,
}

impl GbxCommunicator {
    pub async fn new() -> (tokio::sync::mpsc::Sender<Request>, tokio::sync::broadcast::Sender<Response>, Arc<Mutex<u32>>) {
        // TODO: accept ip/port
        let addr = "127.0.0.1:5000".parse().unwrap();
        let mut server_socket = match addr {
            SocketAddr::V4(_) => {
                let socket = tokio::net::TcpSocket::new_v4().unwrap();
                socket.connect(addr).await.unwrap()
            }
            SocketAddr::V6(_) => {
                let socket = tokio::net::TcpSocket::new_v6().unwrap();
                socket.connect(addr).await.unwrap()
            }
        };

        if !Self::validate_server(&mut server_socket).await {
            println!("Server validation failure!");
            panic!();
        }

        println!("Validated server");

        let (rq_tx, rq_rx) = tokio::sync::mpsc::channel(4);
        let (rs_tx, _) = tokio::sync::broadcast::channel(4);
        let handler = Arc::new(Mutex::new(0x80000000));

        let mut communicator = Self {
            server_socket,
            handler: handler.clone(),
            rq_rx,
            rs_tx: rs_tx.clone(),
        };

        tokio::spawn(async move {
            communicator.message_loop().await
        });

        return (rq_tx, rs_tx, handler);
    }

    async fn message_loop(&mut self) {
        loop {
            let mut buf = [0u8; 4];
            tokio::select! {
                _ = self.server_socket.read_exact(&mut buf) => {
                    println!("got packet");
                    let size = u32::from_le_bytes(buf);

                    let (handler, data) = Self::recv_packet(size as usize, &mut self.server_socket).await;

                    match data {
                        xml_rpc::Method::Call(call) => todo!(),
                        xml_rpc::Method::Response(r) => {
                            let response = Response {
                                handler,
                                data: r,
                            };

                            self.rs_tx.send(response).unwrap();
                        },
                    }

                    // read packet. if callback, spawn callback handler, if response, broadcast response...?
                }
                req = self.rq_rx.recv() => {
                    if let Some(r) = req {
                        println!("got request");

                        Self::send_packet(r.data, r.handler, &mut self.server_socket).await;
                    }
                }
            };
        }
    }

    async fn validate_server(socket: &mut tokio::net::TcpStream) -> bool {
        // get size of header
        let mut header_buf = [0u8; 4];
        socket.read_exact(&mut header_buf).await.unwrap();

        let size = u32::from_le_bytes(header_buf) as usize;
        let mut buf = Vec::with_capacity(size);
        buf.resize(size, 0u8);
        socket.read_exact(&mut buf).await.unwrap();

        buf == b"GBXRemote 2"
    }

    async fn send_packet(data: xml_rpc::Method, handler: u32, socket: &mut tokio::net::TcpStream) -> bool {
        let bytes = match data.to_bytes() {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Failed to serialize data!");
                return false;
            }
        };

        let size = bytes.len() as u32;

        socket.write(&size.to_le_bytes()).await;
        socket.write(&handler.to_le_bytes()).await;
        socket.write(&bytes).await;

        true
    }

    async fn recv_packet(size: usize, socket: &mut tokio::net::TcpStream) -> (u32, xml_rpc::Method) {
        // get size of packet

        //socket.read_exact(&mut u32_buf).await.unwrap();
        //let size = u32::from_le_bytes(u32_buf) as usize;

        let mut u32_buf = [0u8; 4];
        socket.read_exact(&mut u32_buf).await.unwrap();
        let handler = u32::from_le_bytes(u32_buf);

        let mut data_buf = Vec::with_capacity(size);
        data_buf.resize(size, 0u8);
        socket.read_exact(&mut data_buf).await.unwrap();

        let data = xml_rpc::Method::from_bytes(&data_buf).unwrap();

        (handler, data)
    }
}

#[derive(Clone, Debug)]
pub struct Response {
    pub handler: u32,
    pub data: xml_rpc::Response,
}

#[derive(Clone, Debug)]
pub struct Request {
    pub handler: u32,
    pub data: xml_rpc::Method,
}
