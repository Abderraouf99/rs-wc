use clap::Parser;
use std::{fmt::Display, fs, io::Read};

#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
struct Cli {
    #[arg(
        short = 'c',
        default_value_t = false,
        required = false,
        help = "The number of bytes in each input file is written to the standard output.  This will cancel out any prior usage of the -m option."
    )]
    show_number_of_bytes: bool,

    #[arg(
        short = 'l',
        required = false,
        default_value_t = false,
        help = "The number of lines in each input file is written to the standard output."
    )]
    show_number_of_lines: bool,

    #[arg(
        short = 'm',
        required = false,
        default_value_t = false,
        help = "The number of characters in each input file is written to the standard output.  If the current locale
             does not support multibyte characters, this is equivalent to the -c option.  This will cancel out any
             prior usage of the -c option."
    )]
    show_number_of_characters: bool,

    #[arg(
        short = 'w',
        required = false,
        default_value_t = false,
        help = "The number of words in each input file is written to the standard output."
    )]
    show_number_of_words: bool,

    file_paths: Vec<String>,
}

struct FileMetrics {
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
    pub fn is_empty(&self) -> bool {
        // If any is none, we return True, else return false
        let all_none = vec![
            self.byte_count,
            self.line_count,
            self.word_count,
            self.char_count,
        ]
        .into_iter()
        .map(|value_or_none| value_or_none.is_none())
        .reduce(|acc, c| acc && c);

        if let Some(is_empty) = all_none {
            return is_empty;
        }
        return false;
    }

    pub fn count_bytes(&mut self, input: &String) {
        self.byte_count = Some(input.len());
    }

    fn count_lines(&mut self, input: &String) {
        let lines: Vec<&str> = input.split('\n').collect();

        self.line_count = Some(lines.len() - 1);
    }

    fn count_words(&mut self, input: &String) {
        let word_count = input
            .replace('\n', " ")
            .replace('\t', " ")
            .replace('\r', " ")
            .split(" ")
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

    fn count_chars(&mut self, input: &String) {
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

fn process_file_content(args: &Cli, file_path: Option<String>, content: &String) -> FileMetrics {
    let mut file_metrics = FileMetrics::new();
    file_metrics.file_name = file_path;

    if args.show_number_of_bytes {
        file_metrics.count_bytes(&content);
    }
    if args.show_number_of_lines {
        file_metrics.count_lines(&content);
    }
    if args.show_number_of_words {
        file_metrics.count_words(&content);
    }
    if args.show_number_of_characters {
        file_metrics.count_chars(&content);
    }

    // By default, if no argument is passed, compute all
    if file_metrics.is_empty() {
        file_metrics.count_bytes(&content);
        file_metrics.count_lines(&content);
        file_metrics.count_words(&content);
        file_metrics.count_chars(&content);
    }

    file_metrics
}

fn main() -> Result<(), String> {
    let args = Cli::parse();

    let mut file_metrics: Vec<FileMetrics> = Vec::new();

    if args.file_paths.len() == 0 {
        let mut stdin = std::io::stdin();
        let mut std_in_content = String::new();
        stdin
            .read_to_string(&mut std_in_content)
            .expect("Failed to read from std::in");
        file_metrics.push(process_file_content(&args, None, &std_in_content));
    };

    for file_name in &args.file_paths {
        let file_content = fs::read_to_string(&file_name).expect("Unable to open file.");
        file_metrics.push(process_file_content(
            &args,
            Some(file_name.clone()),
            &file_content,
        ));
    }

    for file_metric in &file_metrics {
        println!("{:}", file_metric);
    }

    Ok(())
}
