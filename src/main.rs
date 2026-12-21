use clap::{Arg, Command, value_parser};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

// Create a new file
fn create_file(path: &Path) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;

    writeln!(file, "This is a simple file created with Rust!")
}

// Reusable CLI argument builder
fn file_arg(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name)
        .long(name)
        .help(help)
        .value_name("FILE")
        .value_parser(value_parser!(PathBuf))
}

fn main() -> io::Result<()> {
    let matches = Command::new("file-cli")
        .version("1.0")
        .about("Create, read or delete files")
        .arg_required_else_help(true)
        .arg(file_arg("create", "Create a new file"))
        .arg(file_arg("read", "Read a UTF-8 text file"))
        .arg(file_arg("delete", "Delete a file"))
        .get_matches();

    // Create operation
    if let Some(path) = matches.get_one::<PathBuf>("create") {
        create_file(path)?;
        println!("Created {}", path.display());
    }

    // Read operation
    if let Some(path) = matches.get_one::<PathBuf>("read") {
        let content = fs::read_to_string(path)?;
        print!("{content}");
    }

    // Delete operation
    if let Some(path) = matches.get_one::<PathBuf>("delete") {
        fs::remove_file(path)?;
        println!("Deleted {}", path.display());
    }

    Ok(())
}