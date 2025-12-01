# Rust-OCI-Oracle-Database

- This repository contains a sample Rust client for querying an Oracle Database using the Oracle Call Interface (OCI).

## Usage

- Development Context: `cargo run`
  - Build and run the program
  - This is the same as: `cargo build && ./target/debug/rust-oci-oracle-database`

- Debug Context: `cargo build`
  - Compiles the project into an executable binary: `./target/debug/rust-oci-oracle-database`
  - Does not execute or run the binary
  - Useful for running in a container environment
  
- Production Context: `cargo build --release`
  - Compiles the project into an optimized executable binary: `./target/release/rust-oci-oracle-database`
  - Suitable for production environments
  
## Background + Dependencies

- This project has the following dependencies:
  - [Sibyl](https://crates.io/crates/sibyl)
  - [Tokio](https://crates.io/crates/tokio)
