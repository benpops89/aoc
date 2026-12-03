import kotlin.test.Test
import kotlin.test.assertEquals

class Day{{DD}}Test {
    @Test
    fun part1OnTheSample() {
        val sample = Utils.sample({{YEAR}}, {{DAY}})
        if (sample.isBlank()) return // paste the sample into inputs/{{YEAR}}/day{{DD}}/sample.txt
        assertEquals({{ANSWER}}, part1(sample))
    }

{{PART_TWO_TEST_KT}}
    // add a boundary case from the mentor brief here, as another test method.
}
