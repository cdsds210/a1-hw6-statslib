use super::*;

#[test]
fn test_uniform_creation() {
    let u = Uniform::new(0.0, 1.0);
    assert_eq!(u.mean(), 0.5);
    assert!((u.variance() - 1.0 / 12.0).abs() < 0.0001);
    assert!((u.std_dev() - (1.0 / 12.0_f64).sqrt()).abs() < 0.0001);
}

#[test]
#[should_panic(expected = "min must be less than max")]
fn test_uniform_invalid() {
    let _u = Uniform::new(5.0, 5.0);
}

#[test]
fn test_uniform_sample() {
    let u = Uniform::new(0.0, 10.0);

    // Sample multiple times and check they're in range
    for _ in 0..100 {
        let sample = u.sample();
        assert!(sample >= 0.0 && sample < 10.0);
    }
}

#[test]
fn test_uniform_sample_n() {
    let u = Uniform::new(-5.0, 5.0);
    let samples = u.sample_n(100);

    assert_eq!(samples.len(), 100);

    // All samples should be in range
    for &val in samples.data() {
        assert!(val >= -5.0 && val < 5.0);
    }

    // Mean should be approximately 0
    let mean = samples.mean().unwrap();
    assert!(mean.abs() < 1.0); // Allow some variance
}

#[test]
fn test_normal_creation() {
    let n = Normal::new(10.0, 2.0);
    assert_eq!(n.mean(), 10.0);
    assert_eq!(n.variance(), 4.0);
    assert_eq!(n.std_dev(), 2.0);

    let standard = Normal::standard();
    assert_eq!(standard.mean(), 0.0);
    assert_eq!(standard.std_dev(), 1.0);
}

#[test]
#[should_panic(expected = "std_dev must be positive")]
fn test_normal_invalid() {
    let _n = Normal::new(0.0, 0.0);
}

#[test]
fn test_normal_sample() {
    let n = Normal::new(50.0, 10.0);
    let samples = n.sample_n(1000);

    assert_eq!(samples.len(), 1000);

    // Mean should be approximately 50
    let mean = samples.mean().unwrap();
    assert!((mean - 50.0).abs() < 2.0);

    // Std dev should be approximately 10
    let std = samples.std_dev().unwrap();
    assert!((std - 10.0).abs() < 2.0);
}

#[test]
fn test_standard_normal() {
    let n = Normal::standard();
    let samples = n.sample_n(1000);

    let mean = samples.mean().unwrap();
    let std = samples.std_dev().unwrap();

    // Should be close to 0 and 1
    assert!(mean.abs() < 0.2);
    assert!((std - 1.0).abs() < 0.2);
}

#[test]
fn test_bernoulli_creation() {
    let b = Bernoulli::new(0.3);
    assert_eq!(b.mean(), 0.3);
    assert!((b.variance() - 0.21).abs() < 0.0001); // 0.3 * 0.7 = 0.21
}

#[test]
#[should_panic(expected = "p must be between 0 and 1")]
fn test_bernoulli_invalid() {
    let _b = Bernoulli::new(1.5);
}

#[test]
fn test_bernoulli_sample() {
    let b = Bernoulli::new(0.7);
    let samples = b.sample_n(1000);

    // All samples should be 0 or 1
    for &val in samples.data() {
        assert!(val == 0.0 || val == 1.0);
    }

    // Mean should be approximately 0.7
    let mean = samples.mean().unwrap();
    assert!((mean - 0.7).abs() < 0.1);
}

#[test]
fn test_sample_with_replacement() {
    let s = Series::new(vec![1, 2, 3, 4, 5]);

    let sample = sample_with_replacement(&s, 10);
    assert_eq!(sample.len(), 10);

    // All samples should be from original series
    for &val in sample.data() {
        assert!((1..=5).contains(&val));
    }

    // With replacement, we might see duplicates
    // Just check we got 10 samples
    assert_eq!(sample.len(), 10);
}

