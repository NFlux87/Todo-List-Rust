// Let's make Todo-List
//
// print_name_list
// print_context_list
// function
// Add, check_out_todo, remove

mod todo;

use std::{
    io::Write,
};

use todo::Todo;

fn main() {
    let mut todo_list: Todo = Todo::new();
    todo_list.load_file();
    let mut warning: String = String::from("");

    loop {

        // Clear Screen
        print!("{}[2J{}[1;1H", 27 as char, 27 as char);

        todo_list.print_context_list();

        println!("{}", warning);
        warning = "".to_string();

        let mut choice: String = String::new();
        println!(
            "\tSelect choice
        1. Add new Todo
        2. Check Done Todo
        3. Remove Done Todo
        4. Exit
        "
        );
        print!("Select Choice : ");
        std::io::stdout().flush().unwrap();
        std::io::stdin()
            .read_line(&mut choice)
            .expect("Can't read line");
        let choice= choice.trim().parse::<i32>().unwrap_or(-1);

        /*
            1 => Add Item to Todo-List
            2 => Check Done Todo List
            3 => Remove item Todo-List
            4 => Exit And Save File
        */




        match choice {
            1 => {
                let mut name: String = String::new();
                let mut context: String = String::new();

                println!("Enter Name of list : ");
                std::io::stdin()
                    .read_line(&mut name)
                    .expect("Error : Can't read line of name");

                println!("Enter Context of list : ");
                std::io::stdin()
                    .read_line(&mut context)
                    .expect("Error : Can't read line of context");

                todo_list.add(todo_list.new_list(name, context))
            }
            2 => {
                let mut index: String = String::new();

                println!("Enter Index to check done : ");
                std::io::stdout().flush().unwrap();
                std::io::stdin()
                    .read_line(&mut index)
                    .expect("Error: Can't readline");
                let index: usize = index.trim().parse().expect("Error: Can't parse");
                todo_list.done(index);
            }
            3 => {
                let mut index: String = String::new();

                println!("Enter Index to remove : ");
                std::io::stdout().flush().unwrap();
                std::io::stdin()
                    .read_line(&mut index)
                    .expect("Error: Can't readline");
                let index: usize = index.trim().parse().expect("Error: Can't parse");
                todo_list.remove(index);
            },
            4 => {
                println!("\nSee You Byeee");
                todo_list.save_file();
                break;
            },
            _ => {
                warning = "\nInvalid choice — press 4 to exit".to_string();
            }
        }

    }


  

    
    
}
