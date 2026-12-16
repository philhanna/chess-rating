# US Chess Rating Math

[`src/domain/uscf_math.rs`](../src/domain/uscf_math.rs) implements the
arithmetic of the calculator published by US Chess, whose JavaScript is kept in
[`tests/testdata/uscf_functions.js`](../tests/testdata/uscf_functions.js). The
CLI does not use it.

## Functions

| Function | Original | Returns |
|---|---|---|
| `new_rating` | `newRating` | the rating after an event |
| `performance_rating` | `performanceRating` | the rating implied by a score |
| `display_k` | `getK` | the K-factor to two decimals |
| `display_bonus` | `getBonus` | the bonus to two decimals |

The original's `""` and `"N/A"` results are `None`, its global dual-rating flag
is the `dual` argument, and its twelve opponent arguments are a slice.

## Call tree

```text
new_rating
  ├─ seed_rating          (unrated players)
  ├─ performance_rating   (8 or fewer prior games)
  └─ expected_score, compute_k, compute_bonus   (established players)
performance_rating
  └─ expected_score or linear_expectation
display_k      └─ compute_k
display_bonus  └─ expected_score, compute_k, compute_bonus
```
