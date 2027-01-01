fn main() {
    println!("Hello, world!");
    //so a crate is the smallest amount of code that a rust compiler considers at a time .
    //a crate can conatian module sand the modules may be defined in other fiels that get compiled with the crate
    //a carate can be of two types a binary crate  or a library crate 
    //binary crate are files that we compile to be an executable that you can run such as a command line program
    //each must have a function named main that defines what happens when the exe runs . 
    //library crate dont have a main function adn they dont compile to an executable. instead they define functionality intended to be shared with multiple
    //projects.
    //a paclkage is a bundel of one or more crates that provides a set of functionaluity
    //a package conatians a cargo.toml fiel that describes how to build those creates|
    //cargo is actually a package that conatains the binary crate for the command line tools you've been using to build your code 
    //the cargo package also conatin library crate that binary crate depend on . other projects can depend on the cargo library crate to use the same logic the coargo commadn line tool uses
    //a package can contain as many binray crates as you like but at most only one library crate .
    //so inside a project the cargo automaticaaly knows about the lib.rs and main.rs and the fiels under bin so we dont need to tell about it specifically. cargo namnes the lib.rs and main.rs as both with the package name
    //Cargo's Folder Conventions (Convention over Configuration): Instead of forcing you to manually list every file path in Cargo.toml, Cargo automatically recognizes crates by where they live inside src/:

//src/lib.rs → The 1 library crate (core logic/engine; reusable and easy to test).

//src/main.rs → The 1 default binary crate (thin entry point/wrapper that calls into src/lib.rs).

//src/bin/*.rs → Unlimited extra binary crates (standalone helper tools that can also reuse src/lib.rs).
//If your own code gets too big for one file, you split src/lib.rs (or src/main.rs) into multiple modules (e.g., src/auth.rs,




//so when a compiler compiles the rust project it only reads from one file . src/main.rs when building a binary exe
//and src/lib.rs when building a library crate 

//to get other code in our project we use the mod keyword . when we do it compiler looks at one of three places .
//inline or src/garden.rs or folder + mod file like src/garden/mod.rs

//when we write mod in a non root file rust like garden.rs the rust looks inside the directory named after the parent module. 

//so when when we use semicolon with the mod then only we look outside of the file if we jsut declare the module there using curly braces then we just look there 

//same case with the sub module if we declare the mod inside a module we can look it at two place if we have used the src/garden.rs then we create src/garden/vegerables.rs and if we use src/garden/mod.rs then we use src/garden/vegetables/mod.rs

//so also there is this concept of public and private where a file can only use or look insie the thing define in the immedadiate module so if a module has multiple layer of submoule we have to use pub keyword with all other submoudle or struct or function to access it into the parent folder

//so we can use the use keyword to shorten the code

//code inside a module is private by default


//so the reason that the lib.rs and main.rs are called the  crate root because every project is organized into a hierarchy called the module tree and even we do write mod crate {  .... } the compiler automatically wraps everyhting inside src/main.rs or src/lib.rs into a invisible top level module named crate
// crate
//  └── front_of_house
//      ├── hosting
//      │   ├── add_to_waitlist
//      │   └── seat_at_table
//      └── serving
//          ├── take_order
//          ├── serve_order
//          └── take_payment




//so a child module can access all the properties of the parent module but the parent module cannot access the private components of the child module
//we try to always use the absolute path of a function 


//so we use super keyword with the path to go a level up in the module beacuse if we use crate instead of super it means go to the root file which may not always be true so its better to use super to avoid errors


//so in case of structs when we make it public just making public dosent all it elements public we have to use the public key word with every keyword we want to make public

//but with enums when we make a enum public we make all its component public
 


}
