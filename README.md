# HW6 - Statistical Analysis Library (`statslib`)

## Overview

In this homework, you will build a practical statistical analysis library that provides essential data science functionality. This assignment will give you extensive practice with **generics**, **traits**, **iterators**, **closures**, **lifetimes**, and **modules** - advanced Rust concepts that enable writing flexible, reusable, and efficient code.

This 2-week assignment is structured in four parts that build upon each other:
- **Part 1**: Data structures & descriptive statistics (structs, generics, trait bounds)
- **Part 2**: Data transformations & iterators (iterators, closures, method chaining)
- **Part 3**: Multiple series operations (lifetimes, borrowing, error handling)
- **Part 4**: Statistical distributions & sampling (traits, trait implementations, modules)

> **Note**: This library will be extended in HW7 with hash-based data structures and Python FFI bindings, making it a reusable tool for your future data science work!

> Reminder: Homeworks are a great opportunity to learn and practice Rust. They
> are also a great study tool for the exams _if you make an earnest attempt
> to complete them without AI assistance._

## AI Use Statement

> IMPORTANT: You must fill out the AI use statement below. If you
> are unsure of the acceptable use policy, please consult the
> course syllabus.

Which of the following best reflects your use of AI in this assignment?

- [ ] I used AI to help me understand the assignment
- [ ] I used AI to explain concepts to me
- [ ] I used AI to autocomplete lines of code
- [ ] I used AI to help me write code
- [ ] I used AI to help me debug my code

Which AI tools did you use?

_Answer here_

## Learning Objectives

By completing this assignment, you will:
- Define generic structs with trait bounds
- Create and implement custom traits
- Use iterators and iterator adaptors effectively
- Write closures with different capture modes
- Understand and apply lifetime annotations
- Implement traits for multiple types
- Organize code into modules
- Handle errors with `Result` and `Option`
- Implement mathematical algorithms in Rust

## Getting Started

1. Accept the assignment (you are here!)
2. Clone your repo locally - remember to use the HTTPS or SSH link corresponding to how you authenticated!

```bash
git clone <your-repo-url>
```

3. Open in VS Code (or your editor of choice) to get started

```bash
cd <repo-name>-yourname
code .
```

4. Complete the functions as described in the assignment below.
   You can write your own checks and tests in `main.rs`.

5. Check that your code works by running:

```bash
cargo test
```

6. When you're ready, push your changes back to GitHub:

```bash
git add .
git commit -m "Completed Part 1"
git push origin main
```

Once you push to `main`, your submission is considered complete. You can push again before the deadline if you make updates.

## Dependencies

This assignment uses the `rand` crate for random number generation in Part 4. It's already included in `Cargo.toml`:

```toml
[dependencies]
rand = "0.9.2"
```

## Part 1: Data Structures & Descriptive Statistics

### Overview

In Part 1, you'll create the core `Series<T>` data structure and implement fundamental statistical functions. This part focuses on generics, trait bounds, and basic statistical computations.

You can test your code in Part 1 by running `cargo test q1`.

**Location:** Implement these in `src/q1/mod.rs`

### The `Numeric` Trait

You'll work with a custom trait that represents types suitable for statistical calculations:

```rust
pub trait Numeric: Copy + PartialOrd + Display {
    fn to_f64(self) -> f64;
}
```

Implement this trait for: `i32`, `i64`, `f32`, `f64`, `usize`

### The `Series<T>` Struct

