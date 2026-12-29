const SECONDS_IN_A_DAY: u32 = 60 * 60 * 24; // const can be defined outside the scope

fn sum(a: i32, b:i32) -> i32 {
    a + b
}

fn main() {
    let mut x: i32 = 5;                 // Must be declared mutable so it can be changed later
    println!("The number is x = {x}");
    x = 6;
    println!("The number is x = {x}");
    println!("A day has {SECONDS_IN_A_DAY} seconds.");

    let y = 6;
    let y = y +1;
    {
        let y = 2 * y;
        println!("The value in the inner scope is {y}");
    }
    println!("The value in the outer scope is {y}");

    let spaces = "   ";
    let spaces = spaces.len();
    println!("Number of spaces: {spaces}");

    let mut tup: (u8, i32, f64) = (12, -432, 73.4);
    let (u, _v, _w) = tup;
    println!("Value for u is {u}");
    tup.0 = tup.0 * 2;
    println!("Now its {}", tup.0);

    let mut arr: [i32; 4] = [12, 4, -32, 632];
    println!("The value at index 2 is {}", arr[2]);

    arr[2] *= 2;
    println!("Now its {}", arr[2]);

    println!("Sum {}", sum({
        let y = 2;
        y + 3
    }, 4));

    let s = sum(32, 12);
    if s < 50 {
        println!("Small value {s}");
    } else {
        println!("Big Value {s}");
    }
    
}
