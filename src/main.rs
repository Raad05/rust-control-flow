fn main() {
    let x = 5;

    // conditional statements
    if x < 5 {
        println!("x is less than 5");
    } else if x == 5 {
        println!("x is equal to 5");
    } else {
        println!("x is greater than 5");
    }

    // loop
    let mut y = 5;

    loop {
        println!("{}", y);
        y += 1;

        if y == 10 {
            break;
        }
    }

    // for each loop
    let arr = [10, 20, 30, 40, 50];

    for i in arr {
        println!("{}", i);
    }

    // reverse range loop
    for number in (1..6).rev() {
        println!("{}", number);
    }
}
