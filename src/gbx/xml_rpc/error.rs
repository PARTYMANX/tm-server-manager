#[derive(Debug)]
pub enum Error {
    UnexpectedTag,
    MalformedInput,
    WriteFailure,
}
