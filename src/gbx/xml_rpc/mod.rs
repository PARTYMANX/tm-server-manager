// xml-rpc is genuinely the worst data format i've ever encountered in my life.
// whoever came up with this is on a different planet entirely.
mod error;
mod deserialize;
mod serialize;

use std::collections::HashMap;

pub use error::Error;

#[derive(Clone, Debug)]
pub enum Method {
    Call(Call),
    Response(Response),
}

#[derive(Clone, Debug)]
pub struct Call {
    pub name: String,
    pub params: Vec<Value>,
}

#[derive(Clone, Debug)]
pub enum Response {
    Success {
        params: Vec<Value>,
    },
    Fault {
        code: i32,
        string: String,
    },
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Value {
    Bool(bool),
    Int(i32),
    String(String),
    Array(Vec<Value>),
    Struct(HashMap<String, Value>),
}
