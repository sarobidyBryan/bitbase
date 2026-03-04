mod models;
mod services;
mod errors;
mod utils;

use crate::errors::app_error::AppError;
use models::number::Number;
use services::base_converter::BaseConverter;
use utils::input::read_input;

fn print_menu() {
    println!("\nChoose an option:");
    println!("0) Exit");
    println!("1) Base N to Decimal");
    println!("2) Decimal to Base N");
    println!("3) Base N to Base M");
}

fn handle_choice(choice: u32) -> Result<(), AppError> {
    match choice {
        1 => {
            println!("Enter the number: ");
            let value = read_input()?;
            println!("Enter the base: ");
            let base = read_input()?;
            let number = Number::new(value.to_string(), base);
            match BaseConverter::base_n_to_decimal(&number) {
                Ok(result) => println!("Decimal value: {}", result),
                Err(e) => eprintln!("Error: {:?}", e),
            }
        }
        2 => {
            println!("Enter the decimal number: ");
            let decimal = read_input()?;
            println!("Enter the target base: ");
            let base = read_input()?;
            match BaseConverter::decimal_to_base_n(decimal, base) {
                Ok(result) => println!("Base N value: {}", result),
                Err(e) => eprintln!("Error: {:?}", e),
            }
        }
        3 => {
            println!("Enter the number: ");
            let value = read_input()?;
            println!("Enter the current base: ");
            let current_base = read_input()?;
            println!("Enter the target base: ");
            let target_base = read_input()?;
            let number = Number::new(value.to_string(), current_base);
            match BaseConverter::convert_base_n_to_base_m(&number, target_base) {
                Ok(result) => println!("Base M value: {}", result),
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