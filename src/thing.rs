// #![allow(unused)]
use phf::{Map, phf_map};
use keytap::{Key};

static CHAR_TO_KEY : Map<char,Key> = phf_map! { // Could be a HashMap in the function it's used in? idk if this is better performance wise
    'U' => Key::ArrowUp,                        // IDK how I would even determine that
    'D' => Key::ArrowDown,
    'L' => Key::ArrowLeft,
    'R' => Key::ArrowRight,
};

static CHAR_TO_ARROWS : Map<char, char> = phf_map! { // See ^
    'U' => '↑',
    'D' => '↓',
    'L' => '←',
    'R' => '→',
};

pub struct Sequence {
    pub name : String,
    pub input_string : String,
    // pub arrows : Vec<Key>,
}

impl Sequence {
    pub fn to_keys(&self) -> Vec<Key> {
        let mut key_vec : Vec<Key> = Vec::new();
        for c in self.input_string.to_ascii_uppercase().chars() {
            key_vec.push(*CHAR_TO_KEY.get(&c).unwrap_or_else(|| panic!("Error: invalid input: {}", c.to_string())));
        }
        return key_vec;
    }
}

impl ToString for Sequence {
    fn to_string(&self) -> String {
        let mut out : String = "".to_string();
        for c in self.input_string.to_ascii_uppercase().chars() {
            out.push(*CHAR_TO_ARROWS.get(&c).unwrap_or_else(|| panic!("Error: invalid input: {}", c.to_string())));
        }
        return out;
    }
}
