use std::fmt::Display;
use subenum::subenum;

use crate::types::Span;

#[subenum(Delimeter)]
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum TokenKind {
    Eof = 0,

    Selff,
    Int,
    Float,
    Ident,
    String,
    ColonColon,
    #[subenum(Delimeter)]
    LParen,
    #[subenum(Delimeter)]
    RParen,
    #[subenum(Delimeter)]
    LCurly,
    #[subenum(Delimeter)]
    RCurly,
    #[subenum(Delimeter)]
    LSquare,
    #[subenum(Delimeter)]
    RSquare,
    Comma,
    Dot,
    Colon,
    Semi,
    Plus,
    Minus,
    Star,
    Slash,
    Equal,
    Fn,
    Return,
    If,
    Else,
    While,
    Foreach,
    In,
    #[subenum(Delimeter)]
    Gt,
    #[subenum(Delimeter)]
    Lt,
    EqEq,
    Import,
    Extern,
    From,
    Bang,
    NEq,
    PlusEq,
    MinusEq,
    MinusMinus,
    StarEq,
    SlashEq,
    GtEq,
    LtEq,
    Declare,
    PlusPlus,
    Amp,
    And,
    Elif,
    Var,
    Let,
    Enum,
    At,
    Foreign,
    Or,
    Bar,
    True,
    False,
    Type,
    As,
    Struct,
    Trait,
    Impl,
    For,
    OrText,
    AndText,
    Ellipse,
    Match,
    FatArrow,
    Arrow,
    Unknown,
    Use,
    Mut,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum WrapperKind {
    Paren,   // (...)
    Bracket, // [...]
    Curly,   // {...}
    Generic, // <...>
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum TokenTree {
    Token(Token),
    Group {
        kind: WrapperKind,
        stream: Vec<TokenTree>,
        span: Span,
    },
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub text: String, // String_View
    pub line: usize,
    pub column: usize,
    pub jump: usize,
    pub span: Span,
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:<8} =: {:?}", format!("{:?}", self.kind), self.text)
    }
}

impl Token {
    pub fn make(kind: TokenKind, text: String, line: usize, column: usize, jump: usize) -> Self {
        Token {
            kind,
            text,
            line,
            column,
            jump,
            span: Span { start: 0, end: 0 },
        }
    }
}

