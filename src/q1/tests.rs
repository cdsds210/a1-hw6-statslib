use super::*;

#[test]
fn test_series_creation() {
    let s1 = Series::new(vec![1, 2, 3, 4, 5]);
    assert_eq!(s1.len(), 5);
    assert!(!s1.is_empty());

    let s2 = Series::from_slice(&[1.0, 2.0, 3.0]);
    assert_eq!(s2.len(), 3);
}

#[test]
fn test_empty_series() {
    let s: Series<f64> = Series::new(vec![]);
    assert_eq!(s.len(), 0);
    assert!(s.is_empty());
    assert!(s.mean().is_none());
    assert!(s.median().is_none());
    assert!(s.variance().is_none());
    assert!(s.std_dev().is_none());
}

#[test]
fn test_mean() {
    let s1 = Series::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]);
    assert_eq!(s1.mean(), Some(3.0));

    let s2 = Series::new(vec![10, 20, 30]);
    assert_eq!(s2.mean(), Some(20.0));

    let s3 = Series::new(vec![5.0]);
    assert_eq!(s3.mean(), Some(5.0));
}

#[test]
fn test_median() {
    // Odd number of elements
    let s1 = Series::new(vec![1.0, 3.0, 2.0, 5.0, 4.0]);
    assert_eq!(s1.median(), Some(3.0));

    // Even number of elements
    let s2 = Series::new(vec![1.0, 2.0, 3.0, 4.0]);
    assert_eq!(s2.median(), Some(2.5));

    // Single element
    let s3 = Series::new(vec![42.0]);
    assert_eq!(s3.median(), Some(42.0));

    // Unsorted data
    let s4 = Series::new(vec![5, 1, 3, 2, 4]);
    assert_eq!(s4.median(), Some(3.0));
}

#[test]
fn test_variance() {
    let s1 = Series::new(vec![2.0, 4.0, 6.0, 8.0]);
    // Mean = 5.0
    // Deviations: -3, -1, 1, 3
    // Squared: 9, 1, 1, 9
    // Sum: 20
    // Sample variance: 20/3 ≈ 6.666...
    let var = s1.variance().unwrap();
    assert!((var - 6.666666).abs() < 0.0001);

    // Single element should return None
    let s2 = Series::new(vec![5.0]);
    assert!(s2.variance().is_none());

    // Two elements
    let s3 = Series::new(vec![1.0, 3.0]);
    assert_eq!(s3.variance(), Some(2.0));
}

#[test]
fn test_std_dev() {
    let s1 = Series::new(vec![2.0, 4.0, 6.0, 8.0]);
    let std = s1.std_dev().unwrap();
    let var = s1.variance().unwrap();
    assert!((std - var.sqrt()).abs() < 0.0001);

    let s2 = Series::new(vec![1.0, 3.0]);
    let std2 = s2.std_dev().unwrap();
    assert!((std2 - 1.414213).abs() < 0.0001);
}

#[test]
fn test_min_max() {
    let s1 = Series::new(vec![5, 2, 8, 1, 9, 3]);
    assert_eq!(s1.min(), Some(1));
    assert_eq!(s1.max(), Some(9));

    let s2 = Series::new(vec![3.14]);
    assert_eq!(s2.min(), Some(3.14));
    assert_eq!(s2.max(), Some(3.14));

    let s3: Series<i32> = Series::new(vec![]);
    assert!(s3.min().is_none());
    assert!(s3.max().is_none());
}

#[test]
fn test_sum() {
    let s1 = Series::new(vec![1, 2, 3, 4, 5]);
    assert_eq!(s1.sum(), 15.0);

    let s2 = Series::new(vec![1.5, 2.5, 3.0]);
    assert_eq!(s2.sum(), 7.0);

    let s3: Series<f64> = Series::new(vec![]);
    assert_eq!(s3.sum(), 0.0);
}

#[test]
fn test_get() {
    let s = Series::new(vec![10, 20, 30, 40]);
    assert_eq!(s.get(0), Some(&10));
    assert_eq!(s.get(2), Some(&30));
    assert_eq!(s.get(4), None);
}

#[test]
fn test_different_numeric_types() {
    let s_i32 = Series::new(vec![1i32, 2, 3]);
    assert_eq!(s_i32.mean(), Some(2.0));

    let s_i64 = Series::new(vec![1i64, 2, 3]);
    assert_eq!(s_i64.mean(), Some(2.0));

    let s_f32 = Series::new(vec![1.0f32, 2.0, 3.0]);
    assert_eq!(s_f32.mean(), Some(2.0));

    let s_f64 = Series::new(vec![1.0f64, 2.0, 3.0]);
    assert_eq!(s_f64.mean(), Some(2.0));

    let s_usize = Series::new(vec![1usize, 2, 3]);
    assert_eq!(s_usize.mean(), Some(2.0));
}

#[test]
fn test_series_clone() {
    let s1 = Series::new(vec![1, 2, 3]);
    let s2 = s1.clone();
    assert_eq!(s1.len(), s2.len());
    assert_eq!(s1.mean(), s2.mean());
}

#[test]
fn test_data_access() {
    let s = Series::new(vec![1, 2, 3, 4, 5]);
    let data = s.data();
    assert_eq!(data, &[1, 2, 3, 4, 5]);
}