Define a generic series structure:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Series<T> {
    data: Vec<T>,
}
```

### Functions to Implement

#### Constructor Methods
1. **`new(data: Vec<T>) -> Self`**
   - Creates a new Series from a vector

2. **`from_slice(slice: &[T]) -> Self`**
   - Creates a Series from a slice (requires cloning the data)

#### Basic Accessors
3. **`len(&self) -> usize`**
   - Returns the number of elements

4. **`is_empty(&self) -> bool`**
   - Returns true if the series has no elements

5. **`data(&self) -> &[T]`**
   - Returns a slice reference to the underlying data

6. **`get(&self, index: usize) -> Option<&T>`**
   - Gets a reference to an element at the given index

#### Statistical Functions
7. **`mean(&self) -> Option<f64>`**
   - Calculates the arithmetic mean
   - Returns `None` if the series is empty

8. **`median(&self) -> Option<f64>`**
   - Calculates the median value
   - For even-length series, returns the average of the two middle values
   - Returns `None` if the series is empty
   - **Hint**: You'll need to sort the data to find the median

9. **`variance(&self) -> Option<f64>`**
   - Calculates sample variance: `Σ(x - mean)² / (n - 1)`
   - Returns `None` if series has fewer than 2 elements

10. **`std_dev(&self) -> Option<f64>`**
    - Calculates standard deviation (square root of variance)
    - Returns `None` if series has fewer than 2 elements

11. **`min(&self) -> Option<T>`**
    - Finds the minimum value
    - Returns `None` if empty

12. **`max(&self) -> Option<T>`**
    - Finds the maximum value
    - Returns `None` if empty

13. **`sum(&self) -> f64`**
    - Calculates the sum of all values
    - Returns 0.0 for empty series

### Display Implementation

Implement `Display` for `Series<T>` to pretty-print the series:
- Show first 5 elements if the series has more than 10 elements
- Add "... (N more)" if truncated
- Format: `Series([1, 2, 3, 4, 5, ... (5 more)])`

### Example Usage

```rust
let scores = Series::new(vec![85.5, 92.0, 78.5, 95.0, 88.0]);
println!("Mean: {:.2}", scores.mean().unwrap());
println!("Median: {:.2}", scores.median().unwrap());
println!("Std dev: {:.2}", scores.std_dev().unwrap());
```

---

## Part 2: Data Transformations & Iterators

### Overview

In Part 2, you'll add transformation and iterator-based methods to the `Series` struct. This part focuses on closures, iterators, and functional programming patterns in Rust.

You can test your code in Part 2 by running `cargo test q2`.

**Location:** Implement these in `src/q2/mod.rs`

### Functions to Implement

#### Transformation Methods
1. **`map<F>(&self, f: F) -> Series<f64> where F: Fn(T) -> f64`**
   - Applies a function to each element
   - Returns a new `Series<f64>` with transformed values
   - Example: `series.map(|x| x * 2.0)`

2. **`filter<F>(&self, predicate: F) -> Series<T> where F: Fn(T) -> bool`**
   - Filters elements based on a predicate
   - Returns a new Series containing only elements that satisfy the predicate
   - Example: `series.filter(|x| x > 5.0)`

#### Normalization & Standardization
3. **`normalize(&self) -> Option<Series<f64>>`**
   - Scales values to [0, 1] range using: `(x - min) / (max - min)`
   - Returns `None` if empty or all values are the same

4. **`standardize(&self) -> Option<Series<f64>>`**
   - Z-score normalization: `(x - mean) / std_dev`
   - Returns `None` if series has fewer than 2 elements or std dev is zero

#### Rolling Window Operations
5. **`rolling_sum(&self, window_size: usize) -> Option<Series<f64>>`**
   - Calculates rolling sum with given window size
   - Output length: `n - window_size + 1`
   - Returns `None` if window_size is 0 or greater than series length
   - **Hint**: Use the `windows()` method on slices

6. **`rolling_mean(&self, window_size: usize) -> Option<Series<f64>>`**
   - Calculates rolling mean with given window size
   - Similar to rolling_sum but divides by window size

#### Cumulative Operations
7. **`cumulative<F>(&self, initial: f64, f: F) -> Series<f64> where F: Fn(f64, T) -> f64`**
   - Generic cumulative operation
   - Applies function cumulatively: `result[i] = f(result[i-1], data[i])`

8. **`cumsum(&self) -> Series<f64>`**
   - Cumulative sum: `[1, 2, 3]` → `[1, 3, 6]`

9. **`cumprod(&self) -> Series<f64>`**
   - Cumulative product: `[1, 2, 3]` → `[1, 2, 6]`

#### Selection Methods
10. **`head(&self, n: usize) -> Series<T>`**
    - Returns first n elements

11. **`tail(&self, n: usize) -> Series<T>`**
    - Returns last n elements

#### Predicate Methods
12. **`count_where<F>(&self, predicate: F) -> usize where F: Fn(T) -> bool`**
    - Counts elements satisfying predicate

13. **`all<F>(&self, predicate: F) -> bool where F: Fn(T) -> bool`**
    - Returns true if all elements satisfy predicate

14. **`any<F>(&self, predicate: F) -> bool where F: Fn(T) -> bool`**
    - Returns true if any element satisfies predicate

### Example Usage

```rust
let data = Series::new(vec![1, 2, 3, 4, 5]);

