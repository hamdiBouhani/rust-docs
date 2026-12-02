// Import the public items from this package's library.
use rust_basics::{
    add, describe_progress, find_first_even, parse_number, word_count, Greet, Learner, Progress,
};

// `std::collections::HashMap` owns key/value pairs in a hash table.
use std::collections::HashMap;

// `std::sync::mpsc` provides a standard-library multi-producer, single-consumer channel.
use std::sync::mpsc;

// `std::thread` creates OS threads.
use std::thread;

fn main() {
    // Print a heading using a macro.
    // Rust macros have `!` after their name.
    println!("=== Rust Basics ===");

    // Variables are immutable by default.
    let immutable_year = 2026;
    println!("1. Variables: immutable_year = {immutable_year}");

    // `mut` allows the variable binding to be changed.
    let mut score = 10;
    // Assignment changes the value of an existing binding.
    score += 5;
    println!("   Mutable value: score = {score}");

    // An array has a fixed size and a known item type.
    let numbers = [1, 2, 3, 4];
    // `.len()` asks the array for its number of items.
    println!("2. Arrays: {numbers:?}; length = {}", numbers.len());

    // `String::from` creates owned, growable text.
    let sentence = String::from("Rust teaches ownership");
    // Borrowing with `&sentence` lets the function read it without taking ownership.
    println!(
        "3. Borrowing: {:?} has {} words",
        sentence,
        word_count(&sentence)
    );
    // This still works because `word_count` only borrowed the `String`.
    println!("   Original String is still available: {sentence}");

    // Integers implement `Copy`, so passing them does not move them.
    println!("4. Functions: 20 + 22 = {}", add(20, 22));

    // `parse_number` returns `Result<u32, ParseIntError>`.
    match parse_number("8080") {
        // `Ok` means parsing succeeded.
        Ok(port) => println!("5. Result success: port = {port}"),
        // `Err` contains the parsing error.
        Err(error) => println!("5. Result failure: {error}"),
    }

    // `find_first_even` may return an item or no item.
    match find_first_even(&numbers) {
        // `Some(value)` carries a borrowed reference to the matching item.
        Some(value) => println!("6. Option: first even value = {value}"),
        // `None` means no item matched.
        None => println!("6. Option: no even value found"),
    }

    // `Learner::new` associates its arguments with the `Learner` implementation.
    let mut learner = Learner::new("Ada");
    // A mutable borrow allows the method to change `completed_lessons`.
    learner.complete_lesson();
    // This method exists because `Learner` implements the `Greet` trait.
    println!("7. Struct + trait: {}", learner.greeting());

    // Create an enum value using its `Finished` struct variant.
    let progress = Progress::Finished { score: 95 };
    // A match in the library handles every possible progress variant.
    println!("8. Enum: {}", describe_progress(&progress));

    // `vec!` creates an owned, growable list.
    let mut colors = vec![String::from("red"), String::from("green")];
    // `push` appends a new value.
    colors.push(String::from("blue"));
    // Iterate over borrowed elements and print debug data.
    for (index, color) in colors.iter().enumerate() {
        println!("9. Vec item {index}: {color}");
    }

    // A `HashMap` stores values by key.
    let mut inventory = HashMap::new();
    inventory.insert(String::from("rust books"), 3);
    inventory.insert(String::from("rust editors"), 1);
    // `get` returns `Option<&V>` because a key may be absent.
    if let Some(count) = inventory.get("rust books") {
        println!("10. HashMap: rust books = {count}");
    }

    // An iterator pipeline is lazy until it is consumed.
    let doubled_even: Vec<i32> = numbers
        // `.iter()` borrows each array item.
        .iter()
        // `.filter` keeps only values matching the closure.
        .filter(|&&number| number % 2 == 0)
        // `.map` transforms each kept value.
        .map(|&number| number * 2)
        // `.collect` consumes the iterator and builds a `Vec`.
        .collect();
    println!("11. Iterator: doubled evens = {doubled_even:?}");

    // Create a channel whose sender will send an integer.
    let (sender, receiver) = mpsc::channel();
    // `move` transfers ownership of `sender` into the spawned closure.
    let worker = thread::spawn(move || {
        // `send` transmits a value to the receiving end.
        sender.send(42).expect("receiver disconnected");
    });
    // `join` waits for the thread to finish.
    worker.join().expect("worker thread panicked");
    // `recv` waits for a message; it returns `Result<T, RecvError>`.
    match receiver.recv() {
        Ok(message) => println!("12. Concurrency: received = {message}"),
        Err(error) => println!("12. Channel closed: {error}"),
    }

    println!("Try the unit tests with: cargo test");
}
