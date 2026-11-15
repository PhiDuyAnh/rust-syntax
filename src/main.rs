#![allow(unused)] // silence unused-variable/assignment warnings while learning

use std::fmt::Debug;

fn main() {
    // --- 1. VARIABLES, MUTABILITY, CONSTANTS & TYPE CASTING ---

    // 1.1. Variables & Mutability
    let x = 5; // immutable by default
    let mut y = 10; // mutable with 'mut'
    y += 5;

    let count: i32 = 42; // explicit type annotation

    // 1.2. Shadowing, Constants & Statics
    let x = 5;
    let x = x + 1; // shadowing (re-declaring)

    const MAX_POINTS: u32 = 100_000; // compile-time constant

    static GLOBAL_NAME: &str = "Rust"; // fixed memory allocation
    static mut COUNTER: u32 = 0; // global mutable (unsafe)

    // 1.3. Type Aliases & Type Casting
    // Type Alias
    type Kilometers = i32;
    let distance: Kilometers = 5;

    // Explicit Type Casting with 'as'
    let decimal = 65.4321f64;
    let integer = decimal as u8; // 65 ('A')
    let character = integer as char; // 'A'

    // --- 2. SCALAR & COMPOUND DATA TYPES ---
    
    // 2.1. Scalar Data Types
    // Integers: i8, i16, i32, i64, i128, isize | u8..u128, usize
    let a: i32 = -42;
    let b: usize = 100;

    // Floating-Point: f32, f64
    let pi: f64 = 3.14159;

    // Boolean & Character (4-byte Unicode)
    let is_active: bool = true;
    let letter: char = '🦀';

    // 2.2. Compound Data Types
    // Tuples (fixed length, heterogeneous)
    let tup: (i32, f64, char) = (500, 6.4, 'z');
    let (x, y, z) = tup; // destructuring
    let five_hundred = tup.0;

    // Arrays (fixed length, homogeneous)
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    let zeros = [0; 10]; // 10 zeros

    // --- 3. FUNCTIONS, STATEMENTS & EXPRESSIONS ---

    // 3.1. Functions
    fn add(a: i32, b: i32) -> i32 {
        a + b // implicit return (no semicolon!)
    }

    fn early_return(flag: bool) -> i32 {
        if flag { return 0; } // explicit return
        100
    }

    // 3.2. Statements vs Expressions
    // Statement: ends with semicolon, returns ()
    let y = 6;

    // Expression: evaluates to a value (no semicolon)
    let z = {
        let x = 3;
        x + 1   // evaluates to 4
    };          // z = 4

    // --- 4. CONTROL FLOW ---

    // 4.1. Conditionals (if / else)
    let number = 6;

    if number % 4 == 0 {
        println!("divisible by 4");
    } else if number % 2 == 0 {
        println!("divisible by 2");
    } else {
        println!("odd");
    }

    // 'if' is an expression
    let condition = true;
    let x = if condition { 5 } else { 6 }; // so it can be assigned to a variable

     // 4.2. Loop, break, continue & Labels
     let mut counter = 0;
     
     // Create an infinite loop with 'loop'
     let result = loop {
        counter += 1;
        if counter % 2 == 0 { continue; } // skip iteration
        if counter == 10 {
            break counter * 2; // returns 20
        }
     };

     'outer: loop {
        loop { break 'outer; } // Break or continue outer loops
     }

     // 4.3. While & For Loops
     let mut number = 10;
     while number != 0 {
        number -= 1;
     }

     // For loop over range and interables
     for i in 0..5 { println!("{}", i); } // 0..4
     for i in 1..=5 { println!("{}", i); } // 1..5

     let a = [10, 20, 30];
     for element in a { println!("{}", element); }

     // --- 5. OWNERSHIP FOUNDATIONS ---

     // 3 Rules of Ownership
     // Each value in Rust has an owner
     // There can only be 1 owner at a time
     // When the owner goes out of scope, the value is automatically dropped
     {
        let s = String::from("hello"); // s is valid
     }                                 // s scope ends; memory freed 

     // --- 6. COPY TRAIT, BORROWING, REFERENCES & SLICES

     // 6.1. Moves vs Copy Trait
     // Move Semantics (Heap allocations)
     let s1 = String::from("hello");
     let s2 = s1; // s1 MOVED to s2 (s1 is now INVALID!)
     // println!("{}", s1); // Compile error

     // Copy Trait (Stack primitives)
     let x = 5;
     let y = x; // x is COPIED (both valid)

     // 6.2. Borrowing & References
     fn calculate_length(s: &String) -> usize {
        s.len() // borrows s without taking ownership
     }

     let s1 = String::from("hello");
     let len = calculate_length(&s1); // pass reference
     println!("{} length = {}", s1, len); // s1 still valid!

     // 6.3. Mutable References
     let mut s = String::from("hello");

     let r1 = &mut s;
     r1.push_str(", world");

     // RULE: Unlimited &T OR exactly ONE &mut T (Aliasing XOR Mutability rule)
     let r2 = &s;
     let r3 = &s;

     // 6.4. Slices (&str and &[T])
     let s = String::from("hello world");

     let hello: &str = &s[0..5]; // string slice
     let world: &str = &s[6..11];

     let a = [1, 2, 3, 4, 5];
     let slice: &[i32] = &a[1..4]; // array slice

     // --- 7. STRUCTS & IMPLEMENTATION BLOCKS ---
     
     // 7.1. Struct Definitions
     // Named-field struct
     struct User {
        username: String,
         active: bool,
     }

     // Tuple struct & Unit-like struct
     struct Color(i32, i32, i32);
     struct AlwaysEqual;

     let user1 = User { username: String::from("Beau"), active: true };
     let user2 = User { username: String::from("Alex"), ..user1 }; // new username but copies every other fields

     // 7.2 Methods (impl Blocks)
     struct Rectangle { width: u32, height: u32 }

     impl Rectangle {
        // Associated function (without self, like Constructor)
        fn square(size: u32) -> Self { Self { width: size, height: size } }

        // Method taking &self
        fn area(&self) -> u32 { self.width * self.height }
     }

     let rect = Rectangle::square(10);
     println!("Area: {}", rect.area());

     // --- 8. ENUMS & PATTERN MATCHING ---
     
     // 8.1. Enums with Data
     // Enums define a type by enumerating its possible variances
     enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(i32, i32, i32),
     }

     let msg = Message::Write(String::from("hello"));

     // 8.2. Exhaustive match & Pattern Operators
     match number {
        1 | 2 => println!("one or two"), // multiple patterns
        3..=9 => println!("three through nine"), // range matching
        msg @ 10..=20 => println!("found {}", msg), // @ pattern binding, is the value between 10 and 20? If yes -> store the value in 'msg'
        x if x % 2 == 0 => println!("even: {}", x), // guard clause
        _ => println!("anything else"), // wildcard catch-all
     }

     // 8.3. if let & while let
     // When matching qa single variant
     let config_max: Option<u8> = Some(3u8);

     // Concise match for a single variant
     if let Some(max) = config_max {
        println!("Max is {}", max);
     }

     let mut stack = vec![10, 20, 30, 40];
     while let Some(top) = stack.pop() {
        println!("{}", top);
     }

     // --- 9. ERROR HANDLING ---
     
     // 9.1. The Option<T> Enum
    //  enum Option<T> {
    //     Some(T),
    //     None,
    //  }

     fn find_words(s: &str) -> Option<&str> {
        if s.is_empty() { None } else { Some(s) }
     }

     // 9.2. Result<T,E> & the ? Operator
     use std::fs::File;
     use std::io::{self, Read};

     fn read_username() -> Result<String, io::Error> {
        let mut f = File::open("hello.txt")?; // '?' propagates Err
        let mut username = String::new();
        f.read_to_string(&mut username)?;
        Ok(username)
     }

     // 9.3. panic!, unwrap, & expect
     // Unrecoverable panic
     panic!("crash and burn");

     // Helper methods
     let opt: Option<i32> = Some(5);
     let res: Result<i32, String> = Err(String::from("oops"));

     let val = opt.unwrap(); // panics if None
     let val = res.expect("Failed to open"); // panics with custom msg
     let val = opt.unwrap_or(0); // fallback default

     // --- 10. COMMON COLLECTIONS ---

     // 10.1. Vectors (Vec<T>)
     let mut v: Vec<i32> = Vec::new();
     let mut v2 = vec![1, 2, 3];

     v2.push(4);
     let last = v2.pop(); // returns Option

     let third: &i32 = &v2[2]; // direct indexing
     let third_opt: Option<&i32> = v2.get(2); // safe indexing

     // 10.2. String vs &str
     let mut s = String::from("hello");
     s.push_str(", world");

     let slice: &str = &s; // deref coercion

     let formatted = format!("{}-{}", "tic", "tac"); // returns String

     // 10.3. HashMap<K,V>
     use std::collections::HashMap;

     let mut scores = HashMap::new();
     scores.insert("Blue", 10);

     let score = scores.get("Blue"); // Option<&i32>

     // Insert if key absent
     scores.entry("Yellow").or_insert(50);

     // --- 11. GENERICS & TRAITS ---

     // 11.1. Generics
     struct Point<T> { x: T, y: T }

     fn identity<T>(item: T) -> T { item }

     // 11.2. Defining Traits
     pub trait Summary {
        fn summarize(&self) -> String;

        // Default implementation
        fn author(&self) -> String {
            String::from("Unknown")
        }
     }

     // 11.3. Implementing Traits & From / Into
     struct NewsArticle { headline: String }

     impl Summary for NewsArticle {
        fn summarize(&self) -> String {
            format!("{}", self.headline)
        }
     }

     // Value Conversion with From/Into
     impl From<i32> for NewsArticle {
        fn from(num: i32) -> Self { NewsArticle { headline: num.to_string() } }
     }

     // 11.4. Trait Bounds & where Clauses
     // impl Trait syntax
     pub fn notify(item: &impl Summary) {}

     // Generic Trait Bound with 'where' clause
     pub fn some_func<T, U>(t: &T, u: &U)
     where
        T: Summary + Clone,
        U: Clone + Debug,
    {}

    // 11.5. Deriving Traits
    // Automatically implement common traits on custom structs and enums
    #[derive(Debug, Clone, PartialEq, Eq, Default)]
    struct Player {
        name: String,
        score: u32,
    }

    let p = Player::default();
    println!("{:?}", p); // Debug formatting {:?}

    // 11.6. Trait Objects (Box<dyn Trait>)
    trait Shape { fn area(&self) -> f64; }

    struct Circle { r: f64 }
    struct Square { s: f64 }

    impl Shape for Circle { fn area(&self) -> f64 { 3.14 * self.r * self.r } }
    impl Shape for Square { fn area(&self) -> f64 { self.s * self.s } }

    // Why dyn: a Vec can hold only one type, and Circle and Square are different types. dyn Shape makes them all the same type: “something that implements Shape.”
    // Why Box: Circle and Square can be different sizes, so Rust can’t store them directly. Box puts the value on the heap and keeps a pointer, which is always the same size.
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { r: 1.0 }),
        Box::new(Square { s: 2.0 }),
    ];

    for s in shapes {
        println!("{}", s.area()); // runs Circle's or Square's area(), chosen at runtime
    }

    // --- 12. LIFETIMES ---

    // Annotating reference relationships for compiler borrow checker
    fn longers<'a>(x: &'a str, y: &'a str) -> &'a str {
        if x.len() > y.len() { x } else { y }
    }

    // Lifetime Elision (Compiler automatically infers lifetimes)
    fn first_word(s: &str) -> &str { "first" }

    // 'stativ lifetime (data lives for entire program duration)
    let s: &'static str = "I live forever in binary memory";

    // --- 13. CLOSURES & ITERATORS ---

    // 13.1. Closures
    // Anonymous functions that capture variables from their enclosing scopes using vertical pipes (||) for parameters
    let add_one = |x: i32| x + 1;
    println!("{}", add_one(5));

    // 'move' keyword forces closures to take full ownership of captured variables
    let list = vec![1, 2, 3];
    let print = || println!("{:?}", list); // borrows list because println! is a macro that borrows the value
    print();
    println!("{:?}", list); // ✅ main still owns list

    let list = vec![1, 2, 3];
    let print = move || println!("{:?}", list); // list moved INTO the closure
    print();
    // println!("{:?}", list); // ❌ error: list was moved

    // A new thread can keep running after the function that created it has finished. If the thread only borrowed list, main could finish and free list while the thread is still using it, leaving the thread with a reference to freed memory.
    let handle = std::thread::spawn(move || {
        println!("{:?}", list);
    });

    // 13.2. Iterators & Adaptors
    let v1 = vec![1, 2, 3];

    // Lazy iterator adaptors
    let v2: Vec<i32> = v1.iter()
        .map(|x| x + 1)
        .filter(|x| x % 2 == 0)
        .collect(); // consumes iterator, executes the pipeline
}
