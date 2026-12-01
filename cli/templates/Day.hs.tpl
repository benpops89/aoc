module Main (main) where

import Day{{DD}}.Solution (part1, part2)
import Utils (input)

main :: IO ()
main = do
    raw <- input {{YEAR}} {{DAY}}
    putStrLn ("part 1: " ++ part1 raw)
    putStrLn ("part 2: " ++ part2 raw)
