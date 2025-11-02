// Q4: Statistical Distributions & Sampling
// Topics: traits, trait implementations, modules, random number generation

use crate::q1::{Numeric, Series};
use rand::seq::SliceRandom;
use rand::Rng;

/// Trait for probability distributions
/// All distributions must be able to generate random samples
pub trait Distribution {
    /// Generate a single random sample from the distribution
    fn sample(&self) -> f64;

    /// Generate n random samples from the distribution
    fn sample_n(&self, n: usize) -> Series<f64> {
        todo!("Generate n samples")
    }

    /// Get the mean (expected value) of the distribution
    fn mean(&self) -> f64;

    /// Get the variance of the distribution
    fn variance(&self) -> f64;

    /// Get the standard deviation of the distribution
    fn std_dev(&self) -> f64 {
        todo!("√variance")
    }
}

/// Uniform distribution over [min, max)
pub struct Uniform {
    min: f64,
    max: f64,
}

impl Uniform {
    /// Create a new uniform distribution
    /// Panics if min >= max
    pub fn new(min: f64, max: f64) -> Self {
        todo!()
    }
}

impl Distribution for Uniform {
    fn sample(&self) -> f64 {
        todo!("Random value in [min, max)")
    }

    fn mean(&self) -> f64 {
        todo!("(min + max) / 2")
    }

    fn variance(&self) -> f64 {
        todo!("(max - min)² / 12")
    }
}

/// Normal (Gaussian) distribution with given mean and standard deviation
pub struct Normal {
    mean_val: f64,
    std_dev_val: f64,
}

impl Normal {
    /// Create a new normal distribution
    /// Panics if std_dev <= 0
    pub fn new(mean: f64, std_dev: f64) -> Self {
        todo!()
    }

    /// Standard normal distribution (mean=0, std_dev=1)
    #[allow(dead_code)]
    pub fn standard() -> Self {
        todo!()
    }
}

impl Distribution for Normal {
    fn sample(&self) -> f64 {
        todo!("Use Box-Muller transform")
    }

    fn mean(&self) -> f64 {
        todo!()
    }

    fn variance(&self) -> f64 {
        todo!()
    }
}

/// Bernoulli distribution (coin flip)
/// Returns 1.0 with probability p, 0.0 with probability (1-p)
pub struct Bernoulli {
    p: f64,
}

impl Bernoulli {
    /// Create a new Bernoulli distribution
    /// Panics if p is not in [0, 1]
    pub fn new(p: f64) -> Self {
        todo!()
    }
}

impl Distribution for Bernoulli {
    fn sample(&self) -> f64 {
        todo!("1.0 with probability p, 0.0 otherwise")
    }

    fn mean(&self) -> f64 {
        todo!()
    }

    fn variance(&self) -> f64 {
        todo!("p * (1 - p)")
    }
}

/// Sample from a series with replacement
/// Each element has an equal probability of being selected
/// Elements can be selected multiple times
pub fn sample_with_replacement<T: Numeric>(series: &Series<T>, n: usize) -> Series<T> {
    todo!("Pick n random elements (repeats allowed)")
}

/// Sample from a series without replacement
/// Each element can be selected at most once
/// Returns None if n > series.len()
pub fn sample_without_replacement<T: Numeric>(series: &Series<T>, n: usize) -> Option<Series<T>> {
    todo!("Pick n unique random elements")
}

/// Bootstrap resampling
/// Generate bootstrap samples by sampling with replacement
/// Returns a vector of Series, each containing a bootstrap sample
pub fn bootstrap<T: Numeric>(
    series: &Series<T>,
    n_samples: usize,
    sample_size: usize,
) -> Vec<Series<T>> {
    todo!("Generate n_samples bootstrap samples")
}

/// Calculate bootstrap confidence interval for the mean
/// Returns (lower_bound, upper_bound) for the given confidence level
/// confidence_level should be between 0 and 1 (e.g., 0.95 for 95% CI)
pub fn bootstrap_ci_mean<T: Numeric>(
    series: &Series<T>,
    n_bootstrap: usize,
    confidence_level: f64,
) -> Option<(f64, f64)> {
    todo!("Bootstrap CI using percentile method")
}

/// Shuffle a series (random permutation)
/// Returns a new series with elements in random order
#[allow(dead_code)]
pub fn shuffle<T: Numeric>(series: &Series<T>) -> Series<T> {
    todo!("Random permutation of elements")
}

#[cfg(test)]
mod tests;
