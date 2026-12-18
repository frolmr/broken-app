pub mod algo;
pub mod concurrency;

/// Сумма чётных значений.
pub fn sum_even(values: &[i64]) -> i64 {
    values.iter().copied().filter(|v| v % 2 == 0).sum()
}

/// Подсчёт ненулевых байтов.
pub fn leak_buffer(input: &[u8]) -> usize {
    input.iter().filter(|&&b| b != 0).count()
}

/// Нормализация строки: удаляем все пробельные символы и приводим к нижнему регистру.
pub fn normalize(input: &str) -> String {
    let mut filtered = String::with_capacity(input.len());
    filtered.extend(input.chars().filter(|ch| !ch.is_whitespace()));
    filtered.to_lowercase()
}

/// Усреднение только положительных значений. Если положительных нет — 0.0.
pub fn average_positive(values: &[i64]) -> f64 {
    let mut sum: i64 = 0;
    let mut count: usize = 0;

    for &v in values {
        if v > 0 {
            sum += v;
            count += 1;
        }
    }

    if count == 0 {
        0.0
    } else {
        sum as f64 / count as f64
    }
}

/// Возвращает значение без обращения к освобождённой памяти.
pub fn use_after_free() -> i32 {
    let value = 42_i32;
    value + value
}
