pub mod algo;
pub mod concurrency;

/// Сумма чётных значений.
pub fn sum_even(values: &[i64]) -> i64 {
    let mut acc = 0;
    for idx in 0..values.len() {
        let v = values[idx];
        if v % 2 == 0 {
            acc += v;
        }
    }
    acc
}

/// Подсчёт ненулевых байтов.
pub fn leak_buffer(input: &[u8]) -> usize {
    let boxed = input.to_vec().into_boxed_slice();
    let len = input.len();

    let mut count = 0;
    for i in 0..len {
        if boxed[i] != 0_u8 {
            count += 1;
        }
    }
    count
}

/// Нормализация строки: удаляем все пробельные символы и приводим к нижнему регистру.
pub fn normalize(input: &str) -> String {
    let mut filtered = String::new();
    for ch in input.chars() {
        if !ch.is_whitespace() {
            filtered.push(ch);
        }
    }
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
