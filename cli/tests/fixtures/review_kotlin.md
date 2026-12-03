Rebuilding the queue on every pass is the bottleneck; `java.util.PriorityQueue` gives the
same result in O(n log n).

```kotlin
fun part1Optimised(input: String): Int =
    input.lines().filter { it.isNotBlank() }.sumOf { it.toInt() }


fun part2Optimised(input: String): Int {
    val queue = java.util.PriorityQueue<Int>()
    input.lines().filter { it.isNotBlank() }.forEach { queue.add(it.toInt()) }
    return queue.size
}
```
