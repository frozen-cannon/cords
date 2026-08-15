use colored::Colorize;
use regex::Regex;
// use regex::Regex;
// use serde::Deserialize;
use std::{
    env::args,
    fs::{self, DirEntry},
    path::PathBuf,
};

fn main() {
    let args: Vec<String> = args().collect();
    // let current_dir = &args[0];
    let args = &args[1..];
    let mut target_dir = "temp";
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

    let dirs = get_directories(&target_dir);
    let files = get_files(&target_dir);

    println!("The following are dirs: ");
    for d in &dirs {
        let is_kebab = check_for_kebab_case(&d.path());
        println!("{:?} | {}", d.path(), is_kebab);
    }
    println!("The following are files: ");
    for d in &files {
        let is_kebab = check_for_kebab_case(&d.path());
        println!("{:?} | {}", d.path(), is_kebab);
    }
}

fn get_directories(target_path: &PathBuf) -> Vec<DirEntry> {
    let entries = fs::read_dir(target_path).expect("Error reading dir");

    let dirs: Vec<DirEntry> = entries
        .into_iter()
        .map(|f| f.unwrap())
        .filter(|f| f.file_type().unwrap().is_dir())
        .collect();
    dirs
}

fn get_files(target_path: &PathBuf) -> Vec<DirEntry> {
    let entries = fs::read_dir(target_path).expect("Error reading dir");

    let files: Vec<DirEntry> = entries
        .into_iter()
        .map(|f| f.unwrap())
        .filter(|f| f.file_type().unwrap().is_file())
        .collect();
    files
}

