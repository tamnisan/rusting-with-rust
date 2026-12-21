fn main() {
    let s=String::from("hello");
    let m=calculate_length(&s);
    println!("{m}");

}

fn calculate_length(some_string:&String)->usize{
    some_string.len()
}
//the action of creating references is called borrowing

//then we have mutable reference

//but we cannot have two mutable reference at a time


//and we cannot edit a reference