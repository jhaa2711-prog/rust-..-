/*use std::cmp::Ordering;
use std::io;

use rand::prelude::*;
*/
fn main() {
    common_prog_con(); /*
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }*/
}

fn common_prog_con() {
    let mut x =5;
    println!("The value of x is: {x}");
    {let x = x * x;
    println!("The value of x in the inner scope is: {x}");}
    x = 6;
    println!("The value of x is: {x}");
    //bcz of mut , we can change the value of x
    //as the value is changed after the first print statement, the second print statement will print the new value of x which is 6
    //can make constants using const keyword

    /* Shadowing:
       Shadowing means declaring a new variable with the same name using `let`.
       The new variable temporarily hides the previous variable.

    */
        let spaces = "   ";
    let spaces = spaces.len();
println!("The value of spaces is: {spaces}");

// DATA TYPES//. 
// dont mind the OS 
/* there are two types , scalar & compound
scalar type :-  it represents a SINGLE value , there are four main scalar types in Rust: integers, floating-point numbers, booleans, and characters 
*/
// =========INTEGER TYPES ============
// explanations.md line 18
    
    let x :f64 = -2.90;
    println!("The value of x is: {x}");//all floats ae SIGNED

    let c = 'z';
    
// explanations.md line 21 or 20


{//tup
let xTUP: (i64,u8,f64) = (-682,89,0.69);
let mut m = &xTUP;
let m = m.2;
println!("m={m}");
}
//lists 
{let m=[3;9];
println!("{m:?}");
//prints [3,3,3,3,3,3,3,3,3];
}



   }