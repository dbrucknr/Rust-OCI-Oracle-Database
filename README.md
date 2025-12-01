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

- In order to run this project against a real oracle database, you will need to set the following environment variables into a `./cargo/config.toml` file:
  - `DBNAME`: The name of the Oracle database
  - `DBUSER`: The username for an account on the Oracle database
  - `DBPASS`: The password for the account on the Oracle database
  
- Using a `config.toml` file: [Config](https://doc.rust-lang.org/cargo/reference/config.html)  

```bash
touch ./cargo/config.toml

# Adjust content and add to config.toml
[env]
DBNAME = "..."
DBUSER = "..."
DBPASS = "..."
```

Because this client depends on an OCI runtime environment, you will need to ensure that the OCI libraries are installed and configured on your system. 
- A docker file is provided in the repository to help you get started with a containerized environment.

You must add a `tnsnames.ora` file to your environment. This file contains the connection details for the Oracle database.
  - [tnsnames.ora](https://docs.oracle.com/en/database/oracle/oracle-database/26/netrf/local-naming-parameters-in-tns-ora-file.html#GUID-7F967CE5-5498-427C-9390-4A5C6767ADAA)
  - A sample file with the general syntax has been provided
  
```bash
touch tnsnames.ora

# Adjust settings and add to tnsnames.ora
TESTDB =
  (DESCRIPTION =
    (ADDRESS = (PROTOCOL = TCP)(HOST = mydbhost)(PORT = 1521))
    (CONNECT_DATA =
      (SERVER = DEDICATED)
      (SID = ORCL)
    )
  )
```

- This project has the following dependencies:
  - [Sibyl](https://crates.io/crates/sibyl)
  - [Tokio](https://crates.io/crates/tokio)

- `cargo add sibyl -F sibyl/nonblocking -F sibyl/tokio tokio -F tokio/full`
