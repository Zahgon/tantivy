use std::cmp::Ordering;
use std::io;
use std::io::{Read, Write};
use common::*;
use crate::tokenizer::{Token, TokenStream};
/// Struct representing pre-tokenized text
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Eq, PartialEq)]
pub struct PreTokenizedString {
    /// Original text
    pub text: String,
    /// Tokens derived from the text
    pub tokens: Vec<Token>,
}
impl Ord for PreTokenizedString {
    fn cmp(&self, other: &Self) -> Ordering {
        panic!("STUB: not implemented");
    }
}
impl PartialOrd for PreTokenizedString {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        panic!("STUB: not implemented");
    }
}
impl BinarySerializable for PreTokenizedString {
    fn serialize<W: Write + ?Sized>(&self, writer: &mut W) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        panic!("STUB: not implemented");
    }
}
/// [`TokenStream`] implementation which wraps [`PreTokenizedString`]
pub struct PreTokenizedStream {
    tokenized_string: PreTokenizedString,
    current_token: i64,
}
impl From<PreTokenizedString> for PreTokenizedStream {
    fn from(s: PreTokenizedString) -> PreTokenizedStream {
        panic!("STUB: not implemented");
    }
}
impl TokenStream for PreTokenizedStream {
    fn advance(&mut self) -> bool {
        panic!("STUB: not implemented");
    }
    fn token(&self) -> &Token {
        panic!("STUB: not implemented");
    }
    fn token_mut(&mut self) -> &mut Token {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_tokenized_stream() {
        let tok_text = PreTokenizedString {
            text: String::from("A a"),
            tokens: vec![
                Token { offset_from : 0, offset_to : 1, position : 0, text :
                String::from("A"), position_length : 1, }, Token { offset_from : 2,
                offset_to : 3, position : 1, text : String::from("a"), position_length :
                1, },
            ],
        };
        let mut token_stream = PreTokenizedStream::from(tok_text.clone());
        for expected_token in tok_text.tokens {
            assert!(token_stream.advance());
            assert_eq!(token_stream.token(), & expected_token);
        }
        assert!(! token_stream.advance());
    }
}
