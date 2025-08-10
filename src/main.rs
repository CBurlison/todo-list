use std::fs::File;
use std::{io, process::exit};
use std::io::{Read, Write};
use clap::{value_parser, ArgAction, Command};
use shlex::split;
use serde::{Deserialize, Serialize};
use serde_json;

extern crate shlex;

fn main() {
    println!("Welcome ToDo! ");

    let active_save_file = "ActiveSave.txt";

    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    let mut todo_list: Vec<ToDoItem> = vec![];
    let mut cur_id: i64 = 0;
    let mut cur_save: String = String::new();
    
    
    match File::open(active_save_file) {
        Ok(mut f) => {
            let mut buffer = vec![];

            // read up to 10 bytes
            _ = f.read_to_end(&mut buffer);

            cur_save = String::from_utf8(buffer).unwrap();
            println!("Active save file: {}", cur_save);
            
            match File::open(&cur_save) {
                Ok(mut sf) => {
                    load_saved_list(&mut stdout, &mut todo_list, &mut cur_id, &mut sf);
                }
                Err(_) => {
                    _ = stdout.write(format!("{} is not a valid file!\n", &cur_save).as_bytes());
                }
            }
        }
        Err(_) => {
            cur_save = "Save.json".to_string();
        }
    }

    print_help(&mut stdout);
    
    //_= get_command().get_matches_from(["a", "-h"]);

    loop {
        _= stdout.write("$ ".as_bytes());
        stdout.flush().unwrap();

        let test_args = get_user_input(&stdin);

        match get_command().try_get_matches_from(test_args) {
            Ok(matches) => {
                if matches.get_one::<bool>("e").unwrap().clone() {
                    exit(0);
                } else if matches.contains_id("a") {
                    add_todo_item(&mut stdout, &mut todo_list, &mut cur_id, &matches);
                } else if matches.contains_id("r") {
                    remove_todo_item(&mut todo_list, &matches);
                } else if matches.get_one::<bool>("p").unwrap().clone() {
                    list_todo_items(&mut stdout, &todo_list);
                } else if matches.contains_id("s") {
                    save_list(active_save_file, &todo_list, cur_id, &mut cur_save, matches);
                } else if matches.contains_id("l") {
                    command_load_saved_list(active_save_file, &mut stdout, &mut todo_list, &mut cur_id, &mut cur_save, matches);
                }
            }
            Err(e) => {
                // Don’t exit on help/version; print and continue the REPL
                let _ = e.print();
                _ = stdout.write("\n".as_bytes());
                let _ = stdout.flush();
                continue;
            }
        }
    }
}

fn command_load_saved_list(active_save_file: &'static str, stdout: &mut io::StdoutLock<'static>, todo_list: &mut Vec<ToDoItem>, cur_id: &mut i64, cur_save: &mut String, matches: clap::ArgMatches) {
    let val = matches.get_one::<String>("l").unwrap();
                    
    match File::open(&val) {
        Ok(mut sf) => {
            *cur_save = val.clone();
        
            let mut file = File::create(active_save_file).unwrap();
            _= file.write_all(&cur_save.as_bytes());

            load_saved_list(stdout, todo_list, cur_id, &mut sf);
        }
        Err(_) => {
            _ = stdout.write(format!("{} is not a valid file!\n", val).as_bytes());
        }
    }
}

fn save_list(active_save_file: &'static str, todo_list: &Vec<ToDoItem>, cur_id: i64, cur_save: &mut String, matches: clap::ArgMatches) {
    let val = matches.get_one::<String>("s");

    if val != None {
        *cur_save = val.unwrap().clone();

        let mut file = File::create(active_save_file).unwrap();
        _= file.write_all(&cur_save.as_bytes());
    }

    let save_data = SaveData{
        max_id: cur_id,
        list: clone_todo(todo_list)
    };

    let data = serde_json::to_string(&save_data).unwrap();
    let mut file = File::create(&*cur_save).unwrap();
    _= file.write_all(data.as_bytes());
}

