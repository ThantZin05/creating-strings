# Deliverable 1 – Creating Strings (CSES 1622)

## 1. Problem Description

The task is to generate all possible distinct permutations of a given string.

The input contains lowercase letters with a maximum length of 8. We need to print the total number of distinct permutations, followed by all permutations in alphabetical order.

For example, if the input is `aab`, the output is:

```text
3
aab
aba
baa
```

The main challenge is handling repeated characters because we should not generate the same permutation more than once.

## 2. Algorithms

I implemented two different algorithms to solve this problem.



### Algorithm 1 – Recursive Backtracking

This is my main solution.

First, the `permute_recursive()` function converts the input into a character vector and sorts it alphabetically.

I use a boolean array called `used` to keep track of which character positions have already been selected. The variable `current` stores the permutation 
that is currently being built, while `results` stores all completed permutations.

The `backtrack()` function checks every available character. When a character is selected, I mark it as used and add it to `current` using `current.push()`. 
Then the function calls itself to select the next character.

When the current string reaches the same length as the input, a complete permutation has been created, so I save it in `results`.

After returning from the recursive call, I use `current.pop()` to remove the last selected character and set `used[i]` back to false. 
This allows the function to try another available character.

To avoid duplicates, I added a condition that skips a character if it is identical to the previous character and the previous character has not been used yet. 
This ensures that identical characters are selected in the correct order.



### Algorithm 2 – Iterative Next Permutation

The second algorithm uses an iterative approach instead of recursion.

The `permute_iterative()` function also starts by sorting the characters. It saves the current arrangement and then calls `next_permutation()` 
to generate the next arrangement in alphabetical order.

The `next_permutation()` function works in three main steps:

1. Find the rightmost position where the characters increase. This position is the pivot.
2. Find the rightmost character that is larger than the pivot and swap them.
3. Reverse the remaining characters after the pivot.

For example, starting with `abc`, the algorithm finds `b` as the pivot and swaps it with `c`. This produces `acb`.

It continues this process until there are no more permutations. When the last arrangement is reached, the function returns false and the loop stops.

I implemented this algorithm as a second approach to compare its performance with recursive backtracking.



## 3. Correctness

Both algorithms generate the distinct permutations in alphabetical order.

In the recursive algorithm, the `used` array prevents selecting the same character position more than once in the current permutation. 
The duplicate-skipping condition prevents exploring equivalent choices when identical characters are present.

After completing a permutation, the algorithm uses backtracking to remove its previous choices and explore other possibilities. 
This allows it to generate all valid arrangements without repeating them.

The iterative algorithm starts with the smallest arrangement and repeatedly calculates the next lexicographical permutation. 
It stops when the characters are in descending order and no larger permutation exists.

I also added unit tests to check the expected output, verify that repeated characters do not create duplicate permutations, 
check alphabetical ordering, and compare the results of both algorithms on different inputs.




## 4. Time and Space Complexity

Let `n` be the length of the input and `P` the number of distinct permutations.

- Recursive backtracking: O(n² × P) worst-case upper bound for this implementation.
- Iterative next permutation: O(n × P).
- Space complexity: O(n × P) for storing all generated permutations.

The recursive algorithm also uses additional space for the current string, the `used` array and recursive function calls. Both algorithms need to 
store all generated results.




## 5. Benchmark Results

I tested both algorithms using all six official CSES test inputs provided in the template.

Each algorithm was measured seven times for every test case, after one warm-up run. I used the median execution time to reduce the effect of temporary variations in execution time.

The benchmark results were:

**Test case 1**
- Input: `abc`
- Distinct permutations: 6
- Recursive backtracking: 0.001 ms
- Iterative next permutation: 0.000 ms

**Test case 2**
- Input: `aybabtu`
- Distinct permutations: 1,260
- Recursive backtracking: 0.064 ms
- Iterative next permutation: 0.057 ms

**Test case 3**
- Input: `aaaaaaaa`
- Distinct permutations: 1
- Recursive backtracking: 0.000 ms
- Iterative next permutation: 0.000 ms

**Test case 4**
- Input: `abcdefgh`
- Distinct permutations: 40,320
- Recursive backtracking: 3.880 ms
- Iterative next permutation: 3.180 ms

**Test case 5**
- Input: `abz`
- Distinct permutations: 6
- Recursive backtracking: 0.000 ms
- Iterative next permutation: 0.000 ms

**Test case 6**
- Input: `a`
- Distinct permutations: 1
- Recursive backtracking: 0.000 ms
- Iterative next permutation: 0.000 ms

The results show that the iterative algorithm was faster in the two test cases where the execution times were measurable at the displayed precision. 
In the largest test case, containing 40,320 distinct permutations, the iterative algorithm took 3.180 ms compared with 3.880 ms for recursive backtracking.

One possible reason for this difference is that the iterative approach avoids recursive function calls and generates the next permutation by modifying 
the character array through swaps and reversals.

For the smaller test cases, the execution times were too short to show a meaningful difference at three decimal places. A displayed value of 0.000 ms does not mean 
that execution took no time.

These results depend on the input and the hardware used for testing. They should therefore be treated as measurements from my machine rather 
than universal performance results.



## 6. Conclusion

In this deliverable, I implemented two different approaches for generating distinct permutations.

The recursive backtracking approach is my main solution because the task belongs to the Recursion topic. The iterative approach provides another way to solve the same problem and allows me to compare their performance.

Both algorithms produce the expected results, but the iterative implementation was faster in my benchmark. Through this implementation, I gained a better understanding of recursion, backtracking and generating permutations using an iterative approach.
