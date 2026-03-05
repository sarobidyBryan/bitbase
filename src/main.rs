mod models;
mod services;
mod errors;
mod utils;

use crate::errors::app_error::AppError;
use models::number::Number;
use services::base_converter::BaseConverter;
use services::bitwise::Bitwise;
use utils::input::{read_input, read_string};

fn print_menu() {
    println!("\nChoose an option:");
    println!("0) Exit");
    println!("1) Base N to Decimal");
    println!("2) Decimal to Base N");
    println!("3) Base N to Base M");
    println!("4) Bitwise Operations");
}

fn handle_choice(choice: u32) -> Result<(), AppError> {
    match choice {
        1 => {
            println!("Enter the number: ");
            let value = read_input()?;
            println!("Enter the base: ");
            let base = read_input()?;
            let number = Number::new(value.to_string(), base);
            println!("");
            match BaseConverter::base_n_to_decimal(&number) {
                Ok(result) => println!("-> Decimal value: {}", result),
                Err(e) => eprintln!("Error: {:?}", e),
            }
            println!("");
        }
        2 => {
            println!("Enter the decimal number: ");
            let decimal = read_input()?;
            println!("Enter the target base: ");
            let base = read_input()?;
            println!("");
            match BaseConverter::decimal_to_base_n(decimal, base) {
                Ok(result) => println!("-> Base {} value: {}", base, result),
                Err(e) => eprintln!("Error: {:?}", e),
            }
            println!("");
        }
        3 => {
            println!("Enter the number: ");
            let value = read_input()?;
            println!("Enter the current base: ");
            let current_base = read_input()?;
            println!("Enter the target base: ");
            let target_base = read_input()?;
            let number = Number::new(value.to_string(), current_base);
            println!("");
            match BaseConverter::convert_base_n_to_base_m(&number, target_base) {
                Ok(result) => println!("-> Base {} value: {}", target_base, result),
                Err(e) => eprintln!("Error: {:?}", e),
            }
            println!("");
        }
        4 => {
            println!("Enter the operation (AND, OR, XOR, SL, SR, SET_BIT): ");
            let op = read_string()?;

            let result = match op.to_uppercase().as_str() {
                "AND" | "OR" | "XOR" => {
                    println!("Enter the first binary number: ");
                    let a = read_string()?;
                    println!("Enter the second binary number: ");
                    let b = read_string()?;
                    match op.to_uppercase().as_str() {
                        "AND" => Bitwise::and(&a, &b),
                        "OR"  => Bitwise::or(&a, &b),
                        _     => Bitwise::xor(&a, &b),
                    }
                }
                "SL" => {
                    println!("Enter the binary number to shift: ");
                    let a = read_string()?;
                    println!("Enter the number of positions to shift left: ");
                    let n = read_input()?;
                    Bitwise::shift_left(&a, n)
                }
                "SR" => {
                    println!("Enter the binary number to shift: ");
                    let a = read_string()?;
                    println!("Enter the number of positions to shift right: ");
                    let n = read_input()?;
                    Bitwise::shift_right(&a, n)
                }
                "SET_BIT" => {
                    println!("Enter the binary number: ");
                    let a = read_string()?;
                    println!("Enter the bit position (0 = rightmost bit): ");
                    let pos = read_input()?;
                    println!("Enter the new bit value (0 or 1): ");
                    let val = read_string()?;
                    let val_char = val.chars().next().ok_or(AppError::ParseError)?;
                    Bitwise::set_bit(&a, pos, val_char)
                }
                _ => {
                    eprintln!("Invalid operation");
                    return Ok(());
                }
            };

            match result {
                Ok(r)  => println!("\n-> Result (binary): {}\n", r),
                Err(e) => eprintln!("Error: {:?}", e),
            }
        }
        _ => {
            eprintln!("Invalid option");
        }
    }

    Ok(())
}

fn main() {
    println!("Hello world !");
    loop {
        print_menu();

        let choice = match read_input() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Error reading input: {:?}", e);
                continue;
            }
        };

        if choice == 0 {
            println!("Exiting.");
            break;
        }

        if let Err(e) = handle_choice(choice) {
            eprintln!("Operation failed: {:?}", e);
        }
    }
}