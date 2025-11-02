// Main file for testing your implementations
// Feel free to modify this file to test your code

mod q1;
mod q2;
mod q3;
mod q4;

use q1::Series;

fn main() {
    println!("=== HW6: Statistical Analysis Library ===\n");

    // Uncomment and test as you complete each part

    // Part 1: Basic statistics
    // let data = Series::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]);
    // println!("Data: {:?}", data.data());
    // println!("Mean: {:?}", data.mean());
    // println!("Median: {:?}", data.median());
    // println!("Std dev: {:?}", data.std_dev());

    // Part 2: Transformations
    // let doubled = data.map(|x: f64| x * 2.0);
    // println!("Doubled: {:?}", doubled.data());

    // let normalized = data.normalize();
    // println!("Normalized: {:?}", normalized.map(|s| s.data()));

    // Part 3: Multiple series operations
    // let x = Series::new(vec![1.0, 2.0, 3.0]);
    // let y = Series::new(vec![2.0, 4.0, 6.0]);
    // let corr = q3::pearson_correlation(&x, &y);
    // println!("Correlation: {:?}", corr);

    // Part 4: Distributions
    // use q4::{Distribution, Uniform, Normal};
    // let uniform = Uniform::new(0.0, 10.0);
    // let samples = uniform.sample_n(5);
    // println!("Uniform samples: {:?}", samples.data());

    println!("\nRun 'cargo test' to check your implementations!");
}
