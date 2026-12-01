module Utils (input, sample, dayFile) where

import Control.Exception (throwIO)
import System.Directory (doesFileExist, getCurrentDirectory)
import System.FilePath ((</>), takeDirectory)
import System.IO.Error (userError)

-- | Walk up from the current directory to the repo root (the dir with mise.toml).
repoRoot :: IO FilePath
repoRoot = getCurrentDirectory >>= walk
  where
    walk dir = do
        found <- doesFileExist (dir </> "mise.toml")
        if found
            then pure dir
            else
                if takeDirectory dir == dir
                    then throwIO (userError "no mise.toml found — run from inside the repo")
                    else walk (takeDirectory dir)

-- | inputs/<year>/day<dd>/<name>
dayFile :: Int -> Int -> String -> IO FilePath
dayFile year day name = do
    root <- repoRoot
    pure (root </> "inputs" </> show year </> ("day" ++ pad day) </> name)

input :: Int -> Int -> IO String
input year day = dayFile year day "input.txt" >>= readFile

sample :: Int -> Int -> IO String
sample year day = do
    path <- dayFile year day "sample.txt"
    exists <- doesFileExist path
    if exists then readFile path else pure ""

pad :: Int -> String
pad n = if n < 10 then '0' : show n else show n
