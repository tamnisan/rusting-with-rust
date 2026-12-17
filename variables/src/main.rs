fn main() {
    let mut x = 5;
    println!("the value of x is {}",x );
    x=6;
    println!("the value of x is {}",x );
    let x = x+2;
    {
        let x=x*2;
        println!("the value of x is {x}");
    }
    println!("the value of x is {x}");
 
    const THE_CONST_IS :u32 = 60*60*3;
    let spaces = "   ";
    let spaces= spaces.len();
    println!("{spaces}") ;
}



//first variable is shadowed by the second, which means that the second variable is what the compiler will see when you use the name of the variable.
//by default a varible is immutable in rust it is done so that we by explicitly make the varible immutable when we want
//when a var is mut we can chage its value not its data type
//const are fixed value evaluated during compile time it has a fixed syntax of writing .
//so we can only use const with the var which value we alreday know we cannot use it with value of something we dont know the value of
// /A scope defines the region of code in which a variable is accessible.
// so we use shadowing to use the same name varibel but completley different valeu