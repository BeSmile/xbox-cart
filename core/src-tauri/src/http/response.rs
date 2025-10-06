use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;

#[derive(Deserialize, Clone, Copy)]
pub enum StatusCode {
    OK = 200,
    InternalServerError = 500,
    PARAMETER = 512,
    NotFound = 404,
    Unauthorized = 403,
}

impl StatusCode {
    pub fn value(&self) -> u16 {
        *self as u16
    }
}

// 自定义序列化
impl Serialize for StatusCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u16(*self as u16)
    }
}

#[derive(Serialize, Deserialize)]
pub struct Response {
    pub message: String,
    pub data: Value,
    pub code: StatusCode,
}