#[derive(Debug)]
pub struct Lexer<'a> {
    pub start: usize,
    pub pos: usize,
    pub line: usize,
    pub column: usize,
    pub src_sv: &'a str,
    pub current_module: String,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Lexer<'a> {
        Lexer {
            start: 0,
            pos: 0,
            line: 1,
            column: 1,
            current_module: String::new(),
            src_sv: source,
        }
    }

    pub fn get(&self) -> Option<char> {
        self.src_sv.get(self.pos..)?.chars().next()
    }

    pub fn peek(&self, c: char) -> bool {
        self.get() == Some(c)
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.get()?;

        self.pos += ch.len_utf8();

        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        Some(ch)
    }

    pub fn eat(&mut self, expected: &str) -> bool {
        if !self.src_sv[self.pos..].starts_with(expected) {
            return false;
        }

        for _ in expected.chars() {
            self.bump();
        }

        true
    }

    fn combine(&mut self, patterns: &[(&str, TokenKind)]) -> TokenKind {
        for (pat, val) in patterns.iter() {
            if self.eat(&pat[1..]) {
                return val.clone();
            }
        }
        TokenKind::Unknown
    }

    pub fn emit(&mut self, kind: TokenKind) -> Option<Token> {
        let text = self.src_sv[self.start..self.pos].to_string();
        let mut token = Token::make(kind, text, self.line, self.column, self.pos - self.start); // used to be end. lets see

        token.span = Span {
            start: self.start,
            end: self.pos,
        };
        Some(token)
    }

    pub fn wrap(&mut self) -> Vec<TokenTree> {
        // CREDIT: https://github.com/lyre-lang/lyric/blob/master/src/lexer/rules/delimiter.rs
        #[derive(Debug)]
        // This is a structure for groups which is still in process!!
        struct Trailing {
            pub expecting: WrapperKind,
            pub stream: Vec<TokenTree>,
            pub pin: usize,
        }

        let mut content: Vec<TokenTree> = Vec::new(); // Output
        let mut stack: Vec<Trailing> = Vec::new();

        // `angle` is enabled only where `<...>` can syntactically be a type:
        //
        //   fn id<T>(...): Option<T> { ... }
        //   struct Vec<T> { ... }
        //   impl<T> Foo<T> for Bar<T> { ... }
        //   Option::<i32>::Some(1)          // turbofish
        //
        // Everywhere else (notably expressions) `<` and `>` stay ordinary
        // comparison tokens, so `2 < 4 && 4 > 3` is not grouped as a generic.
        let mut angle = false;
        // For `fn`/`impl`, `{` starts executable code, so it must end the
        // type context. For `struct`/`enum`/`trait`, `{` starts more types.
        let mut brace_ends_angle = false;
        let mut turbofish = false;

        // The stack will get updated on everytime when the loop finds a opening delimiter
        // It's named stack, because it's the samethingy for delimiters (Last In First Out)
        // Basicly if you write something like [ ( {...} ) ]
        // As you see the bracket opened first needs to be closed lastly!!

        // Let's start with a loop, we need to inspect every token passed

        while let Some(token) = self.next() {
            if token.kind == TokenKind::Eof {
                break;
            }

            let in_generic = stack
                .iter()
                .any(|group| group.expecting == WrapperKind::Generic);
            let in_bracket = stack
                .iter()
                .any(|group| group.expecting == WrapperKind::Bracket);

            // `<` can only open a generic group when we are already in a type
            // context, directly after a turbofish `::`, or nested inside an
            // existing generic.
            let angle_allowed = angle || turbofish || in_generic;

            // Declaration keywords start a type context. The body opening
            // brace (or a body-less signature's `;`) ends it. A `fn` inside a
            // trait/impl body starts a new one.
            match token.kind {
                TokenKind::Fn | TokenKind::Impl => {
                    angle = true;
                    brace_ends_angle = true;
                }
                TokenKind::Struct | TokenKind::Enum | TokenKind::Trait | TokenKind::Type => {
                    angle = true;
                    brace_ends_angle = false;
                }
                TokenKind::LCurly if brace_ends_angle => angle = false,
                // Leaving a declaration body.
                TokenKind::RCurly => angle = false,
                // A `;` ends a body-less signature, but not an array type's
                // length (`[T; N]`), which is still part of the signature.
                TokenKind::Semi if !in_bracket => angle = false,
                _ => {}
            }

            // The turbofish flag only applies to the token right after `::`.
            // Set it at the end of this iteration for the next token.
            let next_turbofish = token.kind == TokenKind::ColonColon;

            let Ok(delim) = Delimeter::try_from(token.kind.clone()) else {
                let tree = TokenTree::Token(token);
                if let Some(group) = stack.last_mut() {
                    group.stream.push(tree);
                } else {
                    content.push(tree);
                }
                turbofish = next_turbofish;
                continue;
            };

            // use TokenKind::*;
            use Delimeter::*;
            // If the current token is kind of a delimiter...
            // We will continue with some information!
            let (delimiter, opening, closing) = match delim {
                LParen | RParen => (WrapperKind::Paren, LParen, RParen),
                RSquare | LSquare => (WrapperKind::Bracket, LSquare, RSquare),
                LCurly | RCurly => (WrapperKind::Curly, LCurly, RCurly),
                // A `>` only closes a group when a Generic is actually open;
                // otherwise it is a comparison operator and stays a plain token.
                Gt if matches!(stack.last(), Some(open) if open.expecting == WrapperKind::Generic) => {
                    (WrapperKind::Generic, Lt, Gt)
                }
                Lt if angle_allowed => (WrapperKind::Generic, Lt, Gt),
                Lt | Gt => {
                    let tree = TokenTree::Token(token);
                    if let Some(group) = stack.last_mut() {
                        group.stream.push(tree);
                    } else {
                        content.push(tree);
                    }
                    turbofish = next_turbofish;
                    continue;
                }
            };

            turbofish = next_turbofish;
            if delim == opening {
                stack.push(Trailing {
                    expecting: delimiter,
                    stream: Vec::new(),
                    pin: token.span.start,
                });
            } else if delim == closing {
                if let Some(closed) = stack.pop() {
                    // Don't forget that we used .pop on the 'stack' before the process
                    // It means if you try to get the latest element in the stack
                    // you'll get the 2nd element from the last.
                    if closed.expecting != delimiter {
                        let mut quit = false;
                        for unclosed in stack.iter().rev() {
                            if unclosed.expecting == delimiter {
                                println!("Forgot to close one delimiter: {:?}", closed.expecting);
                                quit = true;
                                break;
                            }
                        }
                        if quit {
                            stack.pop();
                            continue;
                        }
                        println!(
                            "Expected {:?} but found {:?} instead",
                            closed.expecting, delimiter
                        );
                        continue;
                    }
                    let group = TokenTree::Group {
                        kind: delimiter,
                        stream: closed.stream,
                        span: Span {
                            start: closed.pin,
                            end: token.span.end,
                        },
                    };
                    // If a group is alone in the stack it can pushed in to content directly!!
                    if stack.is_empty() {
                        content.push(group);
                    } else {
                        // But if it's not, it will be pushed in to previous group's content
                        println!("{:?}", stack.len());
                        let previous = stack.len() - 1;
                        stack.get_mut(previous).unwrap().stream.push(group);
                    }
                    continue;
                } else {
                    // This block works when the delimiter closed without opening it -> ...]
                    panic!(
                        "You tried to close a {:?} but it was never opened! Missing {:?}",
                        delimiter, opening
                    )
                }
            } else {
                print!("Testing somethingy!")
            }
        }
        // If stack is still full after we inspected all tokens,
        // it means there is some delimiters which is not closed!
        for i in stack {
            println!("Expected: {:?} at {:?}", i.expecting, i.pin);
        }

        content
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        use TokenKind::*;

        if self.pos > self.src_sv.len() {
            return None;
        }

        loop {
            if self.pos >= self.src_sv.len() {
                self.start = self.pos;

                let token = self.emit(Eof);

                self.pos += 1;

                return token;
            }

            let c = self.get()?;

            if c == ' ' || c == '\t' || c == '\r' {
                self.pos += 1;
                self.column += 1;
                continue;
            }

            if c == '\n' {
                self.pos += 1;
                self.line += 1;
                self.column = 1;
                continue;
            }

            self.start = self.pos;

            if c.is_ascii_alphabetic() || c == '_' {
                while self.pos < self.src_sv.len() {
                    let Some(ch) = self.get() else {
                        break;
                    };

                    if !(ch == '_' || ch.is_ascii_alphanumeric()) {
                        break;
                    }

                    self.pos += 1;
                    self.column += 1;
                }

                let text = self.src_sv.get(self.start..self.pos).unwrap().to_string();

                let kind = match text.as_str() {
                    "fn" => Fn,
                    "return" => Return,
                    "if" => If,
                    "else" => Else,
                    "elif" => Elif,
                    "enum" => Enum,
                    "struct" => Struct,
                    "foreach" => Foreach,
                    "in" => In,
                    "import" => Import,
                    "extern" => Extern,
                    "var" => Var,
                    "let" => Let,
                    "from" => From,
                    "while" => While,
                    "foreign" => Foreign,
                    "false" => False,
                    "true" => True,
                    "as" => As,
                    "trait" => Trait,
                    "impl" => Impl,
                    "for" => For,
                    "or" => OrText,
                    "and" => AndText,
                    "self" => Selff,
                    "match" => Match,
                    "use" => Use,
                    "mut" => Mut,
                    _ => Ident,
                };

                return self.emit(kind);
            }

            if c.is_ascii_digit() {
                let mut dot = false;

                while self.pos < self.src_sv.len() {
                    let Some(ch) = self.get() else {
                        break;
                    };

                    if ch == '.' {
                        if dot {
                            break;
                        }

                        dot = true;
                    } else if !ch.is_ascii_digit() {
                        break;
                    }

                    self.pos += 1;
                    self.column += 1;
                }

                let kind = if dot { Float } else { Int };
                return self.emit(kind);
            }

            if c == '"' {
                self.pos += 1;
                self.column += 1;
                self.start = self.pos;

                while let Some(ch) = self.get() {
                    if ch == '"' {
                        break;
                    }

                    if ch == '\n' {
                        self.line += 1;
                        self.column = 1;
                    } else {
                        self.column += 1;
                    }

                    self.pos += 1;
                }

                let closed = self.get() == Some('"');
                let kind = if closed { String } else { Unknown };
                let token = self.emit(kind);

                if closed {
                    self.pos += 1;
                    self.column += 1;
                }

                return token;
            }

            if c == '/' {
                self.pos += 1;
                self.column += 1;

                if self.get() == Some('/') {
                    while let Some(ch) = self.get() {
                        if ch == '\n' {
                            break;
                        }

                        self.pos += 1;
                        self.column += 1;
                    }

                    continue;
                } else if self.get() == Some('*') {
                    self.pos += 1;
                    self.column += 1;

                    let mut closed = false;

                    while let Some(ch) = self.get() {
                        if ch == '\n' {
                            self.line += 1;
                            self.column = 1;
                            self.pos += 1;
                        } else if ch == '*' {
                            self.pos += 1;
                            self.column += 1;

                            if self.get() == Some('/') {
                                self.pos += 1;
                                self.column += 1;
                                closed = true;
                                break;
                            }
                        } else {
                            self.pos += 1;
                            self.column += 1;
                        }
                    }

                    if !closed {
                        return self.emit(Unknown);
                    }

                    continue;
                } else if self.get() == Some('=') {
                    self.pos += 1;
                    self.column += 1;
                    return self.emit(SlashEq);
                } else {
                    return self.emit(Slash);
                }
            }

            self.pos += 1;
            self.column += 1;

            let kind = match c {
                '(' => LParen,
                ')' => RParen,
                '{' => LCurly,
                '}' => RCurly,
                ',' => Comma,
                ';' => Semi,
                '[' => LSquare,
                ']' => RSquare,
                '@' => At,
                ':' => self.combine(&[
                    ("::", ColonColon),
                    (":", Colon)
                ]),
                '.' => self.combine(&[
                    ("...", Ellipse),
                    (".", Dot)
                ]),
                '+' => self.combine(&[
                    ("+=", PlusEq),
                    ("++", PlusPlus),
                    ("+", Plus)
                ]),
                '-' => self.combine(&[
                    ("-=", MinusEq),
                    ("--", MinusMinus),
                    ("->", Arrow),
                    ("-", Minus),
                ]),
                '*' => self.combine(&[
                    ("*=", StarEq),
                    ("*", Star)
                ]),
                '>' => self.combine(&[
                    (">=", GtEq),
                    (">", Gt),
                ]),
                '<' => self.combine(&[
                    ("<=", LtEq),
                    ("<", Lt),
                ]),
                '=' => self.combine(&[
                    ("==", EqEq),
                    ("=>", FatArrow),
                    ("=", Equal),
                ]),
                '&' => self.combine(&[
                    ("&&", And),
                    ("&", Amp)
                ]),
                '|' => self.combine(&[
                    ("|", Bar),
                    ("||", Or)
                ]),
                '!' => self.combine(&[
                    ("!=", NEq),
                    ("!", Bang)
                ]),

                _ => Unknown,
            };

            return self.emit(kind);
        }
    }
}
