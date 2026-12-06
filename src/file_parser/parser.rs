use std::fs;
use std::collections::HashMap;
use std::io::{self, Write};

pub fn take_input(message: &str) -> String
{

    let mut input = String::new();
    println!("{}", message);
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let path = input.trim().to_string();
    path
}

pub fn parse (folder_path: &str)
{
    let path = folder_path;
    if path.is_empty() || !std::path::Path::new(path).exists()
    {
        println!("Please provide a valid folder path.");
        return;
    }

    let files: Vec<_> = fs::read_dir(path).unwrap().collect();

    if files.is_empty()
    {
        println!("No files found in the directory.");
        return;
    }
    let mut files_found = HashMap::new();
    let mut count= 0;

    for file in files
    {
        let file = file.unwrap();
        let path = file.path();
        if path.is_file() 
        {
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("No Extension");

            *files_found.entry(ext.to_string()).or_insert(0) += 1;
            count += 1;
        }
    }
        let mut files_found: Vec<_> = files_found.into_iter().collect();
        files_found.sort_by(|a, b| a.0.cmp(&b.0));
        
        for (key, value) in files_found 
        {
            println!("File .{}: {}", key, value);
        }
        println!("Total files found: {}", count);
}