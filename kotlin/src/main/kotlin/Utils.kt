import java.nio.file.Files
import java.nio.file.Path

/** Input loading, rooted at the repo (the directory holding mise.toml). */
object Utils {
    fun repoRoot(): Path {
        var dir: Path? = Path.of("").toAbsolutePath()
        while (dir != null) {
            if (Files.isRegularFile(dir.resolve("mise.toml"))) return dir
            dir = dir.parent
        }
        error("no mise.toml found — run from inside the repo")
    }

    fun dayFile(year: Int, day: Int, name: String): Path =
        repoRoot()
            .resolve("inputs")
            .resolve(year.toString())
            .resolve("day" + day.toString().padStart(2, '0'))
            .resolve(name)

    fun input(year: Int, day: Int): String = Files.readString(dayFile(year, day, "input.txt"))

    fun sample(year: Int, day: Int): String {
        val path = dayFile(year, day, "sample.txt")
        return if (Files.isRegularFile(path)) Files.readString(path) else ""
    }

    /** Part Two's sample when AoC shows a different one, otherwise Part One's. */
    fun sample2(year: Int, day: Int): String {
        val path = dayFile(year, day, "sample2.txt")
        return if (Files.isRegularFile(path)) Files.readString(path) else sample(year, day)
    }
}
