use rand::RngExt;
use std::{cmp::Ordering, io::{self, Write}};

fn main() {
  println!("Guess the number between 1 and 100");
  let secret_number = rand::rng().random_range(1..=100);
  let mut attempts = 0;
}
