use colored::Colorize;
mod caser;
mod reader;
use std::{env::args, fs, path::PathBuf};

use crate::caser::check_cases;

fn main() {
    let args: Vec<String> = args().collect();
    let current_dir = &args[0];

    let args = &args[1..];
    // The default dir is the current dir
    let mut target_dir = ".";
    if !args.is_empty() {
        target_dir = &args[0];
    }
    let target_dir = PathBuf::from(target_dir);

    let welcome_msg = format!(
        "
        Welcome to Cords, we're working on the following dir: {:?}, current path is {}",
        target_dir, current_dir
    )
    .green();

    println!("{welcome_msg}");

    let dirs = reader::get_directories(&target_dir);
    let files = reader::get_files(&target_dir);

    let dirnames: Vec<_> = dirs
        .iter()
        .map(|f| f.file_name().into_string().unwrap())
        .collect();
    let dirnames: Vec<&str> = dirnames.iter().map(|f| f.as_str()).collect();

    let filenames: Vec<_> = files
        .iter()
        .map(|f| f.file_name().into_string().unwrap())
        .collect();
    let filenames: Vec<_> = filenames.iter().map(|f| f.as_str()).collect();

    let dir_cases = check_cases(&dirnames);
    let file_cases = check_cases(&filenames);

    println!("\nThe following are dirs: ");
    for (d, c) in &dir_cases {
        println!("{:?} => {}", c, d);
    }
    println!("\nThe following are files: ");

    for (f, c) in &file_cases {
        println!("{:?} => {}", c, f);
    }

    println!("Renaming directories...");
    let mut index = 0;
    for dir in &dirnames {
        println!("Renaming dir: {}", dir);
        let name = format!("directory{}", index);
        let _renamed = rename(*dir, &name);
        if _renamed {
            println!("Renamed :D");
        } else {
            println!("Not renamed :(")
        }
        index = index + 1;
    }
}

fn rename(target: &str, new_name: &str) -> bool {
    let renamed = fs::rename(target, new_name);
    match renamed {
        Ok(_) => true,
        Err(x) => {
            println!("Can not rename the file due to: {}", x.to_string());
            false
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Case {
    Kebab,
    Snake,
    Camel,
    Pascal,
    None,
}
