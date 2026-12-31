<img src=".github/icon.png" width="96" height="96" alt="503">

# Y2K38

At 03:14:07 UTC on 19 January 2038, computers that count time in 32 bits run out of numbers. One second later they think it's 1901.

This is the code from the Codepunk Short about it. **The property tests fail on purpose**: that's the bug being found.

```sh
cargo test --no-fail-fast
```

| Example | What it tests | What proptastic finds |
| --- | --- | --- |
| [dates](tests/dates.rs), the one in the Short | Whole days | 2038-01-20, the first full day that breaks. It loads back as 1901-12-14. |
| [integers](tests/integers.rs) | Seconds since 1970 | `0x8000_0000`, which is 03:14:08 on 19 January 2038, the first second that breaks. |
| [moments](tests/moments.rs) | Points in time | Usually midnight on 20 January. An earlier second breaks too, but proptastic 1.3.0 rarely shrinks to it. |

Each file with a `today_survives` test shows the kind of test most of us write. It passes, bug and all.

## Fix it

Use 64 bits. In `src/dates.rs`, `save` returns `i64` without the `as i32`, and `load` takes an `i64`:

```rust
pub fn save(day: Date) -> i64 {
    seconds_since_1970(day)
}

pub fn load(saved: i64) -> Date {
    date_at(saved)
}
```

The same change fixes the other two. 64 bits of seconds last another 292 billion years.

[proptastic](https://proptastic.io) is our own project.
