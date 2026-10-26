//! Sees `check_eq!` and `check!` only through the parent's glob.
use super::*;

fn eight() -> u32 { println!("eight\n{}", std::backtrace::Backtrace::force_capture()); 8 }
fn maybe() -> Option<u32> { println!("maybe\n{}", std::backtrace::Backtrace::force_capture()); Some(8) }

pub fn run() {
    check_eq!(eight(), 8, "eight is eight");
    check!(matches!(maybe(), Some(_)), "std matches! inside the corpus macro");
}