// Map and filter
let doubled = data.map(|x: i32| x as f64 * 2.0);
let evens = data.filter(|x: i32| x % 2 == 0);

// Normalization
let normalized = data.normalize().unwrap();

// Rolling operations
let ma = data.rolling_mean(3).unwrap();

// Method chaining
let result = data.filter(|x: i32| x > 2).head(2);
```

---

## Part 3: Multiple Series Operations

### Overview

In Part 3, you'll implement functions that work with multiple series simultaneously. This part focuses on lifetimes, borrowing multiple references, and proper error handling.

You can test your code in Part 3 by running `cargo test q3`.

**Location:** Implement these in `src/q3/mod.rs`

### Error Type

Define a custom error type for multi-series operations:

```rust
#[derive(Debug, PartialEq)]
pub enum SeriesError {
    EmptySeries,
    LengthMismatch,
    InsufficientData,
    ZeroVariance,
}
```

Implement `Display` and `Error` traits for `SeriesError`.

### Functions to Implement

#### Correlation & Covariance
1. **`covariance<T, U>(series1: &Series<T>, series2: &Series<U>) -> Result<f64, SeriesError>`**
   - Calculates sample covariance: `Σ(x - x̄)(y - ȳ) / (n - 1)`
   - Returns error if:
     - Either series is empty
     - Series have different lengths
     - Fewer than 2 elements

2. **`pearson_correlation<T, U>(series1: &Series<T>, series2: &Series<U>) -> Result<f64, SeriesError>`**
   - Calculates Pearson correlation coefficient: `cov(X,Y) / (σ_X * σ_Y)`
   - Returns value between -1 and 1
   - Returns error if either series has zero variance

#### Element-wise Operations
3. **`add<T, U>(series1: &Series<T>, series2: &Series<U>) -> Result<Series<f64>, SeriesError>`**
   - Element-wise addition: `result[i] = series1[i] + series2[i]`

4. **`subtract<T, U>(series1: &Series<T>, series2: &Series<U>) -> Result<Series<f64>, SeriesError>`**
   - Element-wise subtraction: `result[i] = series1[i] - series2[i]`

5. **`multiply<T, U>(series1: &Series<T>, series2: &Series<U>) -> Result<Series<f64>, SeriesError>`**
   - Element-wise multiplication: `result[i] = series1[i] * series2[i]`

#### Vector Operations
6. **`dot_product<T, U>(series1: &Series<T>, series2: &Series<U>) -> Result<f64, SeriesError>`**
   - Calculates dot product: `Σ(x_i * y_i)`

7. **`euclidean_distance<T, U>(series1: &Series<T>, series2: &Series<U>) -> Result<f64, SeriesError>`**
   - Calculates Euclidean distance: `√(Σ(x_i - y_i)²)`

8. **`manhattan_distance<T, U>(series1: &Series<T>, series2: &Series<U>) -> Result<f64, SeriesError>`**
    - Calculates Manhattan distance: `Σ|x_i - y_i|`

### Example Usage

```rust
let x = Series::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]);
let y = Series::new(vec![2.0, 4.0, 6.0, 8.0, 10.0]);

let corr = pearson_correlation(&x, &y)?;
println!("Correlation: {:.4}", corr);

let sum = add(&x, &y)?;
println!("Sum: {:?}", sum.data());

