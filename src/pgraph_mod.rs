use std::{error::Error, fmt};
use crate::puzzle_mod;
#[derive(Debug)]
pub struct ImpossiblePuzzle;

impl fmt::Display for ImpossiblePuzzle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Impossible puzzle")
    }
}

impl Error for ImpossiblePuzzle {}
struct PathGroup {
    length: usize,
    paths: Vec<[ char; 16 ]>
}
pub struct PGraph {
    letters: [ Option<char>; 16 ],
    min_word_length: u32,
    max_word_length: u32,
    path_groups: Vec<PathGroup>,
    is_compiled: bool,
}

impl PGraph {
    pub fn new(min_word_length: u32, max_word_length: u32) -> Self {
        let letters: [ Option<char>; 16 ] = [ None; 16 ];
        let path_groups: Vec<PathGroup> = vec!();
        let is_compiled = false;
        Self {
            letters,
            min_word_length,
            max_word_length,
            path_groups,
            is_compiled,
        }
    }

    pub fn compile_paths(&mut self) {
        for i in self.min_word_length..self.max_word_length {
            let mut paths: Vec<[ char; 16 ]> = vec!();
        }
        self.is_compiled = true;
    }

    fn path_count(&self) -> u32 {
        let mut path_count = 0;
        for group in &self.path_groups {
            path_count += group.paths.len() as u32;
        }
        path_count
    }

    pub fn clear(&mut self) {
        self.letters = [ None; 16 ];
    }

    pub fn try_to_construct_puzzle(&mut self) -> Result<&mut Self, ImpossiblePuzzle> {
        if !self.is_compiled {
            return Err(ImpossiblePuzzle);
        }
        // Code goes here
        Ok(self)
    }
}