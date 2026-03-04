

use crate::errors::app_error::AppError;
use crate::models::number::Number;

pub struct BaseConverter;

impl BaseConverter{
    pub fn base_n_to_decimal(number: &Number) -> Result<u32, AppError>{
        if number.base < 2 {
            return Err(AppError::InvalidBase);
        }

        let mut result: u32 = 0;

        for c in number.value.chars(){
            let digit = c.to_digit(number.base)
                .ok_or(AppError::InvalidDigit)?;
            result = result * number.base + digit;
        }

        Ok(result)
    }

    pub fn decimal_to_base_n(mut decimal: u32, base: u32)-> Result<String, AppError>{
        if base < 2 {
            return Err(AppError::InvalidBase);
        }

        if decimal == 0 {
            return Ok("0".to_string());
        }

        let mut result = String::new();

        while decimal > 0 {
            let remainder = decimal % base;

            let digit = std::char::from_digit(remainder, base)
                .ok_or(AppError::InvalidDigit)?;
            
            result.insert(0, digit);
            decimal /= base;
        }

        Ok(result)
    }

    pub fn convert_base_n_to_base_m(number: &Number, target_base: u32) -> Result<String, AppError>{
        let decimal = Self::base_n_to_decimal(number)?;
        Self::decimal_to_base_n(decimal, target_base)
    }
}