let dist = euclidean_distance(&x, &y)?;
println!("Distance: {:.2}", dist);
```

---

## Part 4: Statistical Distributions & Sampling

### Overview

In Part 4, you'll implement probability distributions and sampling functions. This part focuses on traits, trait implementations, and the Rust module system.

You can test your code in Part 4 by running `cargo test q4`.

**Location:** Implement these in `src/q4/mod.rs`

### The `Distribution` Trait

Define a trait for probability distributions:

```rust
pub trait Distribution {
    fn sample(&self) -> f64;
    fn sample_n(&self, n: usize) -> Series<f64>;
    fn mean(&self) -> f64;
    fn variance(&self) -> f64;
    fn std_dev(&self) -> f64;
}
```

Provide default implementations for `sample_n` and `std_dev`.

**Note:** Each distribution type (Uniform, Normal, Bernoulli) will implement this trait, allowing you to call the same methods on different distribution types.

### Distribution Types to Implement

#### 1. Uniform Distribution
```rust
pub struct Uniform {
    min: f64,
    max: f64,
}
```

- **`new(min: f64, max: f64) -> Self`**
  - Panics if `min >= max`
- **Formulas:**
  - Mean: `(min + max) / 2`
  - Variance: `(max - min)² / 12`
  - Sampling: Use `rand::Rng::gen_range()`

#### 2. Normal Distribution
```rust
pub struct Normal {
    mean_val: f64,
    std_dev_val: f64,
}
```

- **`new(mean: f64, std_dev: f64) -> Self`**
  - Panics if `std_dev <= 0`
- **`standard() -> Self`**
  - Creates N(0, 1) distribution
- **Sampling:** Use Box-Muller transform:
  ```
  z = √(-2 ln(u1)) * cos(2π u2)
  ```
  where u1, u2 are uniform [0,1) random values

#### 3. Bernoulli Distribution
```rust
pub struct Bernoulli {
    p: f64,
}
```

- **`new(p: f64) -> Self`**
  - Panics if `p ∉ [0, 1]`
- **Formulas:**
  - Mean: `p`
  - Variance: `p(1-p)`
- **Sampling:** Return 1.0 with probability p, else 0.0

### Sampling Functions

1. **`sample_with_replacement<T>(series: &Series<T>, n: usize) -> Series<T>`**
   - Samples n elements with replacement
   - Elements can appear multiple times
   - **Hint**: Use `rand::Rng::gen_range()` for random indices

2. **`sample_without_replacement<T>(series: &Series<T>, n: usize) -> Option<Series<T>>`**
   - Samples n unique elements
   - Returns `None` if `n > series.len()`
   - **Hint**: Use `rand::seq::SliceRandom::shuffle()`

3. **`bootstrap<T>(series: &Series<T>, n_samples: usize, sample_size: usize) -> Vec<Series<T>>`**
   - Generates bootstrap samples (sampling with replacement)
   - Returns a vector of `n_samples` series, each of length `sample_size`

4. **`bootstrap_ci_mean<T>(series: &Series<T>, n_bootstrap: usize, confidence_level: f64) -> Option<(f64, f64)>`**
   - Calculates bootstrap confidence interval for the mean
   - Returns `(lower_bound, upper_bound)`
   - `confidence_level` should be in [0, 1] (e.g., 0.95 for 95% CI)
   - Returns `None` if series is empty or confidence_level is invalid

5. **`shuffle<T>(series: &Series<T>) -> Series<T>`**
   - Returns a new series with elements in random order
   - **Hint**: Use `rand::seq::SliceRandom::shuffle()`

### Example Usage

```rust
use hw6_statslib::q4::{Distribution, Normal, Uniform, Bernoulli};

// Create distributions
let uniform = Uniform::new(0.0, 10.0);
let normal = Normal::new(100.0, 15.0);
let coin = Bernoulli::new(0.5);

// Sample from distributions
let uniform_samples = uniform.sample_n(100);
let iq_scores = normal.sample_n(1000);
let flips = coin.sample_n(10);

