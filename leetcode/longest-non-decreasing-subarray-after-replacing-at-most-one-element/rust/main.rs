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

#[derive(Debug)]
struct TestCase {
    nums: Vec<i32>,
    expected: i32,
    name: &'static str,
}

fn test_cases() -> Vec<TestCase> {
    vec![
        TestCase {
            nums: vec![1, 2, 3, 1, 2],
            expected: 4,
            name: "Example 1",
        },
        TestCase {
            nums: vec![2, 2, 2, 2, 2],
            expected: 5,
            name: "Example 2",
        },
        TestCase {
            nums: vec![1, 2, 1, 4, 5],
            expected: 5,
            name: "Replacement joins two runs",
        },
        TestCase {
            nums: vec![1, 5, 2, 3],
            expected: 4,
            name: "Replace the peak",
        },
        TestCase {
            nums: vec![3, 4, 1, 2],
            expected: 3,
            name: "Runs cannot be joined",
        },
        TestCase {
            nums: vec![3, 2, 1],
            expected: 2,
            name: "Strictly decreasing",
        },
        TestCase {
            nums: vec![7],
            expected: 1,
            name: "Single element",
        },
    ]
}

fn main() {
    println!("=== Longest Non-Decreasing Subarray After Replacing at Most One Element ===\n");

    for tc in test_cases() {
        let result = longest_subarray(tc.nums.clone());
        let status = if result == tc.expected { "✓" } else { "✗" };

        println!(
            "{}: nums={:?} -> {} {} (expected {})",
            tc.name, tc.nums, result, status, tc.expected
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_match() {
        for tc in test_cases() {
            assert_eq!(longest_subarray(tc.nums), tc.expected, "{}", tc.name);
        }
    }
}
