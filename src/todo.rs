use csv::ReaderBuilder;
use serde::Deserialize;
use std::{fs};


#[derive(Debug, Deserialize)]
pub struct List {
    pub index: usize,
    pub name: String,
    pub context: String,
    pub check: bool,
}

#[allow(dead_code)]
impl List {
    fn new(index: usize, name: String, context: String, check: bool) -> Self {
        List {
            index,
            name,
            context,
            check,
        }
    }
}

pub struct Todo {
    pub items: Vec<List>,
}

#[allow(dead_code)]
impl Todo {
    const SAVE_FILE: &str = "To-do List.csv";

    pub fn new() -> Self {
        Todo { items: Vec::new() }
    }

    pub fn add(&mut self, item: List) {
        // push new List to vector items
        self.items.push(item);
    }

    pub fn done(&mut self, index: usize) {
        // loop for all items
        // and then if item.index == index
        // turn in to true
        for item in &mut self.items {
            if item.index == index {
                item.check = true;
                return;
            }
        }
        println!("Not Found can't done {}, In List", index);
    }

    pub fn remove(&mut self, index: usize) {
        if index >= 1 && index <= self.items.len() {
            // remove index
            self.items.remove(index - 1);

            // move index to same index + 1
            for i in 1..self.items.len() + 1 {
                self.items[i - 1].index = i;
            }
        } else {
            println!("Not found can't remove {}, In List", index);
        }
    }

    // Print Only name no context
    pub fn print_name_list(&self) {
        println!("\t Todo-List");
        for item in &self.items {
            let status = if item.check { "✓" } else { "✗" };
            println!("[{}], {} - {}", status, item.index, item.name);
        }
        println!("-------------------------------");
    }
    // Print all name and context
    pub fn print_context_list(&self) {
        println!("\t Todo-List");
        for item in &self.items {
            let status: &str = if item.check { "✓" } else { "✗" };
            println!(
                "[{}], {} - {}\n\t {}",
                status, item.index, item.name, item.context
            );
        }
        println!("-------------------------------");
    }

    // Create new list with
    pub fn new_list(&self, name: String, context: String) -> List {
        // get new index for create
        let index: usize = self.get_index();
        List {
            index,
            name,
            context,
            check: false, // Set default to false
        }
    }

    pub fn save_file(&self) {
        let mut context: String = String::new();
        for item in &self.items {
            let line = format!(
                "{}|{}|{}|{}\n",
                item.index, item.name, item.context, item.check
            );
            context.push_str(&line);
        }
        fs::write(Self::SAVE_FILE, context).expect("Can't write msg");
    }

    pub fn load_file(&mut self) {
        let mut rdr = ReaderBuilder::new()
            .delimiter(b'|')
            .has_headers(false) // your data has no header row
            .from_path("To-do List.csv")
            .unwrap();

        for result in rdr.deserialize() {
            let row: List = result.unwrap();
            self.add(row);
        }
    }

    // o -> 1
    // 1 -> 2
    fn get_index(&self) -> usize {
        self.items.len() + 1
    }
}