// Bootstrap confidence interval
let data = Series::new(vec![23.0, 25.0, 28.0, 30.0, 32.0]);
let (lower, upper) = bootstrap_ci_mean(&data, 1000, 0.95).unwrap();
println!("95% CI: ({:.2}, {:.2})", lower, upper);
```

---

## Code Quality Requirements

This assignment includes automated code quality checks. Your code must:

1. **Pass clippy with no warnings:**
   ```bash
   cargo clippy -- -D warnings
   ```

2. **Be properly formatted:**
   ```bash
   cargo fmt -- --check
   ```

You can run both checks at once:
```bash
./check_quality.sh
```

### Common Clippy Issues

- Use `.is_multiple_of()` instead of `% 2 == 0`
- Avoid unnecessary `clone()` calls
- Use iterator methods instead of manual loops where appropriate
- Handle all `Result` and `Option` values

---

## Git Requirements

For this assignment, you should:

1. **Make at least 8 meaningful commits**
   - Check with: `bash .autograder/commit_count.sh 8`

2. **Use at least 4 different branches**
   - Good practice: create a branch for each part
   - Check with: `bash .autograder/branch_count.sh 4`

### Suggested Workflow

```bash
# Part 1
git checkout -b part1
# ... work on Part 1 ...
git commit -m "Implement Series struct and basic stats"
git checkout main
git merge part1

# Part 2
git checkout -b part2
# ... work on Part 2 ...
git commit -m "Add transformation methods"
git checkout main
git merge part2

# Part 3
git checkout -b part3
# ... work on Part 3 ...
git commit -m "Implement correlation functions"
git checkout main
git merge part3

# Part 4
git checkout -b part4
# ... work on Part 4 ...
git commit -m "Add distributions and sampling"
git checkout main
git merge part4
```

---

## Testing

### Running Tests

```bash
# All tests
cargo test

# Specific part
cargo test q1
cargo test q2
cargo test q3
cargo test q4

# Specific test
cargo test test_mean

# With output
cargo test -- --nocapture

# Quiet mode
cargo test -q
```

### Running the Demo

```bash
cargo run
```

This runs the demo program in `src/main.rs` which showcases all the functionality.

---

## Tips & Hints

### Part 1
- Use `.clone()` on the data when you need to sort it for median calculation
- Remember that `partial_cmp` returns an `Option` - use `.unwrap()` in the comparison function
- The `iter().map().sum()` pattern is very useful for calculating means and sums

### Part 2
- The `windows()` method on slices is perfect for rolling operations
- Closures can capture variables from their environment
- Iterator methods like `filter`, `map`, and `collect` are your friends
- Method chaining makes code more readable: `series.filter(...).head(5)`

### Part 3
- Functions that borrow multiple series need explicit lifetime annotations
- Use `zip()` to iterate over two series simultaneously
- `Result` uses `?` operator for clean error propagation
- Make helper functions private (no `pub`) if they're only used internally

### Part 4
- The `rand::thread_rng()` function gives you a random number generator
- Box-Muller transform: `z = sqrt(-2 * ln(u1)) * cos(2*PI*u2)`
- Each distribution struct implements the `Distribution` trait
- Bootstrap resampling: sample with replacement many times and analyze the distribution of statistics

### Debugging
- Use `dbg!()` macro to print values during development
- Add `#[test]` functions to test small pieces of functionality
- The `assert_eq!` macro is great for checking expected values

---

## Grading

Your submission will be graded on:

- **Functionality (80%)**: All tests must pass
  - Part 1: 17 tests
  - Part 2: 18 tests
  - Part 3: 15 tests
  - Part 4: 21 tests

- **Code Quality (10%)**:
  - Clippy passes with no warnings
  - Code is properly formatted

- **Git Usage (10%)**:
  - At least 8 commits
  - At least 3 branches

Total: 100 points

### List of Tests

