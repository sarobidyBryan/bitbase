#[derive(Debug)]
pub enum AppError {
    InvalidDigit,
    InvalidBase,
    ParseError,
    UnknownChar,
}