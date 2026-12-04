use std::collections::HashMap;
use std::fs;

fn main() {
    let id_list = fs::read_to_string("input.txt")
        .unwrap()
        .split("\n")
        .map(|x| x.parse().unwrap())
        .collect::<Vec<u32>>();
    println!("{id_list:?}");
    let mut counts = HashMap::new();
    for item in id_list {
        *counts.entry(item).or_insert(0) += 1;
    }

    let mut freq_vec: Vec<(u32, u32)> = counts.into_iter().collect();
    freq_vec.sort_by(|a, b| b.1.cmp(&a.1));
    let product_most: u32 = freq_vec.iter().map(|x| x.0).take(3).product();

    freq_vec.sort_by(|a, b| a.1.cmp(&b.1));
    let product_least: u32 = freq_vec.iter().map(|x| x.0).take(3).product();
    println!("{product_most}, {product_least}")
}
