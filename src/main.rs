use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

const APP_NAME: &str = "CodeLibrary";

#[derive(Serialize, Deserialize, Debug)]
struct Project {
    id: String,
    name: String,
    collection: String,
    path: PathBuf,
    status: ProjectStatus,
    stack: Vec<String>,
    total_codetime_seconds: u64,
    last_worked_at: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
enum ProjectStatus {
    Active,
    Paused,
    Completed,
    Idea,
    Archived,
}

fn main() {
    let project1 = Project {
        id: String::from("P-1"),
        name: String::from("TooList"),
        collection: String::from("Side Project"),
        path: PathBuf::from("/home/andreanove/Project/TooList/"),
        status: ProjectStatus::Completed,
        stack: vec![String::from("django"), String::from("tailwind")],
        total_codetime_seconds: 3600,
        last_worked_at: Some(String::from("2026-12-03")),
    };

    let project2 = Project {
        id: String::from("P-4"),
        name: String::from("NeuralNotes"),
        collection: String::from("AI Experiment"),
        path: PathBuf::from("/home/andreanove/Lab/neural-notes/"),
        status: ProjectStatus::Paused,
        stack: vec![String::from("python"), String::from("pytorch")],
        total_codetime_seconds: 0,
        last_worked_at: None,
    };

    println!("{:#?}", project1);
    println!("{:#?}", project2);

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
        println!("{}", p.path.display());
    }
}

fn add_project(projects: &mut Vec<Project>) {
    print!("Enter project path: ");

    io::stdout().flush().unwrap();
    let mut project_path: String = String::new();

    io::stdin().read_line(&mut project_path).unwrap();

    let project_path: String = project_path.trim().to_string();

    if Path::new(&project_path).is_dir() {
        let project_path: PathBuf = PathBuf::from(project_path);

        let p: Project = Project {
            id: String::from("P-2"),
            name: String::from("RustyCLI"),
            collection: String::from("Open Source"),
            path: project_path,
            status: ProjectStatus::Active,
            stack: vec![
                String::from("rust"),
                String::from("clap"),
                String::from("tokio"),
            ],
            total_codetime_seconds: 14850,
            last_worked_at: Some(String::from("2026-12-02")),
        };

        println!("Adding Project: {}", p.path.display());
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
