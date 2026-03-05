use crate::errors::app_error::AppError;

pub struct Bitwise;

impl Bitwise {
    fn validate(s: &str) -> Result<(), AppError> {
        if s.chars().all(|c| c == '0' || c == '1') && !s.is_empty() {
            Ok(())
        } else {
            Err(AppError::ParseError)
        }
    }

    fn pad_equal(a: &str, b: &str) -> (String, String) {
        let len = a.len().max(b.len());
        (format!("{:0>width$}", a, width = len),
         format!("{:0>width$}", b, width = len))
    }

    fn trim_zeros(s: &str) -> &str {
        let t = s.trim_start_matches('0');
        if t.is_empty() { "0" } else { t }
    }

    pub fn and(a: &str, b: &str) -> Result<String, AppError> {
        Self::validate(a)?;
        Self::validate(b)?;
        let (a, b) = Self::pad_equal(a, b);
        let r: String = a.chars().zip(b.chars())
            .map(|(x, y)| if x == '1' && y == '1' { '1' } else { '0' })
            .collect();
        Ok(Self::trim_zeros(&r).to_string())
    }

    pub fn or(a: &str, b: &str) -> Result<String, AppError> {
        Self::validate(a)?;
        Self::validate(b)?;
        let (a, b) = Self::pad_equal(a, b);
        let r: String = a.chars().zip(b.chars())
            .map(|(x, y)| if x == '1' || y == '1' { '1' } else { '0' })
            .collect();
        Ok(Self::trim_zeros(&r).to_string())
    }

    pub fn xor(a: &str, b: &str) -> Result<String, AppError> {
        Self::validate(a)?;
        Self::validate(b)?;
        let (a, b) = Self::pad_equal(a, b);
        let r: String = a.chars().zip(b.chars())
            .map(|(x, y)| if x != y { '1' } else { '0' })
            .collect();
        Ok(Self::trim_zeros(&r).to_string())
    }

    pub fn shift_left(a: &str, n: u32) -> Result<String, AppError> {
        Self::validate(a)?;
        Ok(format!("{}{}", a, "0".repeat(n as usize)))
    }

    pub fn shift_right(a: &str, n: u32) -> Result<String, AppError> {
        Self::validate(a)?;
        let n = n as usize;
        if n >= a.len() {
            return Ok("0".to_string());
        }
        Ok(Self::trim_zeros(&a[..a.len() - n]).to_string())
    }

    /// Set the bit at `pos` (0 = rightmost / LSB) to `val` ('0' or '1').
    /// Extends the string with leading zeros if `pos` exceeds the current length.
    pub fn set_bit(a: &str, pos: u32, val: char) -> Result<String, AppError> {
        Self::validate(a)?;
        if val != '0' && val != '1' {
            return Err(AppError::ParseError);
        }
        let pos = pos as usize;
        let len = a.len().max(pos + 1);
        let mut chars: Vec<char> = format!("{:0>width$}", a, width = len).chars().collect();
        chars[len - 1 - pos] = val;  // convert LSB-index to left-to-right index
        let result: String = chars.into_iter().collect();
        Ok(Self::trim_zeros(&result).to_string())
    }
}