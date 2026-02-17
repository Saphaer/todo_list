use std::io;

fn main() {
    let mut tasks: Vec<String> = Vec::new();
    loop {
        let mut choice = String::new();
        println!("Welcome to Rust Todo-list!\nWhat do you want to do?");
        menu();

        io::stdin().read_line(&mut choice).expect("Input a number");
        let choice: u32 = match choice.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        match choice {
            1 => {
                clear();
                println!("Write a task:");
                let mut task = String::new();
                io::stdin().read_line(&mut task).expect("");
                tasks.push(task.trim().to_string());
                clear();
            }
            2 => {
                clear();
                show_tasks(&tasks);
                println!("\nWhich task do you want to delete?:");
                let mut delete = String::new();
                io::stdin().read_line(&mut delete).expect("");
                let delete: u32 = match delete.trim().parse() {
                    Ok(num) => num,
                    Err(_) => {
                        println!("Input a number!");
                        continue;
                    }
                };
                if delete > 0 && delete <= tasks.len() as u32 {
                    tasks.remove((delete - 1) as usize);
                    clear();
                } else {
                    println!("Input a number in rage of your tasks!")
                };
            }
            3 => {
                clear();
                if tasks.is_empty() {
                    println!("There is no tasks!");
                    pause();
                } else {
                    show_tasks(&tasks);
                    pause();
                    clear();
                };
            }
            4 => {
                break;
            }

            _ => {
                continue;
            }
        }
    }
}

fn menu() {
    println!("1.Add a task.");
    println!("2.Remove a task.");
    println!("3.See current tasks.");
    println!("4.Exit.");
}

fn clear() {
    print!("{}[2J{}[1;1H", 27 as char, 27 as char);
}

fn pause() {
    let mut empty = String::new();
    io::stdin().read_line(&mut empty).expect("");
}

fn show_tasks(tasks: &Vec<String>) {
    for (i, task) in tasks.iter().enumerate() {
        println!("{}.{}", i + 1, task)
    }
}
