// src/main.rs
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Todo {
    id: u32,
    title: String,
    done: bool,
}

impl Todo {
    fn new(id: u32, title: &str) -> Self {
        Todo {
            id,
            title: title.to_string(), // &str → String (owned)
            done: false,
        }
    }
}

struct TodoApp {
    todos: Vec<Todo>,
    next_id: u32,
}

impl TodoApp {
    fn new() -> Self {
        TodoApp { todos: vec![], next_id: 1 }
    }

    fn add(&mut self, title: &str) {
        let todo = Todo::new(self.next_id, title);
        self.todos.push(todo);
        self.next_id += 1;
    }

    fn complete(&mut self, id: u32) -> Result<(), String> {
        match self.todos.iter_mut().find(|t| t.id == id) {
            Some(todo) => { todo.done = true; Ok(()) }
            None => Err(format!("Todo {} not found", id)),
        }
    }

    fn list(&self) {
        for todo in &self.todos {
            let status = if todo.done { "✅" } else { "⬜" };
            println!("{} [{}] {}", status, todo.id, todo.title);
        }
    }

    fn save(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(&self.todos)?;
        fs::write(path, json)?;
        Ok(())
    }

    fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let todos: Vec<Todo> = serde_json::from_str(&content)?;
        let next_id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        Ok(TodoApp { todos, next_id })
    }
}

fn main() {
    let mut app = TodoApp::load("todos.json").unwrap_or_else(|_| TodoApp::new());

    let args: Vec<String> = std::env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        Some("add") => {
            let title = args[2..].join(" ");
            app.add(&title);
            println!("Added: {}", title);
        }
        Some("done") => {
            let id: u32 = args[2].parse().expect("Invalid ID");
            match app.complete(id) {
                Ok(_) => println!("Marked done!"),
                Err(e) => println!("Error: {}", e),
            }
        }
        Some("list") | None => app.list(),
        _ => println!("Usage: todo [add|done|list]"),
    }

    app.save("todos.json").expect("Failed to save");
}