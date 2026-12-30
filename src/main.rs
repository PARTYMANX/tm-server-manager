mod gbx;

#[tokio::main]
async fn main() {
    println!("Hello, world!");

    gbx::GbxRemoteConnection::new().await;
}
