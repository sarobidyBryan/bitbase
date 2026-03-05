use std::io;
use crate::errors::app_error::AppError;

pub fn read_input() -> Result<u32, AppError> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)
        .map_err(|_| AppError::ParseError)?;
    
    input.trim().parse::<u32>()
        .map_err(|_| AppError::ParseError)
}

pub fn read_string() -> Result<String, AppError> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)
        .map_err(|_| AppError::ParseError)?;

    Ok(input.trim().to_string())
}