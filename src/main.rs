use colored::Colorize;
use regex::Regex;
use std::{
    env::args,
    fs::{self, DirEntry},
};

fn main() {
    let args: Vec<String> = args().collect();
    // let current_dir = &args[0];
    let args = &args[1..];

    let target_dir = &args[0];
    println!("{target_dir}");

    let entries = fs::read_dir(target_dir)
        .expect("Error reading dir")
        .map(|f| f.expect(""));

    let desired_case = Case::Kebab;

    let mut files = vec![];
    let mut dirs = vec![];
    let mut other = vec![];

    for entry in entries {
        if entry.metadata().unwrap().is_file() {
            let current_convention = check_for_existing_convention(&entry);
            files.push((entry, current_convention));
        } else if entry.metadata().unwrap().is_dir() {
            let current_convention = check_for_existing_convention(&entry);
            dirs.push((entry, current_convention));
        } else {
            let current_convention = check_for_existing_convention(&entry);
            other.push((entry, current_convention));
        }
    }

    for (i, c) in dirs {
        let item_name = i.file_name();
        let colored_item_name = item_name.to_str().unwrap();
        if c == desired_case {
            println!("{}", colored_item_name.green())
        } else {
            println!("{}", colored_item_name.red())
        }
    }
    for (i, c) in files {
        let item_name = i.file_name();

        let colored_item_name = item_name.to_str().unwrap();
        if c == desired_case {
            println!("{}", colored_item_name.green())
        } else {
            println!("{}", colored_item_name.red())
        }
    }
}

fn check_for_existing_convention(entry: &DirEntry) -> Case {
    let kebab = Regex::new(r"^_?[a-z0-9]+(?:-+[a-z0-9]+)*$").unwrap();
    let binding = entry.file_name();
    let mut extension_length = 0;
    if !entry.metadata().unwrap().is_dir() && entry.path().extension().unwrap_or_default().len() > 0
    {
        extension_length = entry.path().extension().unwrap().len() + 1
    }

    let filename = &binding.to_str().expect("")[0..binding.len() - extension_length];

    if kebab.is_match(filename) {
        Case::Kebab
    } else {
        Case::Unknown
    }

    // println!("Filename: {:?}", &binding);
    // println!("Extension length: {:?}", &extension_length);
    // println!("Actual filename: {:?}", &filename);

    // match convention {
    //     Case::Kebab => {
    //         // Check if the entry matches the convention
    //         kebab.is_match(filename)
    //     }
    //     _ => false,
    // }
}

#[derive(Debug, PartialEq)]
enum Case {
    // Camel,
    Kebab,
    // Pascal,
    // Snake,
    Unknown,
}
