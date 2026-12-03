import kotlin.test.Test
import kotlin.test.assertEquals

class Day01Test {
    @Test
    fun part1OnTheSample() {
        val sample = Utils.sample(2026, 1)
        if (sample.isBlank()) return // paste the sample into inputs/2026/day01/sample.txt
        assertEquals(186276, part1(sample))
    }

    @Test
    fun part2OnTheSample() {
        val sample2 = Utils.sample2(2026, 1)
        if (sample2.isBlank()) return
        assertEquals(193050, part2(sample2))
    }

    // add a boundary case from the mentor brief here, as another test method.
}
