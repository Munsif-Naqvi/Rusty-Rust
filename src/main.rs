use std::io::{self, Write};
use serde::{Serialize, Deserialize};
use std::fs;
use std::path::Path;
use std::str::FromStr;

mod prac {
    pub mod algos;
    pub mod shapes;
    pub mod calculation;
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
enum priority {
    Low,
    Medium,
    High,
}
#[derive(Serialize, Deserialize, Debug)]
struct Task
{
    title: String,
    description: String,
    priority: priority,
    due_date: String,
    created_at: String,
    updated_at: String,
    done: bool
}

impl FromStr for priority {
    type Err = ();

    fn from_str(input: &str) -> Result<priority, Self::Err> {
        match input.to_lowercase().as_str() {
            "low" => Ok(priority::Low),
            "medium" => Ok(priority::Medium),
            "high" => Ok(priority::High),
            _ => Err(()),
        }
    }
}

impl Task 
{
    fn new_task(title: String, description: String, priority: priority, due_date: String) -> Self {
        let now = chrono::Local::now().to_string();
        Task {
            title,
            description,
            priority,
            due_date,
            created_at: now.clone(),
            updated_at: now.clone(),
            done: false
        }
    }
}

fn take_input(message: &str) -> String {

    let mut input = String::new();
    println!("{}", message);
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input.trim().to_string()
}

fn save_task() {

    let mut tasks = load_tasks("tasks.json");

    let title = take_input("Enter task title: ");
    let description = take_input("Enter task description: ");
    let priority:priority = take_input("Enter task priority (low, medium, high): ").parse::<priority>().unwrap();
    let due_date = take_input("Enter task due date: ");

    let task = Task::new_task(title, description, priority, due_date);
    tasks.push(task);
    let filename = "tasks.json";
    
    let json = serde_json::to_string_pretty(&tasks).expect("Failed to serialize");
    fs::write(filename, json).expect("Unable to write file");
    
    print!("Task saved successfully!");
}

fn load_tasks(filename: &str) -> Vec<Task> {
    if !Path::new(filename).exists() {
        return Vec::new();
    }

    let data = fs::read_to_string(filename).expect("Unable to read file");
    serde_json::from_str(&data).unwrap_or_else(|_| Vec::new())
}

fn view_tasks() {
        let filename = "tasks.json";
        let tasks = load_tasks(filename);

    for (index, task) in tasks.iter().enumerate() {
        println!("\n<<<<==== Task {} ====>>>>", index + 1);
        println!("Title: {}", task.title);
        println!("Description: {}", task.description);
        println!("Priority: {:?}", task.priority);
        println!("Due Date: {}", task.due_date);
        println!("Created At: {}", task.created_at);
        println!("Updated At: {}", task.updated_at);
        println!("Done: {}", task.done);
        println!();
    }
}

fn mark_task_done() {
    let filename = "tasks.json";
    let mut tasks = load_tasks(filename);
    view_tasks();

    let mut index = take_input("Enter the index of the task to mark as done: ").parse::<usize>().unwrap();
    
    index -= 1;
    if index < tasks.len() {
        tasks[index].done = true;
        tasks[index].updated_at = chrono::Local::now().to_string();
        let json = serde_json::to_string_pretty(&tasks).expect("Failed to serialize");
        fs::write(filename, json).expect("Unable to write file");
        println!("Task marked as done!");
    } else {
        println!("Invalid task index!");
    }
}

fn delete_task() {

    let filename = "tasks.json";
    let mut tasks = load_tasks(filename);
    view_tasks();

    let index = match take_input("Enter task index: ").parse::<usize>() {
    Ok(index) if index > 0 => index - 1,
    _ => {
        println!("Invalid task index!");
        return;
    }
};
    if index < tasks.len() {
        tasks.remove(index);
        let json = serde_json::to_string_pretty(&tasks).expect("Failed to serialize");
        fs::write(filename, json).expect("Unable to write file");
        println!("Task deleted!");
    } else {
        println!("Invalid task index!");
    }
}

fn main_menu() {
    println!("\n<<<<==== Task Manager ====>>>>");
    println!("1. Save Task");
    println!("2. View Tasks");
    println!("3. Mark Task as Done");
    println!("4. Delete Task");
    println!("0. Exit");
}

fn main()
    {
        
        let mut choice = 1;
        while choice != 0
        {
            main_menu();
            choice = take_input("\nEnter your choice: ").parse::<u32>().unwrap();
            match choice
            {
                1=> save_task(),
                2=> view_tasks(),
                3=> mark_task_done(),
                4=> delete_task(),
                0=> println!("Exiting..."),
                _ => println!("Invalid choice!"),
            }
        }
    }




