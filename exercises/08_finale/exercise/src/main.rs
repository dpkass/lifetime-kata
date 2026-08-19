use require_lifetimes::require_lifetimes;

use crate::MatcherToken::{OneOfText, RawText, WildCard};

#[derive(Debug, PartialEq, Eq)]
enum MatcherToken<'a> {
    /// This is just text without anything special.
    RawText(&'a str),
    /// This is when text could be any one of multiple
    /// strings. It looks like `(one|two|three)`, where
    /// `one`, `two` or `three` are the allowed strings.
    OneOfText(Vec<&'a str>),
    /// This is when you're happy to accept any single character.
    /// It looks like `.`
    WildCard,
}

#[derive(Debug, PartialEq, Eq)]
struct Matcher<'a> {
    /// This is the actual text of the matcher
    text: &'a str,
    /// This is a vector of the tokens inside the expression.
    tokens: Vec<MatcherToken<'a>>,
    /// This keeps track of the most tokens that this matcher has matched.
    most_tokens_matched: usize,
}

impl<'a> Matcher<'a> {
    /// This should take a string reference, and return
    /// an `Matcher` which has parsed that reference.
    #[require_lifetimes]
    fn new(text: &'a str) -> Option<Matcher<'a>> {
        let mut tokens = Vec::new();

        let mut current = text;
        loop {
            let Some(first_char) = current.chars().next() else {
                break;
            };

            let (token, remaining) = match first_char {
                '.' => (WildCard, &current[1..]),
                '(' => {
                    let Some(end) = current.find(')') else {
                        return None;
                    };
                    let one_of_text = &current[1..end];
                    (OneOfText(one_of_text.split('|').collect()), &current[end + 1..])
                }
                _ => {
                    let end = current.find(['(', '.']).unwrap_or(current.len());
                    let raw_text = &current[..end];
                    (RawText(raw_text), &current[end..])
                }
            };

            current = remaining;
            tokens.push(token);
        }

        Some(Matcher {
            text,
            tokens,
            most_tokens_matched: 0,
        })
    }

    /// This should take a string, and return a vector of tokens, and the corresponding part
    /// of the given string. For examples, see the test cases below.
    #[require_lifetimes]
    fn match_string<'b, 'c>(&'b mut self, string: &'c str) -> Vec<(&'b MatcherToken<'a>, &'c str)> {
        let mut result = Vec::new();

        let mut current = string;
        for token in &self.tokens {
            let matched = match token {
                WildCard => current.chars()
                    .next()
                    .map(|c| c.len_utf8()),

                RawText(text) => {
                    if current.starts_with(text) {
                        Some((*text).len())
                    } else {
                        None
                    }
                },

                OneOfText(options) => {
                    options.iter()
                        .copied()
                        .find(|&o| current.starts_with(o))
                        .map(|o| o.len())
                },
            };

            let Some(matched) = matched else {
                break;
            };

            result.push((token, &current[..matched]));
            current = &current[matched..];
        }

        if result.len() > self.most_tokens_matched {
            self.most_tokens_matched = result.len();
        }

        result
    }
}

fn main() {
    unimplemented!()
}

#[cfg(test)]
mod test {
    use super::{Matcher, MatcherToken};
    #[test]
    fn simple_test() {
        let match_string = "abc(d|e|f).".to_string();
        let mut matcher = Matcher::new(&match_string).unwrap();

        assert_eq!(matcher.most_tokens_matched, 0);

        {
            let candidate1 = "abcge".to_string();
            let result = matcher.match_string(&candidate1);
            assert_eq!(result, vec![(&MatcherToken::RawText("abc"), "abc"),]);
            assert_eq!(matcher.most_tokens_matched, 1);
        }

        {
            // Change 'e' to '💪' if you want to test unicode.
            let candidate1 = "abcde".to_string();
            let result = matcher.match_string(&candidate1);
            assert_eq!(
                result,
                vec![
                    (&MatcherToken::RawText("abc"), "abc"),
                    (&MatcherToken::OneOfText(vec!["d", "e", "f"]), "d"),
                    (&MatcherToken::WildCard, "e") // or '💪'
                ]
            );
            assert_eq!(matcher.most_tokens_matched, 3);
        }
    }

    #[test]
    fn broken_matcher() {
        let match_string = "abc(d|e|f.".to_string();
        let matcher = Matcher::new(&match_string);
        assert_eq!(matcher, None);
    }
}