| Name                                                  | Points | Description                                                        |
|-------------------------------------------------------|--------|--------------------------------------------------------------------|
| `test_clippy_passes`                                  | 2      | Code passes clippy lints with no warnings                          |
| `test_rustfmt_passes`                                 | 2      | Code is properly formatted according to Rust style guidelines      |
| `q1::tests::test_series_creation`                     | 1      | Q1: Creates Series from vec and slice                              |
| `q1::tests::test_empty_series`                        | 1      | Q1: Handles empty series correctly                                 |
| `q1::tests::test_mean`                                | 2      | Q1: Calculates mean correctly                                      |
| `q1::tests::test_median`                              | 2      | Q1: Calculates median correctly (odd and even length)              |
| `q1::tests::test_variance`                            | 2      | Q1: Calculates variance correctly                                  |
| `q1::tests::test_std_dev`                             | 2      | Q1: Calculates standard deviation correctly                        |
| `q1::tests::test_min_max`                             | 1      | Q1: Finds min and max values                                       |
| `q1::tests::test_sum`                                 | 1      | Q1: Calculates sum correctly                                       |
| `q1::tests::test_get`                                 | 1      | Q1: Gets element by index                                          |
| `q1::tests::test_different_numeric_types`             | 2      | Q1: Works with different numeric types (i32, i64, f32, f64, usize) |
| `q1::tests::test_series_clone`                        | 1      | Q1: Series can be cloned                                           |
| `q1::tests::test_data_access`                         | 1      | Q1: Accesses underlying data                                       |
| `q2::tests::test_map`                                 | 2      | Q2: Maps function over series                                      |
| `q2::tests::test_filter`                              | 2      | Q2: Filters series by predicate                                    |
| `q2::tests::test_normalize`                           | 2      | Q2: Normalizes series to [0, 1]                                    |
| `q2::tests::test_normalize_edge_cases`                | 1      | Q2: Handles normalize edge cases (empty, constant)                 |
| `q2::tests::test_standardize`                         | 2      | Q2: Standardizes series (z-score)                                  |
| `q2::tests::test_standardize_edge_cases`              | 1      | Q2: Handles standardize edge cases                                 |
| `q2::tests::test_rolling_sum`                         | 2      | Q2: Calculates rolling sum with window                             |
| `q2::tests::test_rolling_sum_edge_cases`              | 1      | Q2: Handles rolling sum edge cases                                 |
| `q2::tests::test_rolling_mean`                        | 2      | Q2: Calculates rolling mean with window                            |
| `q2::tests::test_cumsum`                              | 1      | Q2: Calculates cumulative sum                                      |
| `q2::tests::test_cumprod`                             | 1      | Q2: Calculates cumulative product                                  |
| `q2::tests::test_cumulative_custom`                   | 1      | Q2: Custom cumulative function                                     |
| `q2::tests::test_head`                                | 1      | Q2: Takes first n elements                                         |
| `q2::tests::test_tail`                                | 1      | Q2: Takes last n elements                                          |
| `q2::tests::test_count_where`                         | 1      | Q2: Counts elements matching predicate                             |
| `q2::tests::test_all`                                 | 1      | Q2: Checks if all elements satisfy predicate                       |
| `q2::tests::test_any`                                 | 1      | Q2: Checks if any element satisfies predicate                      |
| `q2::tests::test_method_chaining`                     | 2      | Q2: Methods can be chained together                                |
| `q3::tests::test_covariance`                          | 2      | Q3: Calculates covariance between series                           |
| `q3::tests::test_covariance_errors`                   | 1      | Q3: Handles covariance error cases                                 |
| `q3::tests::test_pearson_correlation`                 | 2      | Q3: Calculates Pearson correlation                                 |
| `q3::tests::test_pearson_correlation_errors`          | 1      | Q3: Handles Pearson correlation errors                             |
| `q3::tests::test_rank_transform`                      | 2      | Q3: Transforms series to ranks                                     |
| `q3::tests::test_spearman_correlation`                | 2      | Q3: Calculates Spearman rank correlation                           |
| `q3::tests::test_add`                                 | 1      | Q3: Element-wise addition of series                                |
| `q3::tests::test_add_error`                           | 1      | Q3: Handles add error (length mismatch)                            |
| `q3::tests::test_subtract`                            | 1      | Q3: Element-wise subtraction of series                             |
| `q3::tests::test_multiply`                            | 1      | Q3: Element-wise multiplication of series                          |
| `q3::tests::test_dot_product`                         | 2      | Q3: Calculates dot product of series                               |
| `q3::tests::test_euclidean_distance`                  | 1      | Q3: Calculates Euclidean distance                                  |
| `q3::tests::test_manhattan_distance`                  | 1      | Q3: Calculates Manhattan distance                                  |
| `q3::tests::test_multiple_series_different_types`     | 1      | Q3: Works with different numeric types across series               |
| `q3::tests::test_error_display`                       | 1      | Q3: Error types display correctly                                  |
| `q4::tests::test_uniform_creation`                    | 1      | Q4: Creates uniform distribution correctly                         |
| `q4::tests::test_uniform_invalid`                     | 1      | Q4: Panics on invalid uniform parameters                           |
| `q4::tests::test_uniform_sample`                      | 1      | Q4: Samples from uniform distribution in correct range             |
| `q4::tests::test_uniform_sample_n`                    | 1      | Q4: Generates n uniform samples                                    |
| `q4::tests::test_normal_creation`                     | 1      | Q4: Creates normal distribution correctly                          |
| `q4::tests::test_normal_invalid`                      | 1      | Q4: Panics on invalid normal parameters                            |
| `q4::tests::test_normal_sample`                       | 2      | Q4: Normal samples have correct mean and std dev                   |
| `q4::tests::test_standard_normal`                     | 1      | Q4: Standard normal (mean=0, std=1) works correctly                |
| `q4::tests::test_bernoulli_creation`                  | 1      | Q4: Creates Bernoulli distribution correctly                       |
| `q4::tests::test_bernoulli_invalid`                   | 1      | Q4: Panics on invalid Bernoulli parameter                          |
| `q4::tests::test_bernoulli_sample`                    | 1      | Q4: Bernoulli samples are 0 or 1                                   |
| `q4::tests::test_sample_with_replacement`             | 1      | Q4: Samples with replacement from series                           |
| `q4::tests::test_sample_without_replacement`          | 2      | Q4: Samples without replacement from series                        |
| `q4::tests::test_sample_without_replacement_too_many` | 1      | Q4: Handles sampling too many elements                             |
| `q4::tests::test_bootstrap`                           | 2      | Q4: Generates bootstrap samples                                    |
| `q4::tests::test_bootstrap_ci_mean`                   | 2      | Q4: Calculates bootstrap confidence interval                       |
| `q4::tests::test_bootstrap_ci_edge_cases`             | 1      | Q4: Handles bootstrap CI edge cases                                |
| `q4::tests::test_shuffle`                             | 1      | Q4: Shuffles series correctly                                      |
| `q4::tests::test_shuffle_is_random`                   | 1      | Q4: Shuffle produces random results                                |
| `q4::tests::test_sample_n_consistency`                | 1      | Q4: sample_n generates correct number of samples                   |



