use serde::{Deserialize, Serialize};
use std::io;
use std::io::Write;
use std::path::Path;

const APP_NAME: &str = "CodeLibrary";

#[derive(Serialize, Deserialize)]
struct Project {
    path: String,
}

fn main() {
    let mut projects: Vec<Project> = Vec::new();
    println!("Welcome to {}", APP_NAME);
    loop {
        println!(
            " 1.Open Project \n 2.Add Project \n 3.Update Project \n 4.Delete Project \n 5.Exit"
        );
        print!("You selected: ");
        io::stdout().flush().unwrap();
        let mut input: String = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input: &str = input.trim();
        match input {
            "1" => list_projects(),
            "2" => add_project(&mut projects),
            "3" => update_project(),
            "4" => delete_project(),
            "5" => {
                println!("Exiting...");
                break;
            }
            _ => println!("Invalid input. Please try again."),
        };
    }
}

fn list_projects() {
    let text: String = std::fs::read_to_string("data.json").unwrap();
    let data: Vec<Project> = serde_json::from_str(&text).unwrap();
    for p in data {
        println!("{}", p.path);
    }
}

fn add_project(projects: &mut Vec<Project>) {
    print!("Enter project path: ");

    io::stdout().flush().unwrap();
    let mut project_path: String = String::new();

    io::stdin().read_line(&mut project_path).unwrap();

    let project_path: String = project_path.trim().to_string();

    if Path::new(&project_path).is_dir() {
        let p: Project = Project { path: project_path };
        println!("Adding Project: {}", p.path);
        projects.push(p);
        save_project(projects);
    } else {
        println!("Project path is not valid folder.");
    }
}

fn update_project() {
    //TODO: Implement update project functionality
}

fn delete_project() {
    // TODO: Implement delete project functionality
}

fn save_project(projects: &Vec<Project>) {
    let json: String = serde_json::to_string_pretty(&projects).unwrap();
    std::fs::write("data.json", json).unwrap();
    println!("Success");
}
