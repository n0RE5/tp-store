use tp::{KvStore};
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use crate::command::process_command;

pub async fn start_server(addr: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    let store = KvStore::new();

    println!("Server running on {}", addr);

    loop {
        let (socket, _) = listener.accept().await?;
        let store_clone = store.clone();

        tokio::spawn(async move {
            if let Err(e) = handle_client(socket, store_clone).await {
                eprintln!("Error handling client: {}", e);
            }
        });
    }
}

async fn handle_client(mut socket: TcpStream, store: KvStore) -> anyhow::Result<()> {
    let mut buffer = [0; 1024];

    loop {
        let n = socket.read(&mut buffer).await?;
        if n == 0 {
            break; // Client disconnected
        }
        let request = String::from_utf8_lossy(&buffer[..n]);
        let response = process_command(&request, &store).await?;

        socket.write_all(response.as_bytes()).await?
    }

    Ok(())
}