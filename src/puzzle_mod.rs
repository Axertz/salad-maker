use std::{error::Error, fmt};
use crate::puzzle_mod;

pub struct PuzzleWord {
    letters: [char; 12],
    letter_freq: [u32; 26],
    pub length: usize,
}

pub struct MinLetterFreqTable {
    pub min_freq: [u32; 26],
}

#[derive(Debug)]
pub struct InvalidCharacters;

impl fmt::Display for InvalidCharacters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid characters")
    }
}

impl Error for InvalidCharacters {}

impl PuzzleWord {
    pub fn new(letters: [char; 12], length: usize) -> Result<Self, InvalidCharacters> {
        let mut letter_freq: [u32; 26] = [0; 26];
        for i in 0..length {
            let mut letter_i = letters[i] as usize;
            if letter_i >= 65 && letter_i <= 90 {
                letter_i = letter_i + 32;
            } else if letter_i >= 97 && letter_i <= 122 {} else {
                return Err(InvalidCharacters);
            }
            letter_freq[letter_i - 97] = letter_freq[letter_i - 97] + 1;
        }
        Ok(Self {
            letters,
            letter_freq,
            length
        })
    }
}

impl MinLetterFreqTable {
    pub fn new(puzzle_words: &Vec<PuzzleWord>) -> Self {
        let mut min_freq: [u32; 26] = [0; 26];
        for puzzle_word in puzzle_words {
            for i in 0..26 {
                if puzzle_word.letter_freq[i] > min_freq[i] {
                    min_freq[i] = puzzle_word.letter_freq[i];
                }
            }
        }
        Self {
            min_freq,
        }
    }

    pub fn min_letter_count(&self) -> u32 {
        let mut count = 0;
        for i in 0..26 {
            count += self.min_freq[i];
        }
        count
    }
}

impl fmt::Display for PuzzleWord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.letters[0..self.length].iter().collect::<String>())
    }
}

pub fn add_frequencies(frequencies: &mut [ u32; 26 ], puzzle_word: &PuzzleWord) {
    for i in 0..26 {
        frequencies[i] += puzzle_word.letter_freq[i];
    }
}

pub fn subtract_frequencies(frequencies: &mut [ u32; 26 ], puzzle_word: &PuzzleWord) {
    for i in 0..26 {
        frequencies[i] -= puzzle_word.letter_freq[i];
    }
}