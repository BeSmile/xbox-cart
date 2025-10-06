use serde::{Serialize, Serializer};

#[derive(thiserror::Error, Debug)]
pub enum DynXboxError {
    #[error("Parse error: {0}")]
    ParseError(#[from] serde_json::Error),
    #[error("Std error: {0}")]
    StdError(#[from] Box<dyn std::error::Error>),
    #[error("Database error: {0}")]
    DatabaseError(#[from] diesel::result::Error),
    #[error("request Error: {0}")]
    RequestError(#[from] reqwest::Error),
    #[error("错误的请求: {0}")]
    BadRequest(String),
    #[error("Config获取失败: {0}")]
    ConfigError(String),
    // #[error("Sqlite连接错误: {0}")]
    // DatabaseConnectionError(#[from] RuntimeError),
}

pub type DynResult<T> = Result<T, DynXboxError>;


impl Serialize for DynXboxError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeStruct;

        let mut state = serializer.serialize_struct("DynXboxError", 3)?;

        match self {
            DynXboxError::DatabaseError(e) => {
                state.serialize_field("type", "DatabaseError")?;
                state.serialize_field("message", &e.to_string())?;
                state.serialize_field("code", &1001)?;
            }
            DynXboxError::RequestError(e) => {
                state.serialize_field("type", "RequestError")?;
                state.serialize_field("message", &e.to_string())?;
                state.serialize_field("code", &2001)?;
            }
            DynXboxError::BadRequest(msg) => {
                state.serialize_field("type", "BadRequest")?;
                state.serialize_field("message", msg)?;
                state.serialize_field("code", &4001)?;
            }
            DynXboxError::ConfigError(e) => {
                state.serialize_field("type", "ConfigError")?;
                state.serialize_field("message", &e.to_string())?;
                state.serialize_field("code", &1004)?;
            }
            DynXboxError::ParseError(e) => {
                state.serialize_field("type", "ParseError")?;
                state.serialize_field("message", &e.to_string())?;
                state.serialize_field("code", &1005)?;
            }
            DynXboxError::StdError(e) => {
                state.serialize_field("type", "StdError")?;
                state.serialize_field("message", &e.to_string())?;
                state.serialize_field("code", &1020)?;
            }
        }

        state.end()
    }
}