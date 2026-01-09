mod puzzle_mod;
mod pgraph_mod;

use macroquad::miniquad::CursorIcon::Default;
use macroquad::prelude::*;
use std::{error::Error, fmt, string};

use macroquad::ui::{
    hash, root_ui,
    widgets::{self, Group},
    Drag, Ui,
};

#[macroquad::main("Untitled")]
async fn main() {
    let mut new_word = String::new();
    let mut puzzle_words: Vec<puzzle_mod::PuzzleWord> = Vec::new();
    let mut total_frequencies: [ u32; 26 ] = [ 0; 26 ];
    let mut pgraph = pgraph_mod::PGraph::new(4, 12);
    pgraph.compile_paths(); //add error handling here

    loop {
        let mut index_to_remove: Option<usize> = None;
        let mut puzzle_word_to_add: Option<puzzle_mod::PuzzleWord> = None;
        let min_frequencies: puzzle_mod::MinLetterFreqTable = puzzle_mod::MinLetterFreqTable::new(&puzzle_words);
        clear_background(WHITE);

        widgets::Window::new(hash!(), vec2(200., 200.), vec2(300., 300.))
            .ui(&mut *root_ui(), |ui| {
                for i in 0u8..26 {
                    let letter = (i + 97u8) as char;
                    ui.label(Vec2::new(120., 20.+10.*(i as f32)), letter.to_string().as_str());
                    ui.label(Vec2::new(160., 20.+10.*(i as f32)), total_frequencies[i as usize].to_string().as_str());
                    ui.label(Vec2::new(200., 20.+10.*(i as f32)), letter.to_string().as_str());
                    ui.label(Vec2::new(240., 20.+10.*(i as f32)), min_frequencies.min_freq[i as usize].to_string().as_str());
                }
                for i in 0..puzzle_words.len() {
                    ui.label(Vec2::new(10., 20.+20.*(i as f32)), puzzle_words[i].to_string().as_str());
                    if ui.button(vec2(60., 20.+20.*(i as f32)), "Remove") {
                        puzzle_mod::subtract_frequencies(&mut total_frequencies, &puzzle_words[i]);
                        index_to_remove = Some(i);
                    }
                }
                ui.input_text(hash!(), "", &mut new_word);
                if ui.button(vec2(60., 0.), "Add") {
                    let word_length = new_word.len();
                    if word_length >= 4 && word_length <= 12 {
                        let new_test_letters = new_word.as_str().chars().collect::<Vec<char>>();
                        let mut new_test_chars: [ char; 12 ] = [ 'a'; 12 ];
                        let mut i: usize = 0;
                        for char in new_test_letters {
                            new_test_chars[i] = char;
                            i += 1;
                        }
                        let new_test_word_result = puzzle_mod::PuzzleWord::new(new_test_chars, word_length);
                        match new_test_word_result {
                            Ok(puzzle_word) => {
                                puzzle_mod::add_frequencies(&mut total_frequencies, &puzzle_word);
                                puzzle_word_to_add = Some(puzzle_word);
                            },
                            Err(error) => eprintln!("{}", error),
                        };
                    }
                    new_word = "".to_string();
                }
            });
        match puzzle_word_to_add {
            Some(puzzle_word) => { puzzle_words.push(puzzle_word); },
            None => {}
        }
        match index_to_remove {
            Some(i) => { puzzle_words.swap_remove(i); },
            None => {}
        }
        next_frame().await;
    }
}