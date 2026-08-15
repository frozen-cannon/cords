use std::{
    env::args,
    fs::{self, DirEntry},
};

use regex::Regex;

fn main() {
    let args: Vec<String> = args().collect();
    // let current_dir = &args[0];
    let args = &args[1..];

    let entries = fs::read_dir(&args[0])
        .expect("Error reading dir")
        .map(|f| f.expect(""));

    let mut files = vec![];
    let mut dirs = vec![];
    let mut other = vec![];

    for entry in entries {
        if entry.metadata().unwrap().is_file() {
            files.push(entry);
        } else if entry.metadata().unwrap().is_dir() {
            dirs.push(entry);
        } else {
            other.push(entry);
        }
    }

    println!("All files:");
    for ent in files {
        let current_convention = check_for_existing_convention(&ent);
        println!("{:?} = {:?}", ent, current_convention)
    }
    // println!("All directories:");
    // for ent in dirs {
    //     println!("{:?}", ent)
    // }
    // println!("All other:");
    // for ent in other {
    //     println!("{:?}", ent)
    // }
}

fn check_for_existing_convention(entry: &DirEntry) -> Case {
    let kebab = Regex::new(r"^_?[a-z0-9]+(?:-+[a-z0-9]+)*$").unwrap();
    let binding = entry.file_name();
    // let extension = entry.path().extension().unwrap().len();
    let mut extension_length = 0;
    if !entry.path().extension().unwrap().is_empty() {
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

#[derive(Debug)]
enum Case {
    // Camel,
    Kebab,
    // Pascal,
    // Snake,
    Unknown,
}
