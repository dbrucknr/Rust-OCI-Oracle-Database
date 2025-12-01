use std::env::{VarError, var};

#[derive(Debug)]
pub struct OracleDatabaseCreds {
    pub dbname: String,
    pub dbuser: String,
    pub dbpass: String,
}

impl OracleDatabaseCreds {
    pub fn from_env() -> Result<Self, VarError> {
        let dbname = var("DBNAME")?;
        let dbuser = var("DBUSER")?;
        let dbpass = var("DBPASS")?;

        Ok(Self {
            dbname,
            dbuser,
            dbpass,
        })
    }
}
