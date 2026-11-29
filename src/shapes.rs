pub fn pyramid (a: &str, b: i32)
    {
        println!("\nMERRY CHRISTMAS!!");
        for i in 1..b
            {
                for _ in 0..(b-i)
                    {
                        print!(" ");
                    }

                    for _ in 0..(2*i-1)
                        {
                            print!("{a}");
                        }
                    println!();
            }
    }

pub fn half_pyramid (a: &str, b: i32)
    {
        println!("\nHalf Pyramid");
        for i in 1..b
        {
            for _j in 0..i 
            {
                print!("{a}"); 
            }
        println!(); 
    }
    }
    