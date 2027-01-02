use rusqlite::Connection;
use std::io::{self, Write};

fn main() {
    let conn = init_db().expect("Database Error");
    println!("CodeLibrary");
    println!("1. Open Projects");
    println!("2. Add Project");
    let input = ask("Select: ").parse::<u32>();
    match input {
        Ok(1) => open_projects(&conn),
        Ok(2) => add_project(&conn),
        _ => println!("Error"),
    }
}

fn open_projects(conn: &Connection) {}

fn add_project(conn: &Connection) {
    let project_name = ask("Project Name: ");
    let project_path = ask("Project Path: ");
    save_project(conn, &project_name, &project_path).expect("Write Error");
}

fn init_db() -> rusqlite::Result<Connection> {
    let conn = Connection::open("data.db")?;
    conn.execute("CREATE TABLE IF NOT EXISTS projects (id INTEGER PRIMARY KEY, name TEXT NOT NULL, path TEXT NOT NULL)", ())?;
    Ok(conn)
}

fn save_project(conn: &Connection, project_name: &str, project_path: &str) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO projects (name, path) VALUES (?1, ?2)",
        (project_name, project_path),
    )?;
    Ok(())
}

fn ask(label: &str) -> String {
    print!("{label}");
    io::stdout().flush().expect("Failed to flush");
    let mut buf = String::new();

    io::stdin()
        .read_line(&mut buf)
        .expect("Failed to read line");
    buf.trim().to_string()
}
