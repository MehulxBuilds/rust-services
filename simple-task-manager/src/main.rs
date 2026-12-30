use std::io;

struct Task {
    title: String,
    complete: bool
}

fn read_input(message: &str) -> String {
    println!("{}", message);

    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("Failed to read input");

    return input.trim().to_string();
}

fn main() {
    let mut tasks:Vec<Task> = Vec::new();

    println!("Welcome!!! to our simple task manager cli");

    loop {
        println!("Task manager starts!!!");
        println!("1. Add Task");
        println!("2. List Task");
        println!("3. Delete Task");
        println!("4. Exit Task manager");

        let choice = read_input("Enter your choice");

        match choice.as_str() {
            "1" => {
                let title = read_input("Enter task title");
                let task = Task {
                    title: title,
                    complete: false,
                };
                tasks.push(task);
                println!("Task added successfully");
            }

            "2" => {
                if tasks.is_empty() {
                    println!("No task is there")
                } else {
                    println!("\nYour tasks");

                    let mut number = 1;
                    for task in &tasks {
                        println!("{}. {}", number, task.title);
                        println!("completed: {}", task.complete);

                        number += 1;
                    }
                }
            }

            "3" => {
                let input = read_input("Enter task number you want to delete");

                let number = input.parse().unwrap_or(0);

                if number > 0 && number <= tasks.len() {
                    tasks.remove(number-1);
                    println!("Task deleted successfully")
                } else {
                    println!("Invalid task number");
                }
            }

            "4" => {
                println!("Exit!!!");

                break;
            }

            _ => {
                println!("Invalid choice given");
            }
        }
    }
}
