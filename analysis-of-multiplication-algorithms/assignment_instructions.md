# Assignment Instructions

This assignment has two parts.

---

## Part A

You need to compare the performance of three matrix multiplication algorithms: **Brute Force**, **Naive Divide and Conquer**, and **Strassen's**.

We aim to evaluate the efficiency of these algorithms in terms of time complexity and practical performance for varying matrix sizes.

You need to measure the time required for your implementations. You are free to pick any programming language.

Implement the three algorithms in the same programming language to ensure fair comparisons. You can get the code from the web. However, this is an individual project. You need to do the project alone.

### Requirements
- Generate random matrices of varying sizes (e.g., $4 \times 4$, $8 \times 8$, $512 \times 512$, ...).
- Measure the execution time for each algorithm using a reliable timer. You need only to measure the function that implements the matrix multiplication.
- Compare the time taken by each algorithm for different matrix sizes.
- Use the same input files for all three algorithms.
- Please ignore the first run of your algorithms as they involve memory operations.
- Use an average of multiple runs to mitigate variations.

> **Answer this question:** What is the biggest problem size you can run in two seconds? *(Assuming there are no memory issues)*

---

## Part B

You need to compare the performance of two algorithms used for multiplying large integers. We aim to see at what digit count the overhead of recursion becomes worthwhile compared to the standard approach.

### Algorithms to Implement
- **Grade-School Multiplication (Brute Force):** The classic $n^2$ approach used in manual calculation. You need to implement multiplication.
- **Karatsuba Algorithm:** The fast multiplication algorithm that uses divide and conquer to achieve $n^{1.585}$.

### Input Data
- Generate random large integers of varying lengths (digits).
- Represent integers as arrays/strings of digits (or bits) so that you can test (e.g., hundreds or thousands of digits). *Note: you cannot use normal integer multiplication for this type.*
- Generate random pairs of with varying digit lengths, for example:
  - 10, 50, 100, 200, 500, 1000, 2000 digits, etc.
- For each digit length, generate multiple random test pairs.
- Use the for both algorithms for each size.
- Please ignore the first run of your algorithms as they involve memory operations. Measure only the multiplication part.
- Use an average of multiple runs to mitigate variations.

> **Answer this question:** What is the biggest digit size you can run in one second?

---

## For Both Parts

- Prepare an Excel line chart and show the results of your experiments.
- Prepare a video and upload it to YouTube. In the video, show the execution of your algorithms and their input sizes for two seconds for Part A and one second for Part B. Provide the link to the video along with your report.
- Make a verdict about the practical usage of these algorithms. Is it worth the effort?
- Prepare a single PDF file with your chart, comment, and link, and upload it as your final report.