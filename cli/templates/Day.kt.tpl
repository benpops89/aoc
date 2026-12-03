fun parse(input: String): List<String> = input.lines().filter { it.isNotEmpty() }

fun part1(input: String): Any = TODO("part 1")

fun part2(input: String): Any = TODO("part 2")

fun main() {
    val raw = Utils.input({{YEAR}}, {{DAY}})
    println(part1(raw))
    try {
        println(part2(raw))
    } catch (e: NotImplementedError) {
        // part 2 is not written yet
    }
}