---

## Common Errors

### "Cannot find module `q1`"
Make sure `src/main.rs` declares the modules:
```rust
mod q1;
mod q2;
mod q3;
mod q4;
```

### "Type `Series<f64>` doesn't implement `PartialEq`"
Add `PartialEq` to the derive macro:
```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Series<T> { ... }
```

### "Method `to_f64` not found"
Make sure you're using the `Numeric` trait bound and importing it:
```rust
use crate::q1::Numeric;
```

### Clippy: "manual implementation of `.is_multiple_of()`"
Replace `x % 2 == 0` with `x.is_multiple_of(2)`.

---

## Resources

- [Rust Book - Generics](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [Rust Book - Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Rust Book - Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Rust by Example - Closures](https://doc.rust-lang.org/rust-by-example/fn/closures.html)
- [Iterator Documentation](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
- [rand Crate Documentation](https://docs.rs/rand/)

---

## Looking Ahead to HW7

In HW7, you'll extend this library with features like:
- `FrequencyTable` using `HashMap` for categorical data analysis
- Hypothesis testing (t-tests, chi-square)
- Time series analysis using `VecDeque`
- Python bindings using PyO3

The work you do in HW6 will be the foundation for HW7, so take time to understand these concepts thoroughly!

---

## Need Help?

- Office hours: Check course calendar
- Piazza: Post questions (but not solution code)
- Debugging: Use `cargo test`

Good luck! 🦀
