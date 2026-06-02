// Let's make Todo-List
//
// print_name_list
// print_context_list
// function
// Add, check_out_todo, remove

mod todo;


use eframe::egui;
use egui_extras::{Column, TableBuilder};
use todo::Todo;

fn main() -> eframe::Result {
    /*

    Todo List Version CLI Terminal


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

    Load Todo List  
    */

    let option = eframe::NativeOptions::default();

    eframe::run_native(
        "Todo-List",
        option,
        Box::new(|_cc| Ok(Box::<MyApp>::default())),
    )
}




struct MyApp {
    name: String,
    context: String,
    todo: Todo,
    index: String,
}

impl Default for MyApp {
    fn default() -> Self {
        // Load file from To-do List.csv
        let mut todo = Todo::new();
        todo.load_file();

        Self {
            name: "".to_owned(),
            context: "".to_owned(),
            todo,
            index: "-1".to_owned(),
        }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, _ui: &mut egui::Ui, _frame: &mut eframe::Frame) {}

    // Update By Normal will update every 60 times per 1 second 60 FPS
    #[allow(deprecated)]
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("Todo List");

                ui.add_space(10.0);

                ui.text_edit_singleline(&mut self.name);
                ui.text_edit_multiline(&mut self.context);

                // Add button for Add item to List
                if ui.button("Add").clicked() {
                    // add todo

                    let b_name: String = self.name.clone();
                    let b_context: String = self.context.clone();

                    let item = self.todo.new_list(b_name, b_context);
                    self.todo.add(item);
                    // self.todo.print_context_list();
                    // self.todo.save_file();
                }
                ui.add_space(50.0);

                // Show data
                TableBuilder::new(ui)
                    .striped(true)
                    .column(Column::auto()) // Status
                    .column(Column::auto()) // Index
                    .column(Column::remainder()) // Name
                    .column(Column::remainder()) // Context
                    .header(20.0, |mut header| {
                        header.col(|ui| {
                            ui.label("Status");
                        });
                        header.col(|ui| {
                            ui.label("Index");
                        });
                        header.col(|ui| {
                            ui.label("Name");
                        });
                        header.col(|ui| {
                            ui.label("Context");
                        });
                    })
                    .body(|mut body| {
                        for (i, item) in self.todo.items.iter().enumerate() {
                            body.row(20.0, |mut row| {
                                row.col(|ui| {
                                    ui.label(if item.check { "✔" } else { "✘" });
                                });

                                row.col(|ui| {
                                    ui.label((i + 1).to_string());
                                });

                                row.col(|ui| {
                                    ui.label(&item.name);
                                });

                                row.col(|ui| {
                                    ui.label(&item.context);
                                });
                            });
                        }
                    });

                // Done
                ui.text_edit_singleline(&mut self.index);
                if ui.button("done").clicked() {
                    let index_usize: usize = self.index.clone().trim().parse::<usize>().expect("Can't parse");
                    self.todo.done(index_usize);
                };
                // Remove
                if ui.button("remove").clicked() {
                    let index_usize: usize = self.index.clone().trim().parse::<usize>().expect("Can't parse");
                    self.todo.remove(index_usize);
                };

                // // Handle Close Request
                // if ui.input(|i| i.viewport().close_requested()) {
                //     self.todo.save_file();
                // }
                self.todo.save_file(); // Save data
            });
        });
    }
}
