// Q3: Multiple Series Operations
// Topics: lifetimes, borrowing multiple series, error handling with Result

use crate::q1::{Numeric, Series};

/// Error type for multi-series operations
#[derive(Debug, PartialEq)]
pub enum SeriesError {
    EmptySeries,
    LengthMismatch,
    InsufficientData,
    ZeroVariance,
}

impl std::fmt::Display for SeriesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!("Return error message for each variant")
    }
}

impl std::error::Error for SeriesError {}

/// Calculate the covariance between two series
/// Covariance measures how two variables change together
/// Returns an error if series are empty, have different lengths, or have < 2 elements
pub fn covariance<T: Numeric, U: Numeric>(
    series1: &Series<T>,
    series2: &Series<U>,
) -> Result<f64, SeriesError> {
    todo!("Σ(x - x̄)(y - ȳ) / (n - 1)")
}

/// Calculate Pearson correlation coefficient between two series
/// Measures the linear relationship between two variables
/// Returns a value between -1 and 1:
///   1 = perfect positive correlation
///   0 = no correlation
///  -1 = perfect negative correlation
pub fn pearson_correlation<T: Numeric, U: Numeric>(
    series1: &Series<T>,
    series2: &Series<U>,
) -> Result<f64, SeriesError> {
    todo!("covariance / (std_dev1 * std_dev2)")
}

/// Element-wise addition of two series
/// Returns a new series where result[i] = series1[i] + series2[i]
pub fn add<T: Numeric, U: Numeric>(
    series1: &Series<T>,
    series2: &Series<U>,
) -> Result<Series<f64>, SeriesError> {
    todo!("Element-wise addition")
}

/// Element-wise subtraction of two series
/// Returns a new series where result[i] = series1[i] - series2[i]
#[allow(dead_code)]
pub fn subtract<T: Numeric, U: Numeric>(
    series1: &Series<T>,
    series2: &Series<U>,
) -> Result<Series<f64>, SeriesError> {
    todo!("Element-wise subtraction")
}

/// Element-wise multiplication of two series
/// Returns a new series where result[i] = series1[i] * series2[i]
pub fn multiply<T: Numeric, U: Numeric>(
    series1: &Series<T>,
    series2: &Series<U>,
) -> Result<Series<f64>, SeriesError> {
    todo!("Element-wise multiplication")
}

/// Dot product of two series
/// Returns the sum of element-wise products
pub fn dot_product<T: Numeric, U: Numeric>(
    series1: &Series<T>,
    series2: &Series<U>,
) -> Result<f64, SeriesError> {
    todo!("Σ(x_i * y_i)")
}

/// Calculate the Euclidean distance between two series
pub fn euclidean_distance<T: Numeric, U: Numeric>(
    series1: &Series<T>,
    series2: &Series<U>,
) -> Result<f64, SeriesError> {
    todo!("√(Σ(x_i - y_i)²)")
}

/// Calculate the Manhattan distance between two series
pub fn manhattan_distance<T: Numeric, U: Numeric>(
    series1: &Series<T>,
    series2: &Series<U>,
) -> Result<f64, SeriesError> {
    todo!("Σ|x_i - y_i|")
}

#[cfg(test)]
mod tests;
