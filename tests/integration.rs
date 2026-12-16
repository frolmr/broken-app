use broken_app::{
    algo, average_positive, concurrency, leak_buffer, normalize, sum_even,
};

#[test]
fn sums_even_numbers() {
    let nums = [1, 2, 3, 4];
    // Ожидаем корректное суммирование: 2 + 4 = 6.
    assert_eq!(sum_even(&nums), 6);
}

#[test]
fn counts_non_zero_bytes() {
    let data = [0_u8, 1, 0, 2, 3];
    assert_eq!(leak_buffer(&data), 3);
}

#[test]
fn dedup_preserves_uniques() {
    let uniq = algo::slow_dedup(&[5, 5, 1, 2, 2, 3]);
    assert_eq!(uniq, vec![1, 2, 3, 5]); // порядок и состав важны
}

#[test]
fn fib_small_numbers() {
    assert_eq!(algo::slow_fib(10), 55);
}

#[test]
fn normalize_simple() {
    assert_eq!(normalize(" Hello World "), "helloworld");
}

#[test]
fn averages_only_positive() {
    let nums = [-5, 5, 15];
    // Ожидается (5 + 15) / 2 = 10.
    assert!((broken_app::average_positive(&nums) - 10.0).abs() < f64::EPSILON);
}

#[test]
fn sum_even_handles_empty_and_negative_values() {
    assert_eq!(sum_even(&[]), 0);
    assert_eq!(sum_even(&[1, 3, 5]), 0);
    assert_eq!(sum_even(&[-4, -3, 2]), -2);
}

#[test]
fn leak_buffer_handles_edge_cases() {
    assert_eq!(leak_buffer(&[]), 0);
    assert_eq!(leak_buffer(&[0, 0, 0]), 0);
    assert_eq!(leak_buffer(&[1]), 1);
}

#[test]
fn normalize_removes_all_whitespace() {
    assert_eq!(normalize(" Hello\tWorld\n"), "helloworld");
    assert_eq!(normalize("A  B\tC\r\n"), "abc");
}

#[test]
fn average_positive_handles_edge_cases() {
    assert_eq!(average_positive(&[]), 0.0);
    assert_eq!(average_positive(&[-3, -1, 0]), 0.0);
    assert!((average_positive(&[3, -1, 0, 5]) - 4.0).abs() < f64::EPSILON);
}

#[test]
fn race_increment_is_thread_safe_and_resettable() {
    let total = concurrency::race_increment(1_000, 4);
    assert_eq!(total, 4_000);

    concurrency::reset_counter();
    assert_eq!(concurrency::read_after_sleep(), 0);

    let total = concurrency::race_increment(250, 2);
    assert_eq!(total, 500);
    assert_eq!(concurrency::read_after_sleep(), 500);
}
