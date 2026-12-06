use std::fs;
use std::collections::HashMap;

pub fn parse (folder_path: &str)
{
    let path = folder_path;
    let files = fs::read_dir(path).unwrap();
    let mut files_found = HashMap::new();

    for file in files
    {
        let file = file.unwrap();
        let path = file.path();
        if path.is_file()
        {
            if let Some(ext) = path.extension().and_then(|s| s.to_str()) 
                {
                     *files_found.entry(ext.to_string()).or_insert(0) += 1;
                }
        }
    }
        for (key, value) in files_found {
            println!("File .{}: {}", key, value);
        }
}