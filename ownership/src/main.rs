fn main() {
    let mut s = String::from("hello");
    //:: this double colon is used tell tell about particular namespace
    s.push_str(" world");
    println!("{s}");
    let y = s;
    println!("  {y}");

    let mut m = String::from("yo mo mao");
    m=String::from("me moa mo");



    //rust also calls drop function here and frees inital memory

    //if we want to explicitly copy the value of heap we can do it with clone() function

    //moving a varibale means transferrign the ownership of the memory in some senese

    let h = m.clone();
    takes_ownership(m);

    //here the same thing as varibale happens the ownership of m is given to the some_String the function argument

    let g=4;
    makes_copy(g);

    //here the some_integer copies the vlaue of g;


}

fn takes_ownership(some_string:String){

    println!("{some_string}");
}

fn makes_copy(some_integer:i32){
    println!("{some_integer}")
}

//stack-----------------------------------------

//follows lifo -- data exact size must be know during run time . pusing onto the stack and pooping off the stack concept

//heap-----------------------------------------------

//so when we are unsure about the size of variable or if the size might change then it is sotred on heap

//memory allocator finds a space on memory and returns a pointer to the address. 
//beacuse the poitner to the heap is of fixed size it can be stored on the stack

//pusing on the stack is fast than on heap beacuse in stack we push jsut above the previouse one but on heap the memory allacator needs to find the memory
//accesing data on heap is slow because we use a pointer to get its value


//main purpose of ownership is to manage heap data .

//rules of ownership-----------------------------------------

// Each value in Rust has an owner.
// There can only be one owner at a time.
// When the owner goes out of scope, the value will be dropped.


//scope----------------------------------------------------------
// a progrma is valid when it comes in socpe until the scope ends . 


//string literal vs string type------------------------------------------------


//so in rust instead of us manually freeing the memory it itself frees it when it goes out of scope
//so let say  if defined inside a {} then if the {} end it frees the memory itslef
//and to do this rust calls a function called drop . 

// In C++, this pattern of deallocating resources at the end of an item’s lifetime is sometimes called Resource Acquisition Is Initialization (RAII). 

//a strign type stroes 3 things in stack and the actual value is on heap
//pointer--
//lenght--
//capacity--

//so if we create a string and so s1=s2 both s1 and s2 point to the same value
//but this can cusue erorr because when s1 and s2 goes out of scope they will try to free the same memory
//thisis called double free error
//To ensure memory safety, after the line let s2 = s1;, Rust considers s1 as no longer valid.

// shallow copy means both var points to same vlaue in heap
//deep copy means that the it copies even the heap memory location


//---------------------------------------------------------------------------------
//trait as a property that gives a data type a particular behaviour.

// /he Copy trait tells Rust that a value of this data type can be automatically duplicated when assigned to another variable.
//The Drop trait defines what special cleanup should happen when a value goes out of scope.
//- Copy — automatically duplicate a value by copying its bytes.
// Move — transfer ownership of a value.
// Clone — explicitly duplicate a value using its defined cloning logic.
// Drop — perform cleanup when a value is destroyed.


//-------------------------------------------------------------------------------------------

//so we can also use function to give the ownership back using return typep
