// Q2: Data Transformations & Iterators
// Topics: iterators, closures, method chaining, slices

use crate::q1::{Numeric, Series};

impl<T: Numeric> Series<T> {
    /// Apply a transformation function to each element
    /// Returns a new Series with transformed values
    pub fn map<F>(&self, f: F) -> Series<f64>
    where
        F: Fn(T) -> f64,
    {
        todo!("Apply function f to each element")
    }

    /// Filter elements based on a predicate
    /// Returns a new Series containing only elements that satisfy the predicate
    pub fn filter<F>(&self, predicate: F) -> Series<T>
    where
        F: Fn(T) -> bool,
    {
        todo!("Keep only elements where predicate returns true")
    }

    /// Normalize the series to the range [0, 1]
    /// Formula: (x - min) / (max - min)
    /// Returns None if the series is empty or all values are the same
    pub fn normalize(&self) -> Option<Series<f64>> {
        todo!("Scale values to [0, 1] using min-max normalization")
    }

    /// Standardize the series (z-score normalization)
    /// Formula: (x - mean) / std_dev
    /// Returns None if the series has fewer than 2 elements
    #[allow(dead_code)]
    pub fn standardize(&self) -> Option<Series<f64>> {
        todo!("Transform to z-scores: (x - mean) / std_dev")
    }

    /// Calculate rolling (moving) sum with a given window size
    /// Returns a new Series where each element is the sum of the window
    /// The output series will have length (n - window_size + 1)
    #[allow(dead_code)]
    pub fn rolling_sum(&self, window_size: usize) -> Option<Series<f64>> {
        todo!("Sum of sliding windows")
    }

    /// Calculate rolling (moving) mean with a given window size
    /// Returns a new Series where each element is the average of the window
    /// The output series will have length (n - window_size + 1)
    pub fn rolling_mean(&self, window_size: usize) -> Option<Series<f64>> {
        todo!("Average of sliding windows")
    }

    /// Apply a function cumulatively to the elements
    /// Returns a new Series of cumulative results
    pub fn cumulative<F>(&self, initial: f64, f: F) -> Series<f64>
    where
        F: Fn(f64, T) -> f64,
    {
        todo!("Apply f repeatedly, accumulating results")
    }

    /// Calculate cumulative sum
    pub fn cumsum(&self) -> Series<f64> {
        todo!("Running total at each position")
    }

    /// Calculate cumulative product
    #[allow(dead_code)]
    pub fn cumprod(&self) -> Series<f64> {
        todo!("Running product at each position")
    }

    /// Take the first n elements
    /// Returns a new Series with at most n elements
    #[allow(dead_code)]
    pub fn head(&self, n: usize) -> Series<T> {
        todo!()
    }

    /// Take the last n elements
    /// Returns a new Series with at most n elements
    #[allow(dead_code)]
    pub fn tail(&self, n: usize) -> Series<T> {
        todo!()
    }

    /// Count elements that satisfy a predicate
    #[allow(dead_code)]
    pub fn count_where<F>(&self, predicate: F) -> usize
    where
        F: Fn(T) -> bool,
    {
        todo!()
    }

    /// Check if all elements satisfy a predicate
    #[allow(dead_code)]
    pub fn all<F>(&self, predicate: F) -> bool
    where
        F: Fn(T) -> bool,
    {
        todo!()
    }

    /// Check if any element satisfies a predicate
    #[allow(dead_code)]
    pub fn any<F>(&self, predicate: F) -> bool
    where
        F: Fn(T) -> bool,
    {
        todo!()
    }
}

#[cfg(test)]
mod tests;
