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
}
