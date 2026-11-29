pub fn pyramid (a: &str, b: i32)
    {
        println!("MERRY CHRISTMAS!!");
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
    