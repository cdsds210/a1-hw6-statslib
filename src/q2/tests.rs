use super::*;

#[test]
fn test_map() {
    let s = Series::new(vec![1, 2, 3, 4, 5]);

    // Square each element
    let squared = s.map(|x| x.to_f64() * x.to_f64());
    assert_eq!(squared.data(), &[1.0, 4.0, 9.0, 16.0, 25.0]);

    // Double each element
    let doubled = s.map(|x| x.to_f64() * 2.0);
    assert_eq!(doubled.data(), &[2.0, 4.0, 6.0, 8.0, 10.0]);
}

#[test]
fn test_filter() {
    let s = Series::new(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

    // Filter even numbers
    let evens = s.filter(|x| x.to_f64() as i32 % 2 == 0);
    assert_eq!(evens.data(), &[2, 4, 6, 8, 10]);

    // Filter numbers greater than 5
    let greater_than_five = s.filter(|x| x.to_f64() > 5.0);
    assert_eq!(greater_than_five.data(), &[6, 7, 8, 9, 10]);
}

#[test]
fn test_normalize() {
    let s = Series::new(vec![0.0, 5.0, 10.0]);
    let normalized = s.normalize().unwrap();

    assert_eq!(normalized.data(), &[0.0, 0.5, 1.0]);

    // Test with different range
    let s2 = Series::new(vec![10, 20, 30, 40]);
    let norm2 = s2.normalize().unwrap();
    assert_eq!(norm2.data(), &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]);
}

#[test]
fn test_normalize_edge_cases() {
    // Empty series
    let s1: Series<f64> = Series::new(vec![]);
    assert!(s1.normalize().is_none());

    // All same values
    let s2 = Series::new(vec![5.0, 5.0, 5.0]);
    assert!(s2.normalize().is_none());

    // Single element
    let s3 = Series::new(vec![42.0]);
    assert!(s3.normalize().is_none());
}

#[test]
fn test_standardize() {
    let s = Series::new(vec![2.0, 4.0, 6.0, 8.0]);
    let standardized = s.standardize().unwrap();

    // After standardization, mean should be ~0 and std_dev should be ~1
    let mean = standardized.mean().unwrap();
    let std = standardized.std_dev().unwrap();

    assert!((mean - 0.0).abs() < 0.0001);
    assert!((std - 1.0).abs() < 0.0001);
}

#[test]
fn test_standardize_edge_cases() {
    // Empty series
    let s1: Series<f64> = Series::new(vec![]);
    assert!(s1.standardize().is_none());

    // Single element
    let s2 = Series::new(vec![5.0]);
    assert!(s2.standardize().is_none());

    // All same values
    let s3 = Series::new(vec![3.0, 3.0, 3.0]);
    assert!(s3.standardize().is_none());
}

#[test]
fn test_rolling_sum() {
    let s = Series::new(vec![1, 2, 3, 4, 5]);

    // Window size 3
    let rolling = s.rolling_sum(3).unwrap();
    assert_eq!(rolling.data(), &[6.0, 9.0, 12.0]); // [1+2+3, 2+3+4, 3+4+5]

    // Window size 2
    let rolling2 = s.rolling_sum(2).unwrap();
    assert_eq!(rolling2.data(), &[3.0, 5.0, 7.0, 9.0]); // [1+2, 2+3, 3+4, 4+5]

    // Window size 1
    let rolling3 = s.rolling_sum(1).unwrap();
    assert_eq!(rolling3.data(), &[1.0, 2.0, 3.0, 4.0, 5.0]);
}

#[test]
fn test_rolling_sum_edge_cases() {
    let s = Series::new(vec![1, 2, 3]);

    // Window size 0
    assert!(s.rolling_sum(0).is_none());

    // Window size larger than series
    assert!(s.rolling_sum(4).is_none());

    // Window size equal to series length
    let rolling = s.rolling_sum(3).unwrap();
    assert_eq!(rolling.data(), &[6.0]);
}

#[test]
fn test_rolling_mean() {
    let s = Series::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]);

    // Window size 3
    let rolling = s.rolling_mean(3).unwrap();
    assert_eq!(rolling.data(), &[2.0, 3.0, 4.0]); // [6/3, 9/3, 12/3]

    // Window size 2
    let rolling2 = s.rolling_mean(2).unwrap();
    assert_eq!(rolling2.data(), &[1.5, 2.5, 3.5, 4.5]);
}

