use std::fs;
use std::io::{self, Write};

#[derive(Debug)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

impl Task {
    fn new(id: u32, title: String) -> Task {
        Task { id, title, done: false }
    }

    fn to_string(&self) -> String {
        format!("{}|{}|{}", self.id, self.title, self.done)
    }
}

fn load_tasks() -> Vec<Task> {
    let mut tasks = Vec::new();
    if let Ok(content) = fs::read_to_string("tasks.txt") {
        for line in content.lines() {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() == 3 {
                let id = parts[0].parse::<u32>().unwrap_or(0);
                let title = parts[1].to_string();
                let done = parts[2] == "true";
                tasks.push(Task { id, title, done });
            }
        }
    }
    tasks
}

fn save_tasks(tasks: &Vec<Task>) {
    let content: String = tasks.iter()
        .map(|t| t.to_string())
        .collect::<Vec<String>>()
        .join("\n");
    fs::write("tasks.txt", content).expect("Unable to save tasks");
}

fn add_task(tasks: &mut Vec<Task>, title: String) {
    let id = tasks.len() as u32 + 1;
    tasks.push(Task::new(id, title));
    println!("Task added!");
}

fn list_tasks(tasks: &Vec<Task>) {
    if tasks.is_empty() {
        println!("No tasks found.");
        return;
    }
    for task in tasks {
        let status = if task.done { "✓" } else { "✗" };
        println!("[{}] {} - {}", status, task.id, task.title);
    }
}

fn complete_task(tasks: &mut Vec<Task>, id: u32) {
    for task in tasks.iter_mut() {
        if task.id == id {
            task.done = true;
            println!("Task {} marked as done!", id);
            return;
        }
    }
    println!("Task not found.");
}

fn delete_task(tasks: &mut Vec<Task>, id: u32) {
    let before = tasks.len();
    tasks.retain(|t| t.id != id);
    if tasks.len() < before {
        println!("Task {} deleted!", id);
    } else {
        println!("Task not found.");
    }
}

fn main() {
    let mut tasks = load_tasks();

    loop {
        print!("\nOptions: add / list / done / delete / quit\n> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        match input {
            "add" => {
                print!("Enter task title: ");
                io::stdout().flush().unwrap();
                let mut title = String::new();
                io::stdin().read_line(&mut title).unwrap();
                add_task(&mut tasks, title.trim().to_string());
                save_tasks(&tasks);
            }
            "list" => list_tasks(&tasks),
            "done" => {
                print!("Enter task ID: ");
                io::stdout().flush().unwrap();
                let mut id_input = String::new();
                io::stdin().read_line(&mut id_input).unwrap();
                if let Ok(id) = id_input.trim().parse::<u32>() {
                    complete_task(&mut tasks, id);
                    save_tasks(&tasks);
                }
            }
            "delete" => {
                print!("Enter task ID: ");
                io::stdout().flush().unwrap();
                let mut id_input = String::new();
                io::stdin().read_line(&mut id_input).unwrap();
                if let Ok(id) = id_input.trim().parse::<u32>() {
                    delete_task(&mut tasks, id);
                    save_tasks(&tasks);
                }
            }
            "quit" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Unknown command."),
        }
    }
}