use std::env::{VarError, var};

#[derive(Debug)]
pub struct OracleDatabaseCreds {
    pub dbname: String,
    pub dbuser: String,
    pub dbpass: String,
}

impl OracleDatabaseCreds {
    pub fn from_env() -> Result<Self, OracleDatabaseCredsError> {
        Ok(Self {
            dbname: get_env("DBNAME")?,
            dbuser: get_env("DBUSER")?,
            dbpass: get_env("DBPASS")?,
        })
    }
}

#[derive(Debug)]
pub enum OracleDatabaseCredsError {
    Empty(&'static str),
    Missing(&'static str),
    InvalidUnicode(&'static str),
}
impl std::fmt::Display for OracleDatabaseCredsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OracleDatabaseCredsError::Missing(key) => {
                write!(f, "Missing environment variable: {}", key)
            }
            OracleDatabaseCredsError::InvalidUnicode(key) => {
                write!(f, "Invalid Unicode in environment variable: {}", key)
            }
            OracleDatabaseCredsError::Empty(key) => {
                write!(f, "Empty environment variable: {}", key)
            }
        }
    }
}
impl std::error::Error for OracleDatabaseCredsError {}

/// Improve error handling for environment variable retrieval. Without this
/// granular mapping, missing or invalid .env settings simply show as "Not Present"
fn get_env(key: &'static str) -> Result<String, OracleDatabaseCredsError> {
    match var(key) {
        Ok(value) => {
            if value.trim().is_empty() {
                Err(OracleDatabaseCredsError::Empty(key))
            } else {
                Ok(value)
            }
        }
        Err(VarError::NotPresent) => Err(OracleDatabaseCredsError::Missing(key)),
        Err(VarError::NotUnicode(_)) => Err(OracleDatabaseCredsError::InvalidUnicode(key)),
    }
}
