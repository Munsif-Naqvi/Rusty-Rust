use std::fs;
use std::collections::HashMap;
use std::io::{self, Write};
use std::path::PathBuf;
use std::path::Path;
use std::time::Duration;
use std::thread;

pub fn take_input(message: &str) -> PathBuf
{

    let mut input = String::new();
    println!("{}", message);
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let path = input.trim().to_string();
    std::path::PathBuf::from(path)
}

pub fn scan_while_loading(folder_path: PathBuf) -> io::Result<(HashMap<String, usize>, usize)>
{
    let handle = thread::spawn(move || parse(folder_path));

    let spinner = ['|', '/', '-', '\\'];
    let mut i = 0;
    while !handle.is_finished() {
        print!("\rScanning folder... {}", spinner[i]);
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(200));
        i = (i + 1) % spinner.len();
    }

    handle.join().unwrap()
}

pub fn parse (folder_path: PathBuf) -> io::Result<(HashMap<String, usize>, usize)>
{
    let path = folder_path;
    if path.as_os_str().is_empty() || !path.exists()
    {
        return Err(io::Error::new(io::ErrorKind::NotFound, "Folder not found"));
    }

    let mut files_found = HashMap::new();
    let mut count= 0;

    for file in fs::read_dir(path)?
    {
        let file = file?;
        let path = file.path();
        if path.is_file() 
        {
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("No Extension");

            *files_found.entry(ext.to_string()).or_insert(0) += 1;
            count += 1;
        }
        else if path.is_dir()
        {
            let subfolder_path = path;

            let (subfolder_files, subfolder_count) = parse(subfolder_path)?;
            for (ext, count) in subfolder_files 
            {
                *files_found.entry(ext).or_insert(0) += count;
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