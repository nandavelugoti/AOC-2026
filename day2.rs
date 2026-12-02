use std::collections::HashMap;
use std::io;

fn sort_chars_by_precedence(input: &str, order: &str) -> String {
    let mut chars: Vec<char> = input.chars().collect();

    chars.sort_by_cached_key(|&c| {
        order
            .chars()
            .position(|o| o == c)
            .unwrap_or(usize::MAX)
    });

    chars.into_iter().collect()
}

fn calc_dist(route: &str, dist_table: HashMap::<char, HashMap::<char, i32>>) -> i32 {
    let mut src = 'r';
    let mut total_distance = 0;
    for dest in route.chars() {
       let tmp_table: HashMap<char, i32> = dist_table.get(&src).unwrap().clone();
       let distance: i32 = *tmp_table.get(&dest).unwrap();
       total_distance += distance;
       src = dest;
    }
    return total_distance;
}

fn main() {
    /* Transition Table
    | src\dest | r   | o   | y   | g   | b   | v   |
    | -------- | --- | --- | --- | --- | --- | --- |
    | r        | 6   | 1   | 2   | 3   | 4   | 5   |
    | o        | 5   | 6   | 1   | 2   | 3   | 4   |
    | y        | 4   | 5   | 6   | 1   | 2   | 3   |
    | g        | 3   | 4   | 5   | 6   | 1   | 2   |
    | b        | 2   | 3   | 4   | 5   | 6   | 1   |
    | v        | 1   | 2   | 3   | 4   | 5   | 6   |
    */

    let dist_table = HashMap::<char, HashMap::<char, i32>>::from([
        ('r', HashMap::<char, i32>::from([('r',6), ('o',1), ('y',2), ('g',3), ('b',4), ('v',5)])),
        ('o', HashMap::<char, i32>::from([('r',5), ('o',6), ('y',1), ('g',2), ('b',3), ('v',4)])),
        ('y', HashMap::<char, i32>::from([('r',4), ('o',5), ('y',6), ('g',1), ('b',2), ('v',3)])),
        ('g', HashMap::<char, i32>::from([('r',3), ('o',4), ('y',5), ('g',6), ('b',1), ('v',2)])),
        ('b', HashMap::<char, i32>::from([('r',2), ('o',3), ('y',4), ('g',5), ('b',6), ('v',1)])),
        ('v', HashMap::<char, i32>::from([('r',1), ('o',2), ('y',3), ('g',4), ('b',5), ('v',6)]))
    ]);

     
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let route = input.trim();

    println!("----Part 1----");
    let part1_dist = calc_dist(route, dist_table.clone());
    println!("{part1_dist}");

    println!("----Part 2----");
    let new_route = sort_chars_by_precedence(route, "rvbgyo");
    //println!("{new_route}");
    let part2_dist = calc_dist(&new_route, dist_table.clone());
    println!("{part2_dist}");
}
