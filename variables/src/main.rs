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





//scalar type


let _s1:u32=333;
let _s2:f32=343.34;
let _s3:bool = true;
let _s4:char='S';
// we can do all the normal operation +,-,/,%


//compound data types


    let tup :(i32, f64,u8)=(500,6.4,1);
    let (m,n,o)=tup;
    //this is called destructuring
    println!("{} {} {}",m,n,o);
    //we can also access a tuple by using '.' notation like tup.1 tup.2 tup.3 
    //in rust char always uses 4 byte or utf-32 notation
    //ascii uses 7 bits
    let h:(char,i32,f32)=('🔥',33,343.33);
    println!("{} {} {} ",h.0,h.1,h.2);
    //() this is called unit tuple it has same meaning as none if a funciton does not returnn anything then it returns unit typle
    // let x :()=() or let x =()


    //array has elements of same data type. it has fixed length so we use it when we know the exact length when we wnat to use
    // and if you are unclear what to use thne in that case prefer vector . array is stored on stack and vector on heap
    let _vowel=['a','e','i','o','u'];
    let _a:[i32;5]=[1,2,3,4,5];

    //[data type; number of elements]
    let a1=[3;5]; //this is smae as [3,3,3,3,3]

    let _first=a1[0];
   



}



//first variable is shadowed by the second, which means that the second variable is what the compiler will see when you use the name of the variable.
//by default a varible is immutable in rust it is done so that we by explicitly make the varible immutable when we want
//when a var is mut we can chage its value not its data type
//const are fixed value evaluated during compile time it has a fixed syntax of writing .
//so we can only use const with the var which value we alreday know we cannot use it with value of something we dont know the value of
// /A scope defines the region of code in which a variable is accessible.
// so we use shadowing to use the same name varibel but completley different valeu
// with consts we have to always tell teh value of the varibale but with otehr not necesssary rust supports type inference
//A scalar type represents a single value. Rust has four primary scalar types: integers, floating-point numbers, Booleans, and characters. You may recognize these from other programming languages.
//whether the number needs to have a sign with it (signed) or whether it will only ever be positive and can therefore be represented without a sign (unsigned).
//Each signed variant can store numbers from −(2n − 1) to 2n − 1 − 1 inclusive, where n is the number of bits that variant uses. So, an i8 can store numbers from −(27) to 27 − 1, which equals −128 to 127. Unsigned variants can store numbers from 0 to 2n − 1, so a u8 can store numbers from 0 to 28 − 1, which equals 0 to 255.
//so to convert binary into character we need somekind of standart ot convert the 01 into charcter so there are many different standards for this purpose
//like ascii it use 7 bits to reperesent 128 char it format is like U+0041 U+ means it is unicode and the 0041 is the hexadecimal value and it is called unicode code point
//Rust's char uses a fixed 32-bit representation of a Unicode scalar value.

//compound type 

//A tuple is a general way of grouping together a number of values with a variety of types into one compound type. Tuples have a fixed length: Once declared, they cannot grow or shrink in size.

