use regex::Regex;
use std::path::PathBuf;

pub fn check_for_kebab_case(target: &PathBuf) -> bool {
    let kebab_regex = Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*(\.[a-zA-Z0-9]+)*$").unwrap();
    kebab_regex.is_match(target.to_str().expect(""))
}

#[cfg(test)]
mod tests {
    use crate::caser::check_for_kebab_case;
    use std::path::PathBuf;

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
