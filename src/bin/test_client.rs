use std::env;
use tokio::net::TcpStream;
use tokio::io::{AsyncWriteExt, AsyncReadExt};

#[tokio::main]
async fn main() -> anyhow::Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let mut addr = String::from("127.0.0.1:6543");

    if let Some(arg1) = args.get(1) {
        addr = arg1.clone();
    }

    let mut stream = TcpStream::connect(&addr).await?;
    println!("Connected to {}!", addr);

    let commands = [
        "SET name John",
        "GET name",
        "SET age 25",
        "GET age",
        "KEYS",
        "PING",
        "DEL name",
        "GET name",
    ];

    for cmd in commands {
        println!("\nSending: {}", cmd);

        stream.write_all(format!("{}\n", cmd).as_bytes()).await?;

        let mut buffer = [0; 1024];
        let n = stream.read(&mut buffer).await?;
        let response = String::from_utf8_lossy(&buffer[..n]);
        println!("Response: {}", response.trim());

        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }

    Ok(())
}