fn load_saved_list(stdout: &mut io::StdoutLock<'static>, todo_list: &mut Vec<ToDoItem>, cur_id: &mut i64, save_file: &mut File) {
    let mut sf_buffer = vec![];

    // read up to 10 bytes
    _ = save_file.read_to_end(&mut sf_buffer);

    let save_str = String::from_utf8(sf_buffer).unwrap();
    let data: SaveData = serde_json::from_str(&save_str).unwrap();
    
    *todo_list = data.list;
    *cur_id = data.max_id;

    list_todo_items(stdout, &todo_list);
}

fn list_todo_items(stdout: &mut io::StdoutLock<'static>, todo_list: &Vec<ToDoItem>) {
    _= stdout.write("ToDo List:\n".as_bytes());

    for i in 0..todo_list.len() {
        let val = &todo_list[i];
        _= stdout.write(format!("{} - {}\n", val.id, val.value).as_bytes());
    }

    _= stdout.write("\n".as_bytes());
}

fn remove_todo_item(todo_list: &mut Vec<ToDoItem>, matches: &clap::ArgMatches) {
    let val = matches.get_one::<i64>("r").unwrap();

    if let Some(index) = todo_list.iter().position(|value| &value.id == val) {
        _= todo_list.swap_remove(index);
    }
}

fn add_todo_item(stdout: &mut io::StdoutLock<'static>, todo_list: &mut Vec<ToDoItem>, cur_id: &mut i64, matches: &clap::ArgMatches) {
    let val = matches.get_one::<String>("a").unwrap();
    let new_item = ToDoItem { id: *cur_id, value: val.clone() };

    _= stdout.write(format!("Added item: {} - {}\n", cur_id, &val).as_bytes());

    *cur_id = *cur_id + 1;
    todo_list.push(new_item);
}

fn get_user_input(stdin: &io::Stdin) -> Vec<String> {
    let mut user_input = String::new();
    stdin.read_line(&mut user_input).expect("Something went wrong.");

    // clap requires an initial command as if it were an actual command line arg.
    // We dont care about that so we put a dummy up front.
    user_input = format!("{} {}", "todo", user_input);

    let test_args = split(user_input.trim()).unwrap();
    test_args
}

fn clone_todo(todo_list: &Vec<ToDoItem>) -> Vec<ToDoItem> {
    let mut new_vec: Vec<ToDoItem> = Vec::new();

    for i in 0..todo_list.len() {
        new_vec.push(todo_list[i].clone());
    }

    new_vec
}

fn print_help(stdout: &mut io::StdoutLock<'static>) {
    match get_command().try_get_matches_from(["todo", "-h"]) {
        Ok(_) => {}
        Err(e) => {
            // Don’t exit on help/version; print and continue the REPL
            let _ = e.print();
            _ = stdout.write("\n".as_bytes());
            let _ = stdout.flush();
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
struct ToDoItem {
    id: i64,
    value: String
}

#[derive(Serialize, Deserialize)]
struct SaveData {
    max_id: i64,
    list: Vec<ToDoItem>
}

fn get_command() -> Command {
    Command::new("todo")
        .arg(
            clap::Arg::new("e")
                .short('e')
                .long("exit")
                .help("Exit application")
                .action(ArgAction::SetTrue)
                .required(false)
        )
        .arg(
            clap::Arg::new("p")
                .short('p')
                .long("print")
                .help("Print the list of tasks")
                .action(ArgAction::SetTrue)
                .required(false)
        )
        .arg(
            clap::Arg::new("s")
                .short('s')
                .long("save")
                .help("Save the list to file")
                .value_parser(value_parser!(String))
                .required(false)
        )
        .arg(
            clap::Arg::new("l")
                .short('l')
                .long("load")
                .help("Load a list of tasks from a file")
                .value_parser(value_parser!(String))
                .required(false)
        )
        .arg(
            clap::Arg::new("a")
                .short('a')
                .long("add")
                .help("Adds a task to the list")
                .value_parser(value_parser!(String))
                .required(false)
        )
        .arg(
            clap::Arg::new("r")
                .short('r')
                .long("remove")
                .help("Removes a task from the list")
                .value_parser(value_parser!(i64))
                .required(false)
        )
}