use crate::tokenizer::{Token, TokenStream, Tokenizer};
#[derive(Clone)]
pub(crate) struct EmptyTokenizer;
impl Tokenizer for EmptyTokenizer {
    type TokenStream<'a> = EmptyTokenStream;
    fn token_stream(&mut self, _text: &str) -> EmptyTokenStream {
        panic!("STUB: not implemented");
    }
}
#[derive(Default)]
pub struct EmptyTokenStream {
    token: Token,
}
impl TokenStream for EmptyTokenStream {
    fn advance(&mut self) -> bool {
        panic!("STUB: not implemented");
    }
    fn token(&self) -> &super::Token {
        panic!("STUB: not implemented");
    }
    fn token_mut(&mut self) -> &mut super::Token {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use crate::tokenizer::{TokenStream, Tokenizer};
    #[test]
    fn test_empty_tokenizer() {
        let mut tokenizer = super::EmptyTokenizer;
        let mut empty = tokenizer.token_stream("whatever string");
        assert!(! empty.advance());
    }
}
