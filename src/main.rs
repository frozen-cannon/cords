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
        let is_kebab = caser::check_for_kebab_case(&d.path());
        println!("{:?} | {}", d.path(), is_kebab);
    }
    println!("The following are files: ");
    for d in &files {
        let is_kebab = caser::check_for_kebab_case(&d.path());
        println!("{:?} | {}", d.path(), is_kebab);
    }
}
