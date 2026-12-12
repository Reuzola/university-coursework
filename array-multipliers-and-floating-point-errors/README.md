# Array Multipliers and Floating-Point Errors

CSE 323 – Computer Organization, Assignment 2.

- **Part 1:** Array multipliers — hardware architecture, operation and performance trade-offs (report only)
- **Part 2a:** Numbers that can / cannot be stored exactly in a 32-bit float
- **Part 2b:** Showing that `A + B` in floating point is not always correct

Implemented in C using glibc's `union ieee754_float`. Report: [`docs/Report.pdf`](docs/Report.pdf)

## Results

| Part 2b run | A | B | Float result | Correct result |
|---|---|---|---|---|
| Correct | 46.375 | 20.25 | 66.625 | 66.625 |
| Alignment shift | 20240702 | 46.375 | 20240748 | 20240748.375 |
| Carry out | 10120351 | 10120352 | 20240704 | 20240703 |

## Layout

- `main.c` – Part 2 program (menu: part a / part b)
- `docs/` – assignment sheet and report
- `figures/` – report diagrams (4×4 carry-save array, Wallace tree levels)
- `outputs/` – outputs of all runs (`terminal/` includes the typed input), Part 1 array model check

## Reproduce

```bash
gcc -Wall -o q2 main.c                    # Linux / WSL (needs <ieee754.h>)
./q2                                      # 1 = part a, 2 = part b, 0 = exit
printf '2\n46.375\n20.25\n0\n' | ./q2     # example run (Part 2b, run 1)
```
