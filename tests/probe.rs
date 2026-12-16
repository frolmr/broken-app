#[test]
fn use_after_free_probe() {
    let value = broken_app::use_after_free();
    assert_eq!(value, 84);
}

#[test]
fn race_increment_probe() {
    let total = broken_app::concurrency::race_increment(1_000, 4);
    assert_eq!(total, 4_000);
}
