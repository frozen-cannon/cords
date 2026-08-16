use colored::Colorize;
mod caser;
mod reader;
use std::{env::args, path::PathBuf};

fn main() {
    let args: Vec<String> = args().collect();
    let args = &args[1..];
    let mut target_dir = "dummy";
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

    println!("The following are dirs: ");
    for d in &dirs {
        let target = d.file_name();
        let target = target.to_str().unwrap();
        if caser::check_for_kebab_case(target) {
            let print = format!("{:?}", d.file_name()).green();
            println!("{print}");
        } else if caser::check_for_snake_case(target) {
            let print = format!("{:?}", d.file_name()).blue();
            println!("{print}");
        } else if caser::check_for_pascal_case(target) {
            let print = format!("{:?}", d.file_name()).yellow();
            println!("{print}");
        } else if caser::check_for_camel_case(target) {
            let print = format!("{:?}", d.file_name()).cyan();
            println!("{print}");
        } else {
            let print = format!("{:?}", d.file_name()).red();
            println!("{print}");
        }
    }
    println!("The following are files: ");
    for d in &files {
        let target = d.file_name();
        let target = target.to_str().unwrap();
        if caser::check_for_kebab_case(&target) {
            let print = format!("{:?}", d.file_name()).green();
            println!("{print}");
        } else if caser::check_for_snake_case(target) {
            let print = format!("{:?}", d.file_name()).blue();
            println!("{print}");
        } else if caser::check_for_pascal_case(target) {
            let print = format!("{:?}", d.file_name()).yellow();
            println!("{print}");
        } else if caser::check_for_camel_case(target) {
            let print = format!("{:?}", d.file_name()).cyan();
            println!("{print}");
        } else {
            let print = format!("{:?}", d.file_name()).red();
            println!("{print}");
        }
    }
}
