fn main() {
    let number=32;
    if number<0{
        println!("the number is -ve");
    }else if number==0{
        println!("the number is zero");
    }else{
        println!("the number is +Ve");
    }

    let a = true;
    let number=if a {4} else {4};

    // we can use this format because actually if is a expression which means it return vlaue
    //both the if and else should be of same return type other wise it creates error becuse the compiler need to know what type of vlaue the varibale is going to be during the compile time
    
}
