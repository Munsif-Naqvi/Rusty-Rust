mod prac {
    pub mod algos;
    pub mod shapes;
    pub mod calculation;
}

mod to_do
{
    pub mod to_do;
}


pub mod file_parser
{
    pub mod parser;
}
use file_parser::parser::take_input;
use file_parser::parser::display_results;
use file_parser::parser::scan_while_loading;

fn main()
    {
        let (folder_path, ignore_folders) = take_input("Enter the folder path: ", "Enter the folders you want to ignore (comma-separated): ");
        let Ok((files_found, count)) = scan_while_loading(folder_path, ignore_folders) else {
            eprintln!("Failed to parse folder");
            return;
        };
        display_results(&files_found, count);
    }




