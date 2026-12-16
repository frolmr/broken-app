# Проверки шага 2

## 1. Miri: UB в sum_even

```bash
CARGO_TARGET_DIR=target/miri RUSTFLAGS="-Awarnings" \
  cargo +nightly miri test -q --test integration sums_even_numbers \
  -- --exact --nocapture
```

Артефакт: `artifacts/step2/miri.txt`

Результат: сарбатывает проверка условия `get_unchecked` —
`src/lib.rs:11:29`, индекс выходит за границу среза.

## 2. Valgrind: утечка в leak_buffer

Сборка тестового бинаря:

```bash
cargo test --no-run --test integration
```

Запуск проверки:

```bash
valgrind --leak-check=full --show-leak-kinds=definite \
  --errors-for-leak-kinds=definite,indirect --track-origins=yes \
  target/debug/deps/integration-f797fe60c1bfae17 \
  counts_non_zero_bytes --exact
```

Артефакт: `artifacts/step2/valgrind.txt`

Результат: `definitely lost: 5 bytes in 1 blocks`, выделение памяти в
`leak_buffer` (`src/lib.rs:23`).

## 3. AddressSanitizer: use-after-free в use_after_free

Сборка с ASan:

```bash
CARGO_TARGET_DIR=target/asan RUSTFLAGS="-Zsanitizer=address -Awarnings" \
  cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu \
  --test probe --no-run
```

Запуск проверки:

```bash
ASAN_OPTIONS="halt_on_error=1" \
  target/asan/x86_64-unknown-linux-gnu/debug/build/broken-app/cf61b8efeb6f451f/out/probe-cf61b8efeb6f451f \
  use_after_free_probe --exact --nocapture
```

Артефакт: `artifacts/step2/asan.txt`

Результат: `AddressSanitizer: heap-use-after-free`, чтение после освобожедения
памяти в `use_after_free` (`src/lib.rs:62`).

## 4. ThreadSanitizer: data race в race_increment

Сборка с TSan:

```bash
CARGO_TARGET_DIR=target/tsan RUSTFLAGS="-Zsanitizer=thread -Awarnings" \
  cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu \
  --test probe --no-run
```

Запуск проверки:

```bash
TSAN_OPTIONS="halt_on_error=1" \
  target/tsan/x86_64-unknown-linux-gnu/debug/build/broken-app/9bdc35c9cf705d9e/out/probe-9bdc35c9cf705d9e \
  race_increment_probe --exact --nocapture
```

Артефакт: `artifacts/step2/tsan.txt`

Результат: `ThreadSanitizer: data race`, несинхронизированный доступ к
`COUNTER` в `race_increment` (`src/concurrency.rs:15`).
