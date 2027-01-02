use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    println!("CodeLibrary");
    println!("1. Open Projects");
    println!("2. Add Project");
    print!("Select: ");
    io::stdout().flush().expect("Failed to flush output");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read_line");
    let clean_input = input.trim().parse::<u32>();
    match clean_input {
        Ok(1) => open_projects(),
        Ok(2) => add_project(),
        _ => println!("Error"),
    }
}

fn open_projects() {}

fn add_project() {}