#[test]
fn test_cumsum() {
    let s = Series::new(vec![1, 2, 3, 4, 5]);
    let cumsum = s.cumsum();
    assert_eq!(cumsum.data(), &[1.0, 3.0, 6.0, 10.0, 15.0]);

    let s2 = Series::new(vec![1.0, -1.0, 2.0, -2.0]);
    let cumsum2 = s2.cumsum();
    assert_eq!(cumsum2.data(), &[1.0, 0.0, 2.0, 0.0]);
}

#[test]
fn test_cumprod() {
    let s = Series::new(vec![1, 2, 3, 4]);
    let cumprod = s.cumprod();
    assert_eq!(cumprod.data(), &[1.0, 2.0, 6.0, 24.0]);

    let s2 = Series::new(vec![2.0, 0.5, 4.0]);
    let cumprod2 = s2.cumprod();
    assert_eq!(cumprod2.data(), &[2.0, 1.0, 4.0]);
}

#[test]
fn test_cumulative_custom() {
    let s = Series::new(vec![1, 2, 3, 4]);

    // Custom cumulative function: running maximum
    let running_max = s.cumulative(f64::NEG_INFINITY, |acc, x| acc.max(x.to_f64()));
    assert_eq!(running_max.data(), &[1.0, 2.0, 3.0, 4.0]);

    let s2 = Series::new(vec![5, 2, 8, 3]);
    let running_max2 = s2.cumulative(f64::NEG_INFINITY, |acc, x| acc.max(x.to_f64()));
    assert_eq!(running_max2.data(), &[5.0, 5.0, 8.0, 8.0]);
}

#[test]
fn test_head() {
    let s = Series::new(vec![1, 2, 3, 4, 5]);

    let h3 = s.head(3);
    assert_eq!(h3.data(), &[1, 2, 3]);

    let h10 = s.head(10);
    assert_eq!(h10.data(), &[1, 2, 3, 4, 5]);

    let h0 = s.head(0);
    assert_eq!(h0.data(), &[]);
}

#[test]
fn test_tail() {
    let s = Series::new(vec![1, 2, 3, 4, 5]);

    let t3 = s.tail(3);
    assert_eq!(t3.data(), &[3, 4, 5]);

    let t10 = s.tail(10);
    assert_eq!(t10.data(), &[1, 2, 3, 4, 5]);

    let t0 = s.tail(0);
    assert_eq!(t0.data(), &[]);
}

#[test]
fn test_count_where() {
    let s = Series::new(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

    let even_count = s.count_where(|x| x.to_f64() as i32 % 2 == 0);
    assert_eq!(even_count, 5);

    let greater_than_5 = s.count_where(|x| x.to_f64() > 5.0);
    assert_eq!(greater_than_5, 5);

    let none = s.count_where(|x| x.to_f64() > 100.0);
    assert_eq!(none, 0);
}

#[test]
fn test_all() {
    let s1 = Series::new(vec![2, 4, 6, 8]);
    assert!(s1.all(|x| x.to_f64() as i32 % 2 == 0));
    assert!(!s1.all(|x| x.to_f64() > 5.0));

    let s2 = Series::new(vec![1, 2, 3]);
    assert!(!s2.all(|x| x.to_f64() as i32 % 2 == 0));
}

#[test]
fn test_any() {
    let s1 = Series::new(vec![1, 3, 5, 7]);
    assert!(s1.any(|x| x.to_f64() > 5.0));
    assert!(!s1.any(|x| x.to_f64() as i32 % 2 == 0));

    let s2: Series<i32> = Series::new(vec![]);
    assert!(!s2.any(|x| x.to_f64() > 0.0));
}

#[test]
fn test_method_chaining() {
    let s = Series::new(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

    // Filter evens, then take first 3, then sum
    let result = s.filter(|x| x.to_f64() as i32 % 2 == 0).head(3);
    assert_eq!(result.data(), &[2, 4, 6]);
    assert_eq!(result.sum(), 12.0);

    // Map to squares, then normalize
    let squared = s.map(|x| x.to_f64() * x.to_f64());
    let normalized = squared.normalize().unwrap();
    assert_eq!(normalized.data()[0], 0.0);
    assert_eq!(normalized.data()[9], 1.0);
}
