# RS-WC

An implementation of Unix `wc` command line tool in Rust.

`rs-wc` utility display the number of lines, words and bytes contained in each input file, or the standard input `std:in` to the standard output `std:out`

A line is defined a string of characters delimited by a new line character `\n`.
A word, defined a string of characters delimited by white space characters.

## Usage

```bash
❯ ./target/release/rs-wc --help
Command line tool to count the number of bytes, words and lines

Usage: rs-wc [OPTIONS] [FILE_PATHS]...

Arguments:
  [FILE_PATHS]...


Options:
  -c
          The number of bytes in each input file is written to the standard output.  This will cancel out any prior u
sage of the -m option.

  -l
          The number of lines in each input file is written to the standard output.

  -m
          The number of characters in each input file is written to the standard output.
          If the current locale does not support multibyte characters, this is equivalent to the -c option.
          This will cancel out any prior usage of the -c option.

  -w
          The number of words in each input file is written to the standard output.

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version

```

## Build

Run the following command

```bash
cargo build --release
```

## Example

### The number of words in a file

```bash
❯ ./target/release/rs-wc -w test.txt
58164 test.txt
```

### The number of lines in a file

```bash
❯ ./target/release/rs-wc -l test.txt
7145 test.txt
```

### The number of bytes in a file

```bash
❯ ./target/release/rs-wc -c test.txt
342190 test.txt
```

### The number of characters in a file

```bash
❯ ./target/release/rs-wc -m test.txt
339292 test.txt
```
