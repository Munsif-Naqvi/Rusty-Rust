use std::fs;
use std::collections::HashMap;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::Duration;
use std::thread;

pub fn take_input(message: &str) -> (PathBuf, Vec<String>, Vec<String>) {
    let mut input = String::new();
    println!("{}", message);
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let mut ignore_folders = Vec::new();
    println!("Do you want to ignore any folders? (y/n)");
    let mut ignore_choice = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut ignore_choice)
        .expect("Failed to read line");

    if ignore_choice.trim().to_lowercase() != "y" && ignore_choice.trim().to_lowercase() != "n" {
        eprintln!("Invalid choice. Please enter 'y' or 'n'.");
        std::process::exit(1);
    }

    if ignore_choice.trim().to_lowercase() == "y" {
        println!("Enter the names of the folders to ignore, separated by commas:");
        let mut ignore_input = String::new();
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut ignore_input)
            .expect("Failed to read line");

        ignore_folders = ignore_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }

    let mut include_folders = Vec::new();
    println!("Do you want to scan only specific folders? (y/n)");
    let mut include_choice = String::new();
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut include_choice)
        .expect("Failed to read line");

    if include_choice.trim().to_lowercase() != "y" && include_choice.trim().to_lowercase() != "n" {
        eprintln!("Invalid choice. Please enter 'y' or 'n'.");
        std::process::exit(1);
    }

    if include_choice.trim().to_lowercase() == "y" {
        let mut include_input = String::new();
        println!("Enter the names of the folders to include, separated by commas:");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut include_input)
            .expect("Failed to read line");

        include_folders = include_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }

    let path = input.trim().to_string();
    (std::path::PathBuf::from(path), ignore_folders, include_folders)
}

pub fn scan_while_loading(
    folder_path: PathBuf,
    ignore_folders: Vec<String>,
    include_folders: Vec<String>,
) -> io::Result<(HashMap<String, usize>, usize)> {
    let handle = thread::spawn(move || parse(folder_path, &ignore_folders, &include_folders));

    let spinner = ['|', '/', '-', '\\'];
    let mut i = 0;
    while !handle.is_finished() {
        print!("\rScanning project... {}", spinner[i]);
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(200));
        i = (i + 1) % spinner.len();
    }
    println!();

    handle.join().unwrap()
}

pub fn parse(
    folder_path: PathBuf,
    ignore_folders: &Vec<String>,
    include_folders: &Vec<String>,
) -> io::Result<(HashMap<String, usize>, usize)> 
{
    let path = folder_path;
    if path.as_os_str().is_empty() || !path.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "Folder not found"));
    }

    let mut files_found = HashMap::new();
    let mut count = 0;

    for file in fs::read_dir(path)? {
        let file = file?;
        let path = file.path();
        if path.is_file() {
            if !include_folders.is_empty() {
                continue;
            }

            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("No Extension");

            *files_found.entry(ext.to_string()).or_insert(0) += 1;
            count += 1;
        } 
        else if path.is_dir() 
        {
            let subfolder_path = path;
            let folder_name = subfolder_path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned();

            if ignore_folders.contains(&folder_name) {
                continue;
            }

            if !include_folders.is_empty() && !include_folders.contains(&folder_name) {
                continue;
            }

            let (subfolder_files, subfolder_count) =
                parse(subfolder_path, ignore_folders, &Vec::new())?;
            for (ext, sub_count) in subfolder_files {
                *files_found.entry(ext).or_insert(0) += sub_count;
            }
            count += subfolder_count;
        }
    }
    Ok((files_found, count))
}


pub fn display_results(files_found: &HashMap<String, usize>, count: usize) 
{    
    if files_found.is_empty() 
    {
        println!("No files found.");
        return;
    }

    println!("\nFile Type\tCount");
    println!("---------------------");

    let mut files_found: Vec<_> = files_found.into_iter().collect();
    files_found.sort_by(|a, b| a.0.cmp(&b.0));
        
        for (key, value) in files_found 
        {
            println!("File .{}: {}", key, value);
        }
        println!("Total files found: {}", count);
}