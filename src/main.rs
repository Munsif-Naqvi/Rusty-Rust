mod prac {
    pub mod algos;
    pub mod shapes;
    pub mod calculation;
}

mod to_do
{
    pub mod to_do;
}

fn main()
    {
        
        let mut choice = 1;
        while choice != 0
        {
            to_do::to_do::main_menu();
            choice = to_do::to_do::take_input("\nEnter your choice: ").parse::<u32>().unwrap();
            match choice
            {
                1=> to_do::to_do::save_task(),
                2=> to_do::to_do::view_tasks(),
                3=> to_do::to_do::mark_task_done(),
                4=> to_do::to_do::delete_task(),
                0=> println!("Exiting..."),
                _ => println!("Invalid choice!"),
            }
        }
    }




