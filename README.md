# TP Store
A simple key-value store server and client implementation in Rust using TCP sockets. This project provides a networked key-value storage system with a Redis-like command interface.
## Supported Commands
+ `SET key value` - Store a key-value pair
+ `GET key` - Retrieve value for a key
+ `DEL key` - Delete a key-value pair
+ `KEYS` - List all keys in the store
+ `PING` - PONG

## Quick Start
### Running the Server
```shell
cargo run --bin tp
```

The server will start on 127.0.0.1:6543 by default. You can specify a custom address:
```shell
cargo run --bin tp 0.0.0.0:8080
```
### Running the Client
```shell
  cargo run --bin test_client
```