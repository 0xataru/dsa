# Longest Non-Decreasing Subarray After Replacing at Most One Element - Go Solution

## Problem Summary
Return the length of the longest non-decreasing subarray of `nums` when at most one element may be replaced with any integer.

## Solution: One-Pass DP

For each index `i`, track the longest run ending at `i`:

- `currLen`: nothing is replaced. This is the classic longest non-decreasing run.
- `replacedLen`: `nums[i]` keeps its value, and one earlier element may be replaced.

`prevLen` holds the previous value of `currLen`, so at the start of step `i` it describes the run ending at `i-2`.

At each step the replacement can be spent in one of three places:

1. **On `nums[i]`**: the new value can copy `nums[i-1]`, so the run ending at `i-1` always grows by 1.
2. **On `nums[i-1]`** (`bridgeLen`): if `nums[i-2] <= nums[i]`, a suitable value exists between them and the run ending at `i-2` grows by 2. Otherwise only the replaced element and `nums[i]` are left, which gives 2.
3. **Earlier**: if `nums[i-1] <= nums[i]`, the run that already used its replacement grows by 1.

The answer is the largest length seen.

```go
func longestSubarray(nums []int) int {
    maxLen, currLen, prevLen, replacedLen := 1, 1, 0, 1
    for i := 1; i < len(nums); i++ {
        bridgeLen := 2
        if i > 1 && nums[i] >= nums[i-2] {
            bridgeLen = prevLen + 2
        }
        prevLen = currLen
        if nums[i] >= nums[i-1] {
            currLen++
            replacedLen = max(replacedLen+1, bridgeLen)
        } else {
            currLen = 1
            replacedLen = bridgeLen
        }
        maxLen = max(maxLen, prevLen+1, replacedLen)
    }

    return maxLen
}
```

### Why comparing `nums[i-2]` with `nums[i]` is enough
The replaced element can take any integer value, so it fits between its neighbours exactly when the left one is not greater than the right one. For `[1,2,1,4,5]`, replacing the `2` works because `1 <= 1`, which joins both runs into length 5. For `[3,4,1,2]`, neither `3 <= 1` nor `4 <= 2` holds, so the runs cannot be joined and the answer is 3.

### Complexity

| Metric | Value |
|--------|-------|
| Time | O(n) |
| Space | O(1) |
