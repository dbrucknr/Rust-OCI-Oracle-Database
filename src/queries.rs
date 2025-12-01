use super::types;
use sibyl::Session;

pub async fn get_all_tables(session: &Session<'_>) -> types::Result<Vec<(String, String)>> {
    // Statement (Query)
    let stmt = session
        .prepare("SELECT owner, table_name FROM all_tables")
        .await?;
    // Streaming Iterator Response
    let rows = stmt.query(()).await?;
    // Response Variable (Collection)
    let mut tables = Vec::new();
    // Consume Response Stream
    while let Some(row) = rows.next().await? {
        let owner = row.get(0)?;
        let table_name = row.get(1)?;
        tables.push((owner, table_name));
    }
    Ok(tables)
}

pub async fn hello_world(session: &Session<'_>) -> types::Result<()> {
    // Statement (Query)
    let stmt = session
        .prepare("SELECT 'Hello, World!' AS test_message FROM dual")
        .await?;
    // Streaming Iterator Response
    let rows = stmt.query(()).await?;
    // Consume Response Stream
    while let Some(row) = rows.next().await? {
        let message: &str = row.get(0)?;
        println!("{}", message);
    }
    Ok(())
}
