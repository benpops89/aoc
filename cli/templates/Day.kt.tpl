fun parse(input: String): List<String> = input.lines().filter { it.isNotEmpty() }

fun part1(input: String): Any = TODO("part 1")

fun part2(input: String): Any = TODO("part 2")

fun main(args: Array<String>) {
    val raw = Utils.input({{YEAR}}, {{DAY}})
    println(if (args.firstOrNull() == "2") part2(raw) else part1(raw))
}
