pub mod env;
pub mod types;

#[tokio::main]
async fn main() -> types::Result<()> {
    // Inspect runtime environment for a valid Oracle OCI Driver
    let oracle = sibyl::env()?;
    // Load .env Credentials into script
    let creds = env::OracleDatabaseCreds::from_env()?;
    // Initialize the Oracle Database Connection
    let session = oracle
        .connect(&creds.dbname, &creds.dbuser, &creds.dbpass)
        .await?;

    Ok(())
}
