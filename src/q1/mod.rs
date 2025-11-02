// Q1: Data Structures & Descriptive Statistics
// Topics: structs, generics, trait bounds, ownership, methods

use std::fmt::Display;

/// A generic data series for statistical analysis
/// Wraps a Vec<T> and provides statistical methods
#[derive(Debug, Clone, PartialEq)]
pub struct Series<T> {
    data: Vec<T>,
}

/// Trait for types that can be used in statistical calculations
/// Requires conversion to f64 for numerical operations
pub trait Numeric: Copy + PartialOrd + Display {
    fn to_f64(self) -> f64;
}

// TODO: Implement Numeric for common numeric types (i32, i64, f32, f64, usize)
// Each implementation should convert the value to f64

impl Numeric for i32 {
    fn to_f64(self) -> f64 {
        todo!()
    }
}

impl Numeric for i64 {
    fn to_f64(self) -> f64 {
        todo!()
    }
}

impl Numeric for f32 {
    fn to_f64(self) -> f64 {
        todo!()
    }
}

impl Numeric for f64 {
    fn to_f64(self) -> f64 {
        todo!()
    }
}

impl Numeric for usize {
    fn to_f64(self) -> f64 {
        todo!()
    }
}

impl<T: Numeric> Series<T> {
    /// Create a new Series from a vector
    pub fn new(data: Vec<T>) -> Self {
        todo!()
    }

    /// Create a Series from a slice
    #[allow(dead_code)]
    pub fn from_slice(slice: &[T]) -> Self {
        todo!()
    }

    /// Get the length of the series
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Check if the series is empty
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Get a reference to the underlying data
    pub fn data(&self) -> &[T] {
        todo!()
    }

    /// Calculate the mean (average) of the series
    /// Returns None if the series is empty
    pub fn mean(&self) -> Option<f64> {
        todo!("Sum all values and divide by count")
    }

    /// Calculate the median of the series
    /// Returns None if the series is empty
    pub fn median(&self) -> Option<f64> {
        todo!("Sort values and find the middle element(s)")
    }

    /// Calculate the variance of the series
    /// Uses the sample variance formula (dividing by n-1)
    /// Returns None if the series has fewer than 2 elements
    pub fn variance(&self) -> Option<f64> {
        todo!("Calculate sum of squared deviations from mean, divide by n-1")
    }

    /// Calculate the standard deviation of the series
    /// Returns None if the series has fewer than 2 elements
    pub fn std_dev(&self) -> Option<f64> {
        todo!("Square root of variance")
    }

    /// Find the minimum value in the series
    /// Returns None if the series is empty
    pub fn min(&self) -> Option<T> {
        todo!()
    }

    /// Find the maximum value in the series
    /// Returns None if the series is empty
    pub fn max(&self) -> Option<T> {
        todo!()
    }

    /// Calculate the sum of all values in the series
    #[allow(dead_code)]
    pub fn sum(&self) -> f64 {
        todo!()
    }

    /// Get a reference to an element at the given index
    /// Returns None if index is out of bounds
    pub fn get(&self, index: usize) -> Option<&T> {
        todo!()
    }
}

// Display implementation for pretty printing
impl<T: Numeric> Display for Series<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!("Format as: Series([elem1, elem2, ...])")
    }
}

#[cfg(test)]
mod tests;
