use std::io;
use std::cmp::Ordering;
use rand::prelude::*;

fn main() {
    println!("guess the number!");
    let secret_number = rand::rng().random_range(1..=100);
    
    loop{
        println!("please input your guess");

        let mut guess=String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("failedd to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) =>continue,

        };

        println!("you guessed: {guess}", );
        match guess.cmp(&secret_number){
            Ordering::Less => print!("too small!"),
            Ordering::Greater => print!("too big!"),
            Ordering::Equal =>{ print!("you win!!!!! congo my man. you the best you the goat , you the king , kingo");
                                break;
                            }
        }
    }

}


//prelude is set of thigs rust it self brings into scope or i can use it anywehere in code 
// we use "use" statement to bring things into scope that are not in prelude when we want
//fn is sued ot define function () is used to enter parameters and {} is used for writing code
//println! is a macro used to print things 
// in we let to declare varibales and in rust variable are immutabel by default . 
//to make a varibale mutable we use mut with let
//:: is called the path separator in Rust. It allows you to access something defined within a module, crate or type.
//The data type is a blueprint, while the value is an instance created using that blueprint.
//standard library contains both the definition of the type and the implementation of its operations.
//- string (lowercase) is the name of a module that organizes string-related code.
// String (uppercase) is the name of a data type provided by that module.
// new() is a function associated with that data type that creates an empty String value.
//he stdin function returns an instance of std::io::Stdin, which is a type that represents a handle to the standard input for your terminal.
//he full job of read_line is to take whatever the user types into standard input and append that into a string (without overwriting its contents), so we therefore pass that string as an argumen
//it appens teh text in the string not earse it complete if the stign aleat has some value  it wil not erase it it will jsut add it aheadd
//println!("{y}");       // Valid
//println!("{y + 2}");   // Invalid
//println!("{}", y + 2); // Valid
//let x = 5;
//let y = 10;

//println!("{} {} {}", x, y, x + y);
//Remember that a crate is a collection of Rust source code files. 
//The rand crate is a library crate, which contains code that is intended to be used in other programs and can’t be executed on its own.
//The specifier 0.10.1 is actually shorthand for ^0.10.1, which means any version that is at least 0.10.1 but below 0.11.0.
//ll treat this Result the same way by using the expect method again. If parse returns an Err Result variant because it couldn’t create a number from the string, the expect call will crash the game and print the message we give it. If parse can successfully convert the string to a number, it will return the Ok variant of Result, and expect will return the number that we want from the Ok value.
//so parse return somethig called enum which is results which can have two value err() or ok(value) os it is teh vlaue of converted
//also when we usign expect() it was doing the same thing it was taking ok(value) amd was returnign the vlaue. but when we are usign mathc we are choosign to do waht happens when we get err or ok value