use std::io;
use std::cmp::Reverse;
use std::collections::HashMap;

fn main() {
    let mut counts_map= HashMap::new();
    for line in io::stdin().lines() {
        let line = line.expect("Failed to read line");
        let count = counts_map.entry(line).or_insert(0);
        *count += 1;
    }

    println!("---- Part 1 ----");
    let mut list: Vec<_> = counts_map.iter().collect();
    list.sort_by_key(|e| Reverse(e.1));
    let mut result: i32 = 1;
    for (id, count) in &list[0..3] {
        println!("{id}: {count}");
        result *= id.parse::<i32>().unwrap();
    }
    println!("Result: {result}");

    println!("---- Part 2 ----");
    list.sort_by_key(|e| e.1);
    let mut result: i32 = 1;
    for (id, count) in &list[0..3] {
        println!("{id}: {count}");
        result *= id.parse::<i32>().unwrap();
    }
    println!("Result: {result}");
}
