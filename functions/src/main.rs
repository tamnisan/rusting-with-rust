use std::io;
fn main() {
    println!("Hello, world!");
    another_functin(5);
    print_labeled_measurement(222,'❤');
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("error happened");

    let mut s:i32=s.trim().parse().expect("error");
    println!("the vlaue of s is {s}", );
    let a = add_one(&mut s);
    println!("the value of a is {}",a );
    println!("the value of s is {}",s );
}


//in rust while writing the function parameters we always need to write the type of the parameter
//in rust statements and expression are two different thigns
             // statement : any piece of code that does not retrun any value
             //expression : return value
        //when you want the final expression of a block to provide the block's return value, you must not put a semicolon after it.

fn another_functin(x:i32){

    println!("the value of x is {}",x);
}

fn print_labeled_measurement(value:i32,unit_label:char){
    println!("the measurment is :{value} {unit_label}", );
}

//we can also retrun vlaue using a function but in that case but in that case we need to sepcify the reutrn type in it . fn fun_name(arguments)-> data_type{}

fn add_one(x:&mut i32)->i32{
    *x=*x+1;
    *x
}