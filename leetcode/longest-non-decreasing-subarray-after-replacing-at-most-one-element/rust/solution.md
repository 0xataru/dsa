# Longest Non-Decreasing Subarray After Replacing at Most One Element - Rust Solution

## Problem Summary
Return the length of the longest non-decreasing subarray of `nums` when at most one element may be replaced with any integer.

## Solution: One-Pass DP

For each index `i`, track the longest run ending at `i`:

- `curr_len`: nothing is replaced. This is the classic longest non-decreasing run.
- `replaced_len`: `nums[i]` keeps its value, and one earlier element may be replaced.

`prev_len` holds the previous value of `curr_len`, so at the start of step `i` it describes the run ending at `i-2`.

At each step the replacement can be spent in one of three places:

1. **On `nums[i]`**: the new value can copy `nums[i-1]`, so the run ending at `i-1` always grows by 1.
2. **On `nums[i-1]`** (`bridge_len`): if `nums[i-2] <= nums[i]`, a suitable value exists between them and the run ending at `i-2` grows by 2. Otherwise only the replaced element and `nums[i]` are left, which gives 2.
3. **Earlier**: if `nums[i-1] <= nums[i]`, the run that already used its replacement grows by 1.

The answer is the largest length seen.

```rust
fn longest_subarray(nums: Vec<i32>) -> i32 {
    let mut max_len: i32 = 1;
    let mut curr_len: i32 = 1;
    let mut prev_len: i32 = 0;
    let mut replaced_len: i32 = 1;

    for i in 1..nums.len() {
        let bridge_len = if i > 1 && nums[i] >= nums[i - 2] {
            prev_len + 2
        } else {
            2
        };
        prev_len = curr_len;

        if nums[i] >= nums[i - 1] {
            curr_len += 1;
            replaced_len = bridge_len.max(replaced_len + 1);
        } else {
            curr_len = 1;
            replaced_len = bridge_len;
        }

        max_len = max_len.max(prev_len + 1).max(replaced_len);
    }

    max_len
}
```

### Why comparing `nums[i-2]` with `nums[i]` is enough
The replaced element can take any integer value, so it fits between its neighbours exactly when the left one is not greater than the right one. For `[1,2,1,4,5]`, replacing the `2` works because `1 <= 1`, which joins both runs into length 5. For `[3,4,1,2]`, neither `3 <= 1` nor `4 <= 2` holds, so the runs cannot be joined and the answer is 3.

### Complexity

| Metric | Value |
|--------|-------|
| Time | O(n) |
| Space | O(1) |
