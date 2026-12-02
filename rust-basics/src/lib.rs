/// Adds two signed 32-bit integers.
///
/// Rust function parameters need explicit types, as does the return type.
pub fn add(left: i32, right: i32) -> i32 {
    // The final expression is returned without a `return` keyword or semicolon.
    left + right
}

/// Counts the words in a borrowed string slice.
///
/// `&str` borrows text without taking ownership of the caller's `String`.
pub fn word_count(text: &str) -> usize {
    // `split_whitespace` creates an iterator over words.
    // `count` consumes the iterator and returns the number of items.
    text.split_whitespace().count()
}

/// Parses text as an unsigned 32-bit integer.
///
/// `Result<T, E>` represents success (`Ok`) or failure (`Err`) explicitly.
pub fn parse_number(text: &str) -> Result<u32, std::num::ParseIntError> {
    // `parse` returns a `Result`; the caller decides how to handle it.
    text.parse::<u32>()
}

/// Finds the first even number in a borrowed slice.
///
/// `Option<T>` represents a value that may or may not exist.
pub fn find_first_even(numbers: &[i32]) -> Option<&i32> {
    // `iter()` borrows each item, instead of moving it out of the slice.
    // `find` returns `Some(reference)` or `None`.
    numbers.iter().find(|&&number| number % 2 == 0)
}

/// A trait describes behavior that a type can implement.
pub trait Greet {
    // A method marked `&self` borrows the type but does not modify it.
    fn greeting(&self) -> String;
}

/// A struct combines related fields into one named, owned value.
pub struct Learner {
    // `String` owns its text.
    pub name: String,
    // `u32` is an unsigned integer.
    pub completed_lessons: u32,
}

impl Learner {
    /// Creates a learner with no completed lessons.
    pub fn new(name: &str) -> Learner {
        // `String::from` creates owned text from a borrowed string slice.
        Learner {
            name: String::from(name),
            completed_lessons: 0,
        }
    }

    /// Mutably borrows the learner to increment a value.
    pub fn complete_lesson(&mut self) {
        // `+=` mutates the field through the mutable borrow.
        self.completed_lessons += 1;
    }
}

impl Greet for Learner {
    fn greeting(&self) -> String {
        // `format!` creates a new `String` using a format expression.
        format!(
            "Hello, {}! You have completed {} lesson(s).",
            self.name, self.completed_lessons
        )
    }
}

/// An enum represents a fixed set of mutually exclusive states.
#[derive(Debug, PartialEq)]
pub enum Progress {
    // Unit variant: it contains no additional data.
    NotStarted,
    // Tuple variant: it contains a lesson number.
    InProgress(u32),
    // Struct variant: it contains a named result field.
    Finished { score: u32 },
}

/// Returns a short text description using exhaustive pattern matching.
pub fn describe_progress(progress: &Progress) -> String {
    // `match` must handle every enum variant.
    match progress {
        Progress::NotStarted => String::from("Not started"),
        Progress::InProgress(lesson) => format!("Working on lesson {lesson}"),
        Progress::Finished { score } => format!("Finished with {score}%"),
    }
}

#[cfg(test)]
mod tests {
    // `use super::*` imports names from the parent module.
    use super::*;

    #[test]
    fn add_returns_the_sum() {
        // `assert_eq!` fails the test when the values differ.
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn word_count_borrows_text() {
        // The original `String` remains usable because this function borrows it.
        let sentence = String::from("Rust ownership is explicit");
        assert_eq!(word_count(&sentence), 4);
        assert_eq!(sentence, "Rust ownership is explicit");
    }

    #[test]
    fn parse_number_handles_success_and_failure() {
        assert_eq!(parse_number("42").ok(), Some(42));
        assert!(parse_number("not-a-number").is_err());
    }

    #[test]
    fn find_first_even_uses_option() {
        let numbers = [1, 3, 8, 10];
        assert_eq!(find_first_even(&numbers), Some(&8));
        assert_eq!(find_first_even(&[1, 3, 5]), None);
    }

    #[test]
    fn learner_can_complete_a_lesson() {
        let mut learner = Learner::new("Ada");
        learner.complete_lesson();
        assert_eq!(learner.completed_lessons, 1);
        assert_eq!(
            learner.greeting(),
            "Hello, Ada! You have completed 1 lesson(s)."
        );
    }

    #[test]
    fn progress_is_matched_exhaustively() {
        assert_eq!(describe_progress(&Progress::NotStarted), "Not started");
        assert_eq!(
            describe_progress(&Progress::InProgress(3)),
            "Working on lesson 3"
        );
        assert_eq!(
            describe_progress(&Progress::Finished { score: 95 }),
            "Finished with 95%"
        );
    }
}