#[test]
fn test_sample_without_replacement() {
    let s = Series::new(vec![1, 2, 3, 4, 5]);

    // Sample all elements
    let sample = sample_without_replacement(&s, 5).unwrap();
    assert_eq!(sample.len(), 5);

    // Should contain all elements (in some order)
    let mut sorted = sample.data().to_vec();
    sorted.sort();
    assert_eq!(sorted, vec![1, 2, 3, 4, 5]);

    // Sample subset
    let sample2 = sample_without_replacement(&s, 3).unwrap();
    assert_eq!(sample2.len(), 3);

    // All samples should be from original series and unique
    let mut unique = sample2.data().to_vec();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 3);
}

#[test]
fn test_sample_without_replacement_too_many() {
    let s = Series::new(vec![1, 2, 3]);
    let result = sample_without_replacement(&s, 5);
    assert!(result.is_none());
}

#[test]
fn test_bootstrap() {
    let s = Series::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]);

    let bootstrap_samples = bootstrap(&s, 10, 5);
    assert_eq!(bootstrap_samples.len(), 10);

    for sample in &bootstrap_samples {
        assert_eq!(sample.len(), 5);
        // All values should be from original series
        for &val in sample.data() {
            assert!((1.0..=5.0).contains(&val));
        }
    }
}

#[test]
fn test_bootstrap_ci_mean() {
    let s = Series::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]);

    let ci = bootstrap_ci_mean(&s, 1000, 0.95);
    assert!(ci.is_some());

    let (lower, upper) = ci.unwrap();
    assert!(lower < upper);

    // True mean is 3.0, CI should contain it
    let true_mean = s.mean().unwrap();
    assert!(lower <= true_mean && true_mean <= upper);

    // Test with higher confidence level (wider interval)
    let ci99 = bootstrap_ci_mean(&s, 1000, 0.99).unwrap();
    let (lower99, upper99) = ci99;

    // 99% CI should be wider than 95% CI (generally)
    // Note: Due to randomness, this might occasionally fail
    // but should pass most of the time
    let width95 = upper - lower;
    let width99 = upper99 - lower99;
    assert!(width99 >= width95 * 0.8); // Allow some flexibility
}

#[test]
fn test_bootstrap_ci_edge_cases() {
    // Empty series
    let empty: Series<f64> = Series::new(vec![]);
    assert!(bootstrap_ci_mean(&empty, 100, 0.95).is_none());

    // Invalid confidence level
    let s = Series::new(vec![1.0, 2.0, 3.0]);
    assert!(bootstrap_ci_mean(&s, 100, 1.5).is_none());
    assert!(bootstrap_ci_mean(&s, 100, -0.1).is_none());
}

#[test]
fn test_shuffle() {
    let s = Series::new(vec![1, 2, 3, 4, 5]);
    let shuffled = shuffle(&s);

    assert_eq!(shuffled.len(), 5);

    // Should contain all the same elements
    let mut original = s.data().to_vec();
    let mut shuffled_sorted = shuffled.data().to_vec();

    original.sort();
    shuffled_sorted.sort();

    assert_eq!(original, shuffled_sorted);
}

#[test]
fn test_shuffle_is_random() {
    let s = Series::new(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

    // Shuffle multiple times - they should not all be the same
    let shuffled1 = shuffle(&s);
    let shuffled2 = shuffle(&s);

    // Very unlikely that two shuffles are identical
    // (though technically possible)
    let same = shuffled1.data() == shuffled2.data();
    if !same {
        // This is the expected case
        assert!(true);
    } else {
        // If they are the same, shuffle a few more times
        let shuffled3 = shuffle(&s);
        let shuffled4 = shuffle(&s);
        // At least one should be different
        assert!(shuffled1.data() != shuffled3.data() || shuffled1.data() != shuffled4.data());
    }
}

#[test]
fn test_sample_n_consistency() {
    let u = Uniform::new(0.0, 10.0);

    let samples1 = u.sample_n(5);
    let samples2 = u.sample_n(5);

    // Should be the same length
    assert_eq!(samples1.len(), samples2.len());

    // But different values (with very high probability)
    assert_ne!(samples1.data(), samples2.data());
}
