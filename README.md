# Relay

A one-shot encrypted file drop between two machines running Rust.

## Try it

Install stable Rust and run from the repository root.

```sh
cargo run -- receive 127.0.0.1:9011 copy.txt
# In another terminal paste the printed public key in place of KEY
cargo run -- send 127.0.0.1:9011 original.txt KEY
```

Choose the receiver's LAN IP instead of loopback for another device. Verify the fresh age recipient key in person. The receiver chooses a new filename. Only one connection and 16 MiB of plaintext per session. Encryption protects contents but anyone with the public key can send a file. Use a trusted network and inspect files before opening.

## Development

Run `cargo test` for regression checks and `cargo run -- --help` for this guide. MIT licensed.
