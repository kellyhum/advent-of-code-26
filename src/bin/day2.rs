// get top 3 common ids
    // freq map
// multiply the 3 ids tgt

use std::fs;
use std::error::Error;
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn Error>> {
    let file_str: String = fs::read_to_string("./src/data/day2.txt")?;
    let mut q1_res: i32 = 0;
    let waypoint: &str = "roygbv"; // all unique + normal 1 byte chars
    let mut prev_char_idx: i32 = 0;
    let mut prev_char_idx_to_waypoint_end: i32 = 0;

    let mut freq_map = HashMap::new();

    for char in file_str.chars() {
        *freq_map.entry(char).or_insert(0) += 1;

        let waypoint_idx: i32 = waypoint.find(char).unwrap() as i32; // we're guaranteed program is in waypoint

        let diff_btwn_chars: i32 = waypoint_idx - prev_char_idx;
        
        if diff_btwn_chars <= 0 { // gotta loop around (-> end and beginning ->)
            q1_res += prev_char_idx_to_waypoint_end + waypoint_idx;

        } else { // normal case moving ->
            q1_res += diff_btwn_chars
        }

        prev_char_idx = waypoint_idx;
        prev_char_idx_to_waypoint_end = (waypoint.len() as i32) - waypoint_idx;
    }
    println!("distance (q1): {}", q1_res);

    Ok(())
}
