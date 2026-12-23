#[derive(Debug, Clone)]
pub enum Vdf {
    Text(String),
    Block(Vec<(String, Vdf)>),
}

impl Vdf {
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Block(entries) => entries
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(key))
                .map(|(_, value)| value),
            Vdf::Text(_) => None,
        }
    }

    pub fn path(&self, keys: &[&str]) -> Option<&Vdf> {
        keys.iter().try_fold(self, |node, key| node.get(key))
    }

    pub fn text(&self, key: &str) -> Option<&str> {
        match self.get(key) {
            Some(Vdf::Text(value)) => Some(value),
            _ => None,
        }
    }

    pub fn number(&self, key: &str) -> Option<u64> {
        self.text(key)?.parse().ok()
    }

    pub fn entries(&self) -> &[(String, Vdf)] {
        match self {
            Vdf::Block(entries) => entries,
            Vdf::Text(_) => &[],
        }
    }
}

enum Token {
    Text(String),
    Open,
    Close,
}

fn tokenize(source: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();
    while let Some(current) = chars.next() {
        match current {
            '{' => tokens.push(Token::Open),
            '}' => tokens.push(Token::Close),
            '"' => {
                let mut value = String::new();
                while let Some(next) = chars.next() {
                    match next {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => value.push('\n'),
                            Some('t') => value.push('\t'),
                            Some(escaped) => value.push(escaped),
                            None => break,
                        },
                        other => value.push(other),
                    }
                }
                tokens.push(Token::Text(value));
            }
            '/' if chars.peek() == Some(&'/') => {
                for next in chars.by_ref() {
                    if next == '\n' {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    tokens
}

fn parse_block(tokens: &mut std::vec::IntoIter<Token>, depth: usize) -> Vdf {
    let mut entries = Vec::new();
    while let Some(token) = tokens.next() {
        let key = match token {
            Token::Text(key) => key,
            Token::Close => break,
            Token::Open => continue,
        };
        match tokens.next() {
            Some(Token::Text(value)) => entries.push((key, Vdf::Text(value))),
            Some(Token::Open) if depth < 64 => entries.push((key, parse_block(tokens, depth + 1))),
            _ => break,
        }
    }
    Vdf::Block(entries)
}

pub fn parse(source: &str) -> Vdf {
    parse_block(&mut tokenize(source).into_iter(), 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_nested_values_and_escapes() {
        let root = parse("\"a\"\n{\n \"path\" \"C:\\\\Games\\\\X\"\n \"b\" { \"n\" \"42\" }\n}\n");
        assert_eq!(root.path(&["a"]).unwrap().text("path"), Some("C:\\Games\\X"));
        assert_eq!(root.path(&["A", "b"]).unwrap().number("n"), Some(42));
    }

    #[test]
    fn survives_truncated_input() {
        parse("\"a\" { \"b\" \"unterminated");
        parse("}}}{{{");
    }
}
