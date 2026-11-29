mod algos;
mod calculation;
mod shapes;


fn main()
    {
        let res = calculation::add(10000, 293802);
        println!("Addition: {res}");
        
        let arr = [1,2,3,4,5];
        calculation::even_odd(&arr);
        
        let mut num1=3;
        let mut num2=4;
        println!("\nIn-place: {}, {}", num1, num2);
        
        let result = algos::swap(&mut num1, &mut num2);
        println!("Swapped: {}, {}", result.0, result.1);

        let mut arr2 = vec![55,21,3,42,59,1,93,102,32];
        arr2.push(25);
        algos::bubble_sort(&mut arr2);
        println!("\nSorted: {:?}",arr2);

        let mut msg = String::from("Hello world");

        msg.push('!');
        algos::sh_msg(&msg);
        println!("Ownership: {msg}");


        shapes::pyramid("*", 10);
        shapes::half_pyramid("*", 10);
    }




