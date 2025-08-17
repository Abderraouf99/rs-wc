use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    version,
    about,
    long_about = "Command line tool to count the number of bytes, words and lines"
)]
pub struct Cli {
    #[arg(
        short = 'c',
        default_value_t = false,
        required = false,
        help = "The number of bytes in each input file is written to the standard output.  This will cancel out any prior usage of the -m option."
    )]
    pub show_number_of_bytes: bool,

    #[arg(
        short = 'l',
        required = false,
        default_value_t = false,
        help = "The number of lines in each input file is written to the standard output."
    )]
    pub show_number_of_lines: bool,

    #[arg(
        short = 'm',
        required = false,
        default_value_t = false,
        help = "The number of characters in each input file is written to the standard output.\nIf the current locale does not support multibyte characters, this is equivalent to the -c option.\nThis will cancel out any prior usage of the -c option."
    )]
    pub show_number_of_characters: bool,

    #[arg(
        short = 'w',
        required = false,
        default_value_t = false,
        help = "The number of words in each input file is written to the standard output."
    )]
    pub show_number_of_words: bool,

    pub file_paths: Vec<String>,
}

impl Cli {
    pub fn has_arguments(&self) -> bool {
        return self.show_number_of_bytes
            || self.show_number_of_lines
            || self.show_number_of_characters
            || self.show_number_of_words;
    }
}
