module Main (main) where

import Data.Char (isSpace)
import Test.Hspec

import Day{{DD}}.Solution (part1)
import Utils (sample)

main :: IO ()
main = hspec $ describe "day {{DD}}" $ do
    it "solves part 1 on the sample" $ do
        raw <- sample {{YEAR}} {{DAY}}
        if all isSpace raw
            then pendingWith "paste the sample into inputs/{{YEAR}}/day{{DD}}/sample.txt"
            else part1 raw `shouldBe` "TODO"
