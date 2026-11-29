pub fn bubble_sort (arr: &mut [i32])
    {
        for i in 0..arr.len()
            {
                for j in (i + 1)..arr.len()
                    {
                        if arr[i] > arr[j]
                        {
                            let y = arr[j];
                            arr[j] = arr[i];
                            arr[i] = y
                        }
                    }
            }
    }

pub fn swap(a: &mut i32, b: &mut i32) -> (i32, i32)
    {
        let x = *a;
        *a = *b;
        *b = x;

        (*a, *b)
    }

pub fn sh_msg(text: &String)
    {
        println!("\nBorrowing: {text}");
    }