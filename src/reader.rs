use std::{
    fs::{self, DirEntry},
    path::PathBuf,
};

pub fn get_directories(target_path: &PathBuf) -> Vec<DirEntry> {
    let entries = fs::read_dir(target_path).expect("Error reading dir");

    let dirs: Vec<DirEntry> = entries
        .into_iter()
        .map(|f| f.unwrap())
        .filter(|f| f.file_type().unwrap().is_dir())
        .collect();
    dirs
}

pub fn get_files(target_path: &PathBuf) -> Vec<DirEntry> {
    let entries = fs::read_dir(target_path).expect("Error reading dir");

    let files: Vec<DirEntry> = entries
        .into_iter()
        .map(|f| f.unwrap())
        .filter(|f| f.file_type().unwrap().is_file())
        .collect();
    files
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
}