fn check_for_kebab_case(target: &PathBuf) -> bool {
    let kebab_regex = Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*(\.[a-zA-Z0-9]+)*$").unwrap();
    kebab_regex.is_match(target.to_str().expect(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs::File, path::PathBuf};

    fn getter_dirnames() -> Vec<&'static str> {
        let dummy_dirs = vec![
            "dummy-dir",
            "dummy_dir",
            "dummy_ directory",
            "dummy dir",
            "dummYd🥶ir",
            "dummdir",
        ];
        dummy_dirs
    }
    fn getter_filenames() -> Vec<&'static str> {
        let dummy_files = vec![
            "dummy-file.txt",
            "dummyfile..c",
            "dummyFile.jpg",
            "dummy_file.bak",
            "dummy. file",
            "dummyfile01.file.",
            "Dummy-file.mp3",
            "DummyFile.exe",
        ];
        dummy_files
    }
    fn create_temporal_files_and_dirs(path: &PathBuf) {
        let dummy_dirs = getter_dirnames();
        let dummy_files = getter_filenames();

        for dir_name in dummy_dirs {
            let dir_path = &path.join(dir_name);
            let _ = fs::create_dir_all(dir_path).expect("Failed to create directory");
        }
        for dummy in &dummy_files {
            let file_path = &path.join(dummy);
            let _ = File::create(file_path);
        }
    }

    #[test]
    fn test_directory_getter() {
        let working_dir = PathBuf::from("temp");
        create_temporal_files_and_dirs(&working_dir);

        let actual_directories: Vec<PathBuf> = getter_dirnames()
            .iter()
            .map(|f| working_dir.join(f))
            .collect();

        let actual_files: Vec<PathBuf> = getter_filenames()
            .iter()
            .map(|f| working_dir.join(f))
            .collect();

        let gotten_dirs: Vec<PathBuf> = get_directories(&working_dir.to_path_buf())
            .iter()
            .map(|f| f.path())
            .collect();

        // Test the dirs
        assert_eq!(actual_directories, gotten_dirs);
        for un_expected in &actual_files {
            let present = gotten_dirs.contains(&un_expected);
            assert!(!present);
        }

        let _ = fs::remove_dir_all(working_dir);
    }

    #[test]
    fn test_files_getter() {
        let working_dir = PathBuf::from("temp");
        create_temporal_files_and_dirs(&working_dir);
        let directories: Vec<PathBuf> = getter_dirnames()
            .iter()
            .map(|f| working_dir.join(f))
            .collect();

        let files: Vec<PathBuf> = getter_filenames()
            .iter()
            .map(|f| working_dir.join(f))
            .collect();

        let gotten_files: Vec<PathBuf> = get_files(&working_dir).iter().map(|f| f.path()).collect();

        assert_eq!(&gotten_files, &files);
        for un_expected in &directories {
            let present = gotten_files.contains(&un_expected);
            assert!(!present);
        }

        let _ = fs::remove_dir_all(working_dir);
    }

    fn dummy_names() -> Vec<&'static str> {
        let names = vec![
            // --- Standard Naming Conventions ---
            "snake_case_file.txt",
            "kebab-case-file.txt",
            "camelCaseFile.txt",
            "PascalCaseFile.txt",
            "UPPERCASE_FILE.TXT",
            "lowercasefile.txt",
            "lowercasefile",
            // --- Mixed / Hybrid Cases & Delimiters ---
            "camelCase_with_snake.txt",
            "kebab-with_snake-mix.txt",
            "Pascal_Case_With_Underscores.txt",
            "mixedCASE_Words.txt",
            "Numbers123InCamelCase.txt",
            "number-123-in-kebab.txt",
            "number_123_in_snake.txt",
            // --- Spaces & Trailing Whitespace ---
            "file with spaces.txt",
            " leading_space.txt",
            "trailing_space.txt ",
            "  multiple   spaces  .txt",
            "draft _v2.txt",
            "download 1.zip",
            // --- Special / Control Characters & Escapes ---
            "file\nwith\nnewlines.txt",
            "file\twith\ttabs.txt",
            "file\r\nwith\rwindows_newlines.txt",
            "file_with_null\0_byte.txt",
            "file_with_quote\"s.txt",
            "file's_single_quote.txt",
            // --- Dotfiles, Hidden Files & Multi-Extensions ---
            ".config",
            ".gitignore",
            ".env.local",
            "...hidden_file",
            ".hidden_folder/file.txt",
            "config.bak",
            "draft_v3.a.txt",
            "weird..double..dots.txt",
            "trailing_dot.",
            "file_with_no_extension",
            "archive.tar.gz",
            // --- Versioning & Sequential Patterns ---
            "draft_v1.txt",
            "final_final_v2.docx",
            "backup_2023_01.zip",
            "backup_2023.zip",
            "photo (1).jpg",
            "photo_001.jpg",
            "music_001.mp3",
            "song_001.mp3",
            "untitled (2).docx",
            "IMG_20230615_143022.jpg",
            "Video_001.mp4",
            "viDeo_002.mp4",
            // --- Path Separators & Symbols ---
            "folder/subfolder/file.txt",
            "C:\\Users\\admin\\file.txt",
            "file_with_symbol_#1.txt",
            "price_$100_final.pdf",
            "100%_working_file.bin",
            "user@domain_data.json",
            "tag_[v1.0.0].zip",
            "math_1+2=3.txt",
            // --- Unicode, Emojis & Internationalization ---
            "file_with_unicode_émojis_🎉.txt",
            "файл.txt",
            "ファイル.txt",
            "超⽂件.txt",
            "ñandú_über_straße.txt",
            // --- Extreme Edge Cases ---
            "asdfkjhasdfkjasd.txt",
            "private_notes.txt",
            "random_letters_asdfjkl.txt",
            "style.css",
            "todo.txt",
            "presentation.pptx",
            "file_with_very_long_name_that_goes_on_and_on_and_on_and_on_and_on.txt",
        ];
        names
    }

    #[test]
    fn test_for_kebab() {
        let examples = dummy_names();
        let kebab_tested: Vec<&str> = examples
            .iter()
            .map(|f| f.to_owned())
            .filter(|f| check_for_kebab_case(&PathBuf::from(&f)))
            .collect();

        let expected = vec![
            "kebab-case-file.txt",
            "lowercasefile.txt",
            "lowercasefile",
            "number-123-in-kebab.txt",
            "config.bak",
            "archive.tar.gz",
            "asdfkjhasdfkjasd.txt",
            "style.css",
            "todo.txt",
            "presentation.pptx",
        ];
        assert_eq!(kebab_tested, expected)
    }
}
