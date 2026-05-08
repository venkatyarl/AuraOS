#[derive(Debug, Clone, PartialEq)]
pub enum RedirectKind { Out, Append, In }

#[derive(Debug, Clone, PartialEq)]
pub struct Redirect {
    pub kind: RedirectKind,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub argv: Vec<String>,
    pub redirects: Vec<Redirect>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pipeline {
    pub commands: Vec<Command>,
    pub background: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub pipelines: Vec<Pipeline>,
}

pub fn parse(input: &str) -> Result<Program, String> {
    let mut pipelines = Vec::new();
    let mut current_pipeline = Vec::new();
    let mut current_cmd: Option<Command> = None;
    let mut tokens = tokenize(input)?;
    if tokens.last() != Some(&Token::Eof) { tokens.push(Token::Eof); }

    for tok in tokens {
        match tok {
            Token::Eof | Token::Semicolon => {
                if let Some(cmd) = current_cmd.take() { current_pipeline.push(cmd); }
                if !current_pipeline.is_empty() {
                    pipelines.push(Pipeline { commands: current_pipeline, background: false });
                    current_pipeline = Vec::new();
                }
            }
            Token::Background => {
                if let Some(cmd) = current_cmd.take() { current_pipeline.push(cmd); }
                if !current_pipeline.is_empty() {
                    let mut pl = Pipeline { commands: current_pipeline, background: false };
                    pl.background = true;
                    pipelines.push(pl);
                    current_pipeline = Vec::new();
                }
            }
            Token::Pipe => {
                if let Some(cmd) = current_cmd.take() { current_pipeline.push(cmd); }
                else { return Err("unexpected pipe".into()); }
            }
            Token::Word(word) => {
                if current_cmd.is_none() {
                    current_cmd = Some(Command { argv: vec![word], redirects: Vec::new() });
                } else {
                    current_cmd.as_mut().unwrap().argv.push(word);
                }
            }
            Token::RedirectOut => {
                return Err("redirect parsing not fully implemented".into());
            }
            Token::RedirectAppend => {
                return Err("redirect parsing not fully implemented".into());
            }
            Token::RedirectIn => {
                return Err("redirect parsing not fully implemented".into());
            }
        }
    }

    if pipelines.is_empty() && current_pipeline.is_empty() {
        return Err("empty command".into());
    }
    Ok(Program { pipelines })
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Word(String), Pipe, RedirectOut, RedirectAppend, RedirectIn,
    Background, Semicolon, Eof,
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            ' ' | '\t' => { chars.next(); }
            '|' => { chars.next(); tokens.push(Token::Pipe); }
            '&' => { chars.next(); tokens.push(Token::Background); }
            ';' => { chars.next(); tokens.push(Token::Semicolon); }
            '>' => {
                chars.next();
                if chars.peek() == Some(&'>') { chars.next(); tokens.push(Token::RedirectAppend); }
                else { tokens.push(Token::RedirectOut); }
            }
            '<' => { chars.next(); tokens.push(Token::RedirectIn); }
            '"' => {
                chars.next();
                let mut word = String::new();
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some(c) => word.push(c),
                        None => return Err("unterminated string".into()),
                    }
                }
                tokens.push(Token::Word(word));
            }
            '\'' => {
                chars.next();
                let mut word = String::new();
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(c) => word.push(c),
                        None => return Err("unterminated string".into()),
                    }
                }
                tokens.push(Token::Word(word));
            }
            _ => {
                let mut word = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_whitespace() || c == '|' || c == '&' || c == ';' || c == '>' || c == '<' {
                        break;
                    }
                    word.push(c);
                    chars.next();
                }
                if !word.is_empty() { tokens.push(Token::Word(word)); }
            }
        }
    }
    tokens.push(Token::Eof);
    Ok(tokens)
}
