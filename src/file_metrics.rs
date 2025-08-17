use std::{fmt::Display, str::Chars};

pub struct FileMetrics {
    pub file_name: Option<String>,
    pub byte_count: Option<usize>,
    pub line_count: Option<usize>,
    pub word_count: Option<usize>,
    pub char_count: Option<usize>,
}
impl FileMetrics {
    pub fn new() -> FileMetrics {
        FileMetrics {
            file_name: None,
            byte_count: None,
            line_count: None,
            word_count: None,
            char_count: None,
        }
    }

    pub fn count_bytes(&mut self, input: &String) {
        self.byte_count = Some(input.len());
    }

    fn peek_next(&self, iter: &Chars<'_>) -> Option<char> {
        return iter.clone().next();
    }

    pub fn count_lines(&mut self, input: &String) {
        let mut lines = 0;
        let mut char_itr = input.chars();
        while let Some(c) = char_itr.next() {
            if c == '\n' && self.peek_next(&char_itr) != Some('\n') {
                lines += 1;
            }
        }
        self.line_count = Some(lines);
    }

    pub fn count_words(&mut self, input: &String) {
        let word_count = input
            .split(char::is_whitespace)
            .into_iter()
            .map(|w| {
                if w.trim().len() == 0 {
                    return 0;
                }
                return 1;
            })
            .sum();
        self.word_count = Some(word_count);
    }

    pub fn count_chars(&mut self, input: &String) {
        let chars = input.chars().collect::<Vec<char>>();
        self.char_count = Some(chars.len());
    }
}
impl Display for FileMetrics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut template = String::new();
        for member in &vec![
            self.byte_count,
            self.line_count,
            self.word_count,
            self.char_count,
        ] {
            if let Some(value) = member {
                template.push_str(&format!("{} ", &value));
            }
        }
        if let Some(name) = &self.file_name {
            template.push_str(&format!("{}", name));
        }

        write!(f, "{}", template)
    }
}
