mod gbx;

#[tokio::main]
async fn main() {
    println!("Hello, world!");

    let addr = "127.0.0.1:5000".parse().unwrap();
    let mut connection = gbx::GbxRemoteConnection::new(addr).await;

    let mut sig_interrupt = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt()).unwrap();
    let mut sig_terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).unwrap();

    loop {
        tokio::select! {
            call = connection.recv_callback() => {
                if let Some(c) = call {
                    println!("GOT CALLBACK: {}", c.name);
                }
            }
            _ = sig_interrupt.recv() => {
                // terminate
                break;
            }
            _ = sig_terminate.recv() => {
                // terminate
                break;
            }
        }
    }

}
