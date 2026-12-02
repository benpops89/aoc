import kotlin.test.Ignore
import kotlin.test.Test
import kotlin.test.assertEquals

class Day{{DD}}Test {
    @Test
    fun part1OnTheSample() {
        val sample = Utils.sample({{YEAR}}, {{DAY}})
        if (sample.isBlank()) return // paste the sample into inputs/{{YEAR}}/day{{DD}}/sample.txt
        assertEquals("TODO", part1(sample))
    }

    @Test
    @Ignore
    fun part1EdgeCase() {
        // add a boundary case from the mentor brief
    }
}
