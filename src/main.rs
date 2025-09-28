use std::env;

mod server;
mod command;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Starting KV store...");
    let args: Vec<String> = env::args().collect();
    let mut addr = String::from("127.0.0.1:6543");

    if let Some(arg1) = args.get(1) {
        addr = arg1.clone();
    }

    server::start_server(&addr).await
}
