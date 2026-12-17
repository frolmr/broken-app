# Проверки шага 5

Покрытие бенчами:

| Бенчмарк                         | Вход                                                                                                   |
| -------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `sum_even/100k_elements`         | 100 000 `i64` (положительные, отрицательные, чётные/нечётные)                                          |
| `leak_buffer/1MiB_input`         | 1 048 576 байт (`u8`), ненулевые байты вперемешку с нулями                                             |
| `normalize/large_unicode_text`   | строка ~112 КиБ (114 688 байт) с пробелами, табами, переводом строки, кириллицей и смешанным регистром |
| `average_positive/100k_elements` | 100 000 `i64` (положительные, отрицательные, нули)                                                     |
| `slow_fib/n32`                   | `n = 32`                                                                                               |
| `slow_dedup/10k_input`           | 10 000 `u64` (5 000 уникальных значений, каждое продублировано)                                        |

## Сборка и запуск «до»

```bash
cargo bench --bench performance --no-run
```

```bash
BIN=$(ls -t target/release/deps/performance-* | grep -v '\.d$' | head -n 1)
"$BIN" --bench --color never --save-baseline before \
  > artifacts/step5/bench_before.txt 2>&1

cp -a target/criterion artifacts/step5/criterion_before
```

Артефакты:

- `artifacts/step5/bench_before.txt` — вывод Criterion в терминал;
- `artifacts/step5/criterion_before/` — HTML-отчёты, SVG-графики и JSON с
  оценками;
- `artifacts/step5/summary_before.csv` — сводка средних/медиан и доверительных
  интервалов, сформированная из `estimates.json`.
- `artifacts/step5/criterion_before/report/index` - Запуск с сохранением baseline Criterion:

## Результаты «до»

| Бенчмарк                         |    Среднее |    Медиана |    Throughput |
| -------------------------------- | ---------: | ---------: | ------------: |
| `sum_even/100k_elements`         |  26,96 мкс |  26,86 мкс | ~3,70 Gelem/s |
| `leak_buffer/1MiB_input`         | 448,17 мкс | 447,15 мкс |   ~2,18 GiB/s |
| `normalize/large_unicode_text`   | 496,36 мкс | 486,51 мкс |    ~223 MiB/s |
| `average_positive/100k_elements` |  40,56 мкс |  40,04 мкс | ~2,49 Gelem/s |
| `slow_fib/n32`                   |   6,202 мс |   6,202 мс |             — |
| `slow_dedup/10k_input`           |  10,120 мс |  10,096 мс |  ~988 Kelem/s |

Краткие выводы:

- основные горячие пути из шага 4 подтверждаются (именно они дают основной вклад в CPU):
  - `slow_fib(32)` занимает около 6,2мс,
  - `slow_dedup` на 10 000 элементах — около 10,1мс;
- `leak_buffer` на 1MiB тратит около 448мкс, в том числе из-за лишнего копирования `input.to_vec().into_boxed_slice()`;
- `normalize` на строке ~112KiB тратит около 486мкс из-за посимвольного заполнения `String` и последующего `to_lowercase()`;
- `sum_even` и `average_positive` на 100 000 эл-ах работают за единицы-десятки микросекунд и являются кандидатами на микро оптмизации.
