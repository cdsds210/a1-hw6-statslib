use super::*;

#[test]
fn test_covariance() {
    let s1 = Series::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]);
    let s2 = Series::new(vec![2.0, 4.0, 6.0, 8.0, 10.0]);

    let cov = covariance(&s1, &s2).unwrap();
    // Perfect positive linear relationship, covariance should be 5.0
    assert!((cov - 5.0).abs() < 0.0001);

    // Negative relationship
    let s3 = Series::new(vec![5.0, 4.0, 3.0, 2.0, 1.0]);
    let cov2 = covariance(&s1, &s3).unwrap();
    assert!(cov2 < 0.0); // Should be negative
}

#[test]
fn test_covariance_errors() {
    let s1 = Series::new(vec![1, 2, 3]);
    let s2 = Series::new(vec![1, 2]);

    // Length mismatch
    assert_eq!(covariance(&s1, &s2), Err(SeriesError::LengthMismatch));

    // Empty series
    let empty: Series<f64> = Series::new(vec![]);
    assert_eq!(covariance(&empty, &s1), Err(SeriesError::EmptySeries));

    // Insufficient data
    let single = Series::new(vec![1]);
    assert_eq!(
        covariance(&single, &Series::new(vec![1])),
        Err(SeriesError::InsufficientData)
    );
}

#[test]
fn test_pearson_correlation() {
    // Perfect positive correlation
    let s1 = Series::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]);
    let s2 = Series::new(vec![2.0, 4.0, 6.0, 8.0, 10.0]);

    let corr = pearson_correlation(&s1, &s2).unwrap();
    assert!((corr - 1.0).abs() < 0.0001);

    // Perfect negative correlation
    let s3 = Series::new(vec![5.0, 4.0, 3.0, 2.0, 1.0]);
    let corr2 = pearson_correlation(&s1, &s3).unwrap();
    assert!((corr2 + 1.0).abs() < 0.0001);

    // No correlation (approximately)
    let s4 = Series::new(vec![1.0, 2.0, 1.5, 2.5, 2.0]);
    let s5 = Series::new(vec![3.0, 1.0, 4.0, 2.0, 3.5]);
    let corr3 = pearson_correlation(&s4, &s5).unwrap();
    assert!(corr3.abs() < 0.5); // Low correlation
}

#[test]
fn test_pearson_correlation_errors() {
    let s1 = Series::new(vec![1, 2, 3]);
    let s2 = Series::new(vec![1, 2]);

    // Length mismatch
    assert_eq!(
        pearson_correlation(&s1, &s2),
        Err(SeriesError::LengthMismatch)
    );

    // Zero variance
    let s_const = Series::new(vec![5.0, 5.0, 5.0]);
    let s_var = Series::new(vec![1.0, 2.0, 3.0]);
    assert_eq!(
        pearson_correlation(&s_const, &s_var),
        Err(SeriesError::ZeroVariance)
    );
}

#[test]
fn test_add() {
    let s1 = Series::new(vec![1, 2, 3, 4]);
    let s2 = Series::new(vec![5, 6, 7, 8]);

    let result = add(&s1, &s2).unwrap();
    assert_eq!(result.data(), &[6.0, 8.0, 10.0, 12.0]);

    // Test with different types
    let s3 = Series::new(vec![1.5, 2.5, 3.5]);
    let s4 = Series::new(vec![1, 2, 3]);
    let result2 = add(&s3, &s4).unwrap();
    assert_eq!(result2.data(), &[2.5, 4.5, 6.5]);
}

#[test]
fn test_add_error() {
    let s1 = Series::new(vec![1, 2, 3]);
    let s2 = Series::new(vec![1, 2]);

    assert_eq!(add(&s1, &s2), Err(SeriesError::LengthMismatch));
}

#[test]
fn test_subtract() {
    let s1 = Series::new(vec![5, 6, 7, 8]);
    let s2 = Series::new(vec![1, 2, 3, 4]);

    let result = subtract(&s1, &s2).unwrap();
    assert_eq!(result.data(), &[4.0, 4.0, 4.0, 4.0]);
}

#[test]
fn test_multiply() {
    let s1 = Series::new(vec![2, 3, 4]);
    let s2 = Series::new(vec![5, 6, 7]);

    let result = multiply(&s1, &s2).unwrap();
    assert_eq!(result.data(), &[10.0, 18.0, 28.0]);
}

#[test]
fn test_dot_product() {
    let s1 = Series::new(vec![1, 2, 3]);
    let s2 = Series::new(vec![4, 5, 6]);

    let result = dot_product(&s1, &s2).unwrap();
    assert_eq!(result, 32.0); // 1*4 + 2*5 + 3*6 = 4 + 10 + 18 = 32

    let s3 = Series::new(vec![1.0, 0.0, -1.0]);
    let s4 = Series::new(vec![2.0, 3.0, 4.0]);
    let result2 = dot_product(&s3, &s4).unwrap();
    assert_eq!(result2, -2.0); // 1*2 + 0*3 + (-1)*4 = 2 - 4 = -2
}

#[test]
fn test_euclidean_distance() {
    let s1 = Series::new(vec![0.0, 0.0, 0.0]);
    let s2 = Series::new(vec![3.0, 4.0, 0.0]);

    let dist = euclidean_distance(&s1, &s2).unwrap();
    assert_eq!(dist, 5.0); // sqrt(9 + 16 + 0) = 5

    let s3 = Series::new(vec![1, 2, 3]);
    let s4 = Series::new(vec![1, 2, 3]);
    let dist2 = euclidean_distance(&s3, &s4).unwrap();
    assert_eq!(dist2, 0.0); // Same series
}

#[test]
fn test_manhattan_distance() {
    let s1 = Series::new(vec![0, 0, 0]);
    let s2 = Series::new(vec![3, 4, 5]);

    let dist = manhattan_distance(&s1, &s2).unwrap();
    assert_eq!(dist, 12.0); // 3 + 4 + 5 = 12

    let s3 = Series::new(vec![1.0, 2.0, 3.0]);
    let s4 = Series::new(vec![4.0, 1.0, 5.0]);
    let dist2 = manhattan_distance(&s3, &s4).unwrap();
    assert_eq!(dist2, 6.0); // |1-4| + |2-1| + |3-5| = 3 + 1 + 2 = 6
}

#[test]
fn test_multiple_series_different_types() {
    let s1 = Series::new(vec![1i32, 2, 3]);
    let s2 = Series::new(vec![1.0f64, 2.0, 3.0]);

    let corr = pearson_correlation(&s1, &s2).unwrap();
    assert!((corr - 1.0).abs() < 0.0001);

    let sum = add(&s1, &s2).unwrap();
    assert_eq!(sum.data(), &[2.0, 4.0, 6.0]);
}

#[test]
fn test_error_display() {
    let err = SeriesError::EmptySeries;
    assert_eq!(format!("{}", err), "Series is empty");

    let err2 = SeriesError::LengthMismatch;
    assert_eq!(format!("{}", err2), "Series have different lengths");
}
