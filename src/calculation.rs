pub fn add(a: i32, b: i32) -> i32
    {
        a+b
    }

pub fn even_odd(arr: &[i32])
            {
                print!("\n");
                for i in arr
             {
                if i % 2 == 0
                {
                    println!("Even: {} ", i)
                }
                else
                {
                    println!("Odd: {}", i)
                }
             }
        }