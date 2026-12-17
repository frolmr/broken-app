# Проверки шага 4

## Release-сборка с символами:

### demo:

```bash
RUSTFLAGS="-C force-frame-pointers=yes -C debuginfo=2" \
  cargo build --release --bin demo
```

### baseline:

```bash
RUSTFLAGS="-C force-frame-pointers=yes -C debuginfo=2" \
  cargo bench --bench baseline --no-run

BIN=$(ls -t target/release/deps/baseline-* | head -n 1)
```

## Perf:

### demo:

```bash
perf record -F 999 -g --call-graph dwarf \
  -o artifacts/step4/perf_demo.data -- ./target/release/demo
```

Артефакты: `artifacts/step4/perf_demo.(data|txt)`

### baseline:

```bash
perf record -F 999 -g --call-graph dwarf \
  -o artifacts/step4/perf_baseline.data -- "$BIN"
```

Артефакты: `artifacts/step4/perf_baseline.(data|txt)`

## Flamegraph

### demo:

```bash
RUSTFLAGS="-C force-frame-pointers=yes -C debuginfo=2" \
  cargo flamegraph --release --bin demo \
  -o artifacts/step4/flamegraph_demo.svg
```

Артефакты: `artifacts/step4/flamegraph_demo.svg`, `artifacts/step4/flamegraph_demo.png`

### baseline:

```bash
RUSTFLAGS="-C force-frame-pointers=yes -C debuginfo=2" \
  cargo flamegraph --release --bench baseline \
  -o artifacts/step4/flamegraph_baseline.svg
```

Артефакты: `artifacts/step4/flamegraph_baseline.svg`, `artifacts/step4/flamegraph_baseline.png`

## Massif:

### demo:

```bash
valgrind --tool=massif --pages-as-heap=no \
  --massif-out-file=artifacts/step4/massif_demo.out \
  ./target/release/demo

ms_print artifacts/step4/massif_demo.out \
  > artifacts/step4/massif_demo.txt
```

Артефакты: `artifacts/step4/massif_demo.(out|txt)`

### baseline:

```bash
valgrind --tool=massif --pages-as-heap=no \
  --massif-out-file=artifacts/step4/massif_baseline.out \
  "$BIN"

ms_print artifacts/step4/massif_baseline.out \
  > artifacts/step4/massif_baseline.txt
```

Артефакты: `artifacts/step4/massif_baseline.(out|txt)`

## Интерпретация артефактов

### demo

- `perf_demo.txt`: всего 3 сэмпла; полностью доминируют загрузчик
  `ld-linux-x86-64.so.2` и пути ядра (`execve`, `load_elf_binary`,
  обработка page fault). Кадров `broken_app::*` нет.
- `flamegraph_demo.png`: та же картина — примерно 43% занимает путь
  `ld-linux`/page fault, остальное — путь `execve` ядра и загрузка ELF.
  Входы demo крошечные (`sum_even` на 4 элементах, `fib(20)`, `dedup` на 7
  значениях), поэтому рантайм слишком короткий для профилирования кода
  приложения. Для поиска горячих мест нужен сценарий baseline.
- `massif_demo.txt`: пик `total(B)` — 1 768 Б (снимки 4–5), из них
  1 736 Б — служебные буферы glibc при старте (`_IO_file_doallocate` 1 024 Б,
  `__fopen_internal` 472 Б, `getdelim` 240 Б). В `demo::main` заметны только
  буфер `stdout` (1 024 Б), служебные структуры рантайма и 32 Б на рост
  `Vec` в `slow_dedup`; утечек нет.

### baseline

- `perf_baseline.txt`: 7 сэмплов. В `baseline::main` видно два горячих
  направления: `slow_dedup` — 65,23% `Children` (36,72% `Self`), внутри него
  `core::slice::sort::unstable::ipnsort` — 28,50%; `slow_fib` — 34,77% `Self`
  с длинной рекурсивной цепочкой (в других записях отчёта до 60,34%).
  Из-за малого числа сэмплов доли шумные, а повторяющиеся кадры `slow_fib`
  сильно растягивают текстовый вывод.
- `flamegraph_baseline.png`: `broken_app::algo::slow_fib` занимает 91,72%
  ширины (рекурсивный стек в центральной части графика); остальное —
  загрузчик/ядро. Горячие места baseline: экспоненциальная рекурсия
  `slow_fib` и `slow_dedup` (квадратичный поиск дубликатов и
  `sort_unstable` на каждой вставке).
- `massif_baseline.txt`: пик `total(B)` — 147 160 Б (полезная куча
  147 108 Б) на снимках 30–31. Из них 80 000 Б постоянно заняты в
  `baseline::main` (входной `dedup_data`: 10 000 элементов `u64`), а
  `slow_dedup` через рост `Vec<u64>` (`RawVec::finish_grow`) добавляет до
  65 536 Б (ёмкость 8 192 элемента). Остальное (~1,6 КБ) — буферы
  stdout/рантайма. Пик повторяется на каждом из трёх прогонов цикла;
  утечки нет, но аллокации и рост `Vec` в `slow_dedup` — заметное место по
  памяти.
