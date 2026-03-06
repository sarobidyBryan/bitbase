use std::collections::HashMap;
use std::fs;

use crate::errors::app_error::AppError;

pub struct Codec {
    encode_map: HashMap<char, String>,
    decode_map: HashMap<String, char>,
}

impl Codec {
    pub fn from_file(path: &str) -> Result<Self, AppError> {
        let content = fs::read_to_string(path).map_err(|_| AppError::ParseError)?;

        let mut encode_map = HashMap::new();
        let mut decode_map = HashMap::new();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let mut parts = line.split_whitespace();
            let ch = parts
                .next()
                .and_then(|s| s.chars().next())
                .ok_or(AppError::ParseError)?;
            let code = parts.next().ok_or(AppError::ParseError)?;

            if code.chars().any(|c| c != '0' && c != '1') {
                return Err(AppError::ParseError);
            }

            encode_map.insert(ch, code.to_string());
            decode_map.insert(code.to_string(), ch);
        }

        Ok(Self { encode_map, decode_map })
    }

    pub fn encode(&self, message: &str) -> Result<Vec<u8>, AppError> {
        let mut buffer: Vec<u8> = Vec::new();
        let mut current_byte: u8 = 0;
        let mut bit_count: u8 = 0;

        for ch in message.chars() {
            let code = self.encode_map.get(&ch).ok_or(AppError::UnknownChar)?;

            for bit in code.chars() {
                current_byte = (current_byte << 1) | if bit == '1' { 1 } else { 0 };
                bit_count += 1;

                if bit_count == 8 {
                    buffer.push(current_byte);
                    current_byte = 0;
                    bit_count = 0;
                }
            }
        }

        if bit_count > 0 {
            current_byte <<= 8 - bit_count;
            buffer.push(current_byte);
        }

        Ok(buffer)
    }

    pub fn decode(&self, bytes: &[u8]) -> Result<String, AppError> {
        let mut result = String::new();
        let mut current_code = String::new();

        for &byte in bytes {
            for i in (0..8).rev() {
                let bit = (byte >> i) & 1;
                current_code.push(if bit == 1 { '1' } else { '0' });

                if let Some(&ch) = self.decode_map.get(&current_code) {
                    result.push(ch);
                    current_code.clear();
                }
            }
        }

        Ok(result)
    }
}
