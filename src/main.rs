use std::{io};
use std::io::{Write};

const APP_NAME: &str= "CodeLibrary";

fn main() {
    println!("Welcome to {}", APP_NAME);
    loop {
        println!(" 1.Open Project \n 2.Add Project \n 3.Update Project \n 4.Delete Project \n 5.Exit");
        print!("You selected: ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        match input {
            "1" => open_project(),
            "2" => add_project(),
            "3" => update_project(),
            "4" => delete_project(),
            "5" => {
                println!("Exiting...");
                break;
            }
            _ => println!("Invalid input. Please try again.")
        };
    }
}

fn open_project(){
    println!("Opening Project...");
}

fn add_project() {
    println!("Adding Project...");
}

fn update_project(){
    println!("Updating Project...");
}

fn delete_project(){
    println!("Deleting Project...");
}