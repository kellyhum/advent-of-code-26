// get top 3 common ids
    // freq map
// multiply the 3 ids tgt

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("./src/data/day1.txt")?;
    let buf_reader = BufReader::new(file);
    let mut freq_map = HashMap::new();

    for line in buf_reader.lines() {
        let line = line?;
        let line_num: i32= line.parse()?;

        *freq_map.entry(line_num).or_insert(0) += 1;
    }

    let mut vector_freq_map: Vec<_> = freq_map.iter().collect();
    vector_freq_map.sort_by_key(|item| std::cmp::Reverse(item.1));

    let most_common_product: i32 = vector_freq_map.iter().take(3)
                                                    .map(|item| *item.0)
                                                    .product();

    let least_common_product: i32 = vector_freq_map.iter().rev().take(3)
                                                    .map(|item| *item.0)
                                                    .product();
    
    println!("most common product: {}", most_common_product);
    println!("least common product: {}", least_common_product);

    Ok(())
}
