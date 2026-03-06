
use crate::errors::app_error::AppError;
use crate::models::number::Number;

// 0-9, A-Z, a-z, +, /  → supports bases up to 64
const DIGITS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz+/";

pub struct BaseConverter;

impl BaseConverter {
    fn validate_base(base: u32) -> Result<(), AppError> {
        if base < 2 || base > DIGITS.len() as u32 {
            Err(AppError::InvalidBase)
        } else {
            Ok(())
        }
    }

    fn char_to_digit(c: char) -> Result<u32, AppError> {
        DIGITS.iter()
            .position(|&b| b as char == c)
            .map(|p| p as u32)
            .ok_or(AppError::InvalidDigit)
    }

    fn digit_to_char(d: u32) -> Result<char, AppError> {
        DIGITS.get(d as usize)
            .map(|&b| b as char)
            .ok_or(AppError::InvalidDigit)
    }

    pub fn base_n_to_decimal(number: &Number) -> Result<u32, AppError> {
        Self::validate_base(number.base)?;

        let mut result: u32 = 0;

        for c in number.value.chars() {
            let digit = Self::char_to_digit(c)?;
            if digit >= number.base {
                return Err(AppError::InvalidDigit);
            }
            result = result * number.base + digit;
        }

        Ok(result)
    }

    pub fn decimal_to_base_n(mut decimal: u32, base: u32) -> Result<String, AppError> {
        Self::validate_base(base)?;

        if decimal == 0 {
            return Ok("0".to_string());
        }

        let mut result = String::new();

        while decimal > 0 {
            let remainder = decimal % base;
            result.insert(0, Self::digit_to_char(remainder)?);
            decimal /= base;
        }

        Ok(result)
    }

    pub fn convert_base_n_to_base_m(number: &Number, target_base: u32) -> Result<String, AppError> {
        let decimal = Self::base_n_to_decimal(number)?;
        Self::decimal_to_base_n(decimal, target_base)
    }
}