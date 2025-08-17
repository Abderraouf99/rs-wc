use std::{fs, io::Read};

use clap::Parser;
use rs_wc::{Cli, FileMetrics};

fn process_file_content(args: &Cli, file_path: Option<String>, content: &String) -> FileMetrics {
    let mut file_metrics = FileMetrics::new();
    file_metrics.file_name = file_path;

    if !args.has_arguments() || args.show_number_of_bytes {
        file_metrics.count_bytes(&content);
    }
    if !args.has_arguments() || args.show_number_of_lines {
        file_metrics.count_lines(&content);
    }
    if !args.has_arguments() || args.show_number_of_words {
        file_metrics.count_words(&content);
    }
    if !args.has_arguments() || args.show_number_of_characters {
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
