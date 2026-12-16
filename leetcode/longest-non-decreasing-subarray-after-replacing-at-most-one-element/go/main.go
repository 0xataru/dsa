package main

import "fmt"

func main() {
	testCases := []struct {
		nums     []int
		expected int
		name     string
	}{
		{[]int{1, 2, 3, 1, 2}, 4, "Example 1"},
		{[]int{2, 2, 2, 2, 2}, 5, "Example 2"},
		{[]int{1, 2, 1, 4, 5}, 5, "Replacement joins two runs"},
		{[]int{1, 5, 2, 3}, 4, "Replace the peak"},
		{[]int{3, 4, 1, 2}, 3, "Runs cannot be joined"},
		{[]int{3, 2, 1}, 2, "Strictly decreasing"},
		{[]int{7}, 1, "Single element"},
	}

	fmt.Println("=== Longest Non-Decreasing Subarray After Replacing at Most One Element ===")

	for _, tc := range testCases {
		result := longestSubarray(tc.nums)
		status := "✓"
		if result != tc.expected {
			status = "✗"
		}
		fmt.Printf("%s: nums=%v -> %d %s (expected %d)\n",
			tc.name, tc.nums, result, status, tc.expected)
	}
}

// we need to return the length of the longest non-decreasing subarray after replacing at most 1 element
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
