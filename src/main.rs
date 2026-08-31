use colored::Colorize;
mod caser;
mod reader;
use std::{env::args, path::PathBuf};

use crate::caser::{check_cases};

fn main() {
    let args: Vec<String> = args().collect();
    let args = &args[1..];
    let mut target_dir = "target";
    if !args.is_empty() {
        target_dir = &args[0];
    }

    let welcome_msg = format!(
        "
        Welcome to Cords, we're working on the following dir: {}",
        target_dir,
    )
    .green();

    let target_dir = PathBuf::from(target_dir);

    println!("{welcome_msg}");

    let dirs = reader::get_directories(&target_dir);
    let files = reader::get_files(&target_dir);

    let dirnames: Vec<_> = dirs.iter().map(|f|
        f.file_name().into_string().unwrap()
    ).collect();
    let dirnames = dirnames.iter().map(|f| f.as_str()).collect();

    let filenames: Vec<_> = files.iter().map(|f| f.file_name().into_string().unwrap()).collect();
    let filenames: Vec<_> = filenames.iter().map(|f| f.as_str()).collect();

    let dir_cases = check_cases(dirnames);
    let file_cases = check_cases(filenames);

    println!("\nThe following are dirs: ");
    for (d,c)   in &dir_cases {
        println!("{:?} => {}", c, d);
    }
    println!("\nThe following are files: ");

    for (f,c)   in &file_cases {
        println!("{:?} => {}", c, f);
    }

    // for d in &dirs {
    //     let target = d.file_name();
    //     let target = target.to_str().unwrap();
    //     let case = check_case(target);
    //     match case {
    //         Case::Kebab => {
    //             let print = format!("{}", target).green();
    //             println!("{print}");
    //         }
    //         Case::Snake => {
    //             let print = format!("{}", target).blue();
    //             println!("{print}");
    //         }
    //         Case::Camel => {
    //             let print = format!("{}", target).cyan();
    //             println!("{print}");
    //         }
    //         Case::Pascal => {
    //             let print = format!("{}", target).yellow();
    //             println!("{print}");
    //         }
    //         _ => {
    //             let print = format!("{}", target).red();
    //             println!("{print}");
    //         }
    //     }
    // }
    // println!("\nThe following are files: ");
    // for d in &files {
    //     let target = d.file_name();
    //     let target = target.to_str().unwrap();
    //     let case = check_case(target);
    //     match case {
    //         Case::Kebab => {
    //             let print = format!("{}", target).green();
    //             println!("{print}");
    //         }
    //         Case::Snake => {
    //             let print = format!("{}", target).blue();
    //             println!("{print}");
    //         }
    //         Case::Camel => {
    //             let print = format!("{}", target).cyan();
    //             println!("{print}");
    //         }
    //         Case::Pascal => {
    //             let print = format!("{}", target).yellow();
    //             println!("{print}");
    //         }
    //         _ => {
    //             let print = format!("{}", target).red();
    //             println!("{print}");
    //         }
    //     }
    // }
}

#[derive(Debug, PartialEq)]
pub enum Case {
    Kebab,
    Snake,
    Camel,
    Pascal,
    None,
}
