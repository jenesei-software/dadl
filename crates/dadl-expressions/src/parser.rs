use crate::ast::{BinaryOp, Expr, LiteralValue, UnaryOp};
use crate::error::CompileError;
use rust_decimal::Decimal;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    Null,
    True,
    False,
    Number(String),
    String(String),
    Identifier(String),
    LParen,
    RParen,
    Comma,
    Dot,
    Question,
    Colon,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    AndAnd,
    OrOr,
    Bang,
    Eof,
}

#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    position: usize,
}

struct Lexer<'a> {
    source: &'a str,
    bytes: &'a [u8],
    index: usize,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            bytes: source.as_bytes(),
            index: 0,
        }
    }

    fn tokenize(mut self) -> Result<Vec<Token>, CompileError> {
        let mut tokens = Vec::new();
        loop {
            self.skip_whitespace();
            let position = self.index;
            if self.index >= self.bytes.len() {
                tokens.push(Token {
                    kind: TokenKind::Eof,
                    position,
                });
                return Ok(tokens);
            }
            let byte = self.bytes[self.index];
            let kind = match byte {
                b'(' => {
                    self.index += 1;
                    TokenKind::LParen
                }
                b')' => {
                    self.index += 1;
                    TokenKind::RParen
                }
                b',' => {
                    self.index += 1;
                    TokenKind::Comma
                }
                b'.' => {
                    self.index += 1;
                    TokenKind::Dot
                }
                b'?' => {
                    self.index += 1;
                    TokenKind::Question
                }
                b':' => {
                    self.index += 1;
                    TokenKind::Colon
                }
                b'+' => {
                    self.index += 1;
                    TokenKind::Plus
                }
                b'-' => {
                    self.index += 1;
                    TokenKind::Minus
                }
                b'*' => {
                    self.index += 1;
                    TokenKind::Star
                }
                b'/' => {
                    self.index += 1;
                    TokenKind::Slash
                }
                b'%' => {
                    self.index += 1;
                    TokenKind::Percent
                }
                b'!' => {
                    self.index += 1;
                    if self.peek() == Some(b'=') {
                        self.index += 1;
                        TokenKind::NotEq
                    } else {
                        TokenKind::Bang
                    }
                }
                b'=' => {
                    self.index += 1;
                    if self.peek() == Some(b'=') {
                        self.index += 1;
                        TokenKind::EqEq
                    } else {
                        return Err(parse_error(position, "expected `==`"));
                    }
                }
                b'<' => {
                    self.index += 1;
                    if self.peek() == Some(b'=') {
                        self.index += 1;
                        TokenKind::LtEq
                    } else {
                        TokenKind::Lt
                    }
                }
                b'>' => {
                    self.index += 1;
                    if self.peek() == Some(b'=') {
                        self.index += 1;
                        TokenKind::GtEq
                    } else {
                        TokenKind::Gt
                    }
                }
                b'&' => {
                    self.index += 1;
                    if self.peek() == Some(b'&') {
                        self.index += 1;
                        TokenKind::AndAnd
                    } else {
                        return Err(parse_error(position, "expected `&&`"));
                    }
                }
                b'|' => {
                    self.index += 1;
                    if self.peek() == Some(b'|') {
                        self.index += 1;
                        TokenKind::OrOr
                    } else {
                        return Err(parse_error(position, "expected `||`"));
                    }
                }
                b'"' => TokenKind::String(self.read_string()?),
                b'0'..=b'9' => TokenKind::Number(self.read_number()?),
                b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                    let identifier = self.read_identifier();
                    match identifier.as_str() {
                        "null" => TokenKind::Null,
                        "true" => TokenKind::True,
                        "false" => TokenKind::False,
                        _ => TokenKind::Identifier(identifier),
                    }
                }
                _ => {
                    return Err(parse_error(
                        position,
                        format!("unexpected character `{}`", byte as char),
                    ));
                }
            };
            tokens.push(Token { kind, position });
        }
    }

    fn skip_whitespace(&mut self) {
        while self.index < self.bytes.len() && self.bytes[self.index].is_ascii_whitespace() {
            self.index += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.index).copied()
    }

    fn read_string(&mut self) -> Result<String, CompileError> {
        let start = self.index;
        self.index += 1;
        let mut value = String::new();
        while self.index < self.bytes.len() {
            let byte = self.bytes[self.index];
            self.index += 1;
            match byte {
                b'"' => return Ok(value),
                b'\\' => {
                    let escape_position = self.index.saturating_sub(1);
                    let Some(escaped) = self.peek() else {
                        return Err(parse_error(start, "unterminated string literal"));
                    };
                    self.index += 1;
                    value.push(match escaped {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        other => {
                            return Err(parse_error(
                                escape_position,
                                format!("unknown escape `\\{}`", other as char),
                            ));
                        }
                    });
                }
                b'\n' | b'\r' => {
                    return Err(parse_error(start, "unterminated string literal"));
                }
                other => {
                    // Preserve UTF-8 multi-byte characters; source is valid UTF-8.
                    let char_start = self.index - 1;
                    if other < 0x80 {
                        value.push(other as char);
                    } else {
                        let mut end = self.index;
                        while end < self.bytes.len() && (self.bytes[end] & 0xC0) == 0x80 {
                            end += 1;
                        }
                        let character = self
                            .source
                            .get(char_start..end)
                            .ok_or_else(|| parse_error(char_start, "invalid UTF-8 in string"))?;
                        value.push_str(character);
                        self.index = end;
                    }
                }
            }
        }
        Err(parse_error(start, "unterminated string literal"))
    }

    fn read_number(&mut self) -> Result<String, CompileError> {
        let start = self.index;
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.index += 1;
        }
        if self.peek() == Some(b'.')
            && self
                .bytes
                .get(self.index + 1)
                .is_some_and(u8::is_ascii_digit)
        {
            self.index += 1;
            while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                self.index += 1;
            }
        }
        Ok(self.source[start..self.index].to_string())
    }

    fn read_identifier(&mut self) -> String {
        let start = self.index;
        while self
            .peek()
            .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            self.index += 1;
        }
        self.source[start..self.index].to_string()
    }
}

fn parse_error(position: usize, message: impl Into<String>) -> CompileError {
    CompileError::Parse {
        position,
        message: message.into(),
    }
}

pub(crate) fn parse(source: &str) -> Result<Expr, CompileError> {
    let tokens = Lexer::new(source).tokenize()?;
    let mut parser = Parser { tokens, index: 0 };
    let expression = parser.parse_expression()?;
    if !matches!(parser.current().kind, TokenKind::Eof) {
        return Err(parse_error(
            parser.current().position,
            "unexpected trailing token",
        ));
    }
    Ok(expression)
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

impl Parser {
    fn current(&self) -> &Token {
        &self.tokens[self.index]
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.index].clone();
        if !matches!(token.kind, TokenKind::Eof) {
            self.index += 1;
        }
        token
    }

    fn matches(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.current().kind) == std::mem::discriminant(kind)
    }

    fn expect(&mut self, kind: &TokenKind, message: &str) -> Result<Token, CompileError> {
        if self.matches(kind) {
            Ok(self.advance())
        } else {
            Err(parse_error(self.current().position, message))
        }
    }

    fn parse_expression(&mut self) -> Result<Expr, CompileError> {
        self.parse_conditional()
    }

    fn parse_conditional(&mut self) -> Result<Expr, CompileError> {
        let condition = self.parse_or()?;
        if self.matches(&TokenKind::Question) {
            let question = self.advance();
            let then_branch = self.parse_expression()?;
            self.expect(&TokenKind::Colon, "expected `:` in conditional expression")?;
            let else_branch = self.parse_conditional()?;
            return Ok(Expr::Conditional {
                condition: Box::new(condition),
                then_branch: Box::new(then_branch),
                else_branch: Box::new(else_branch),
                position: question.position,
            });
        }
        Ok(condition)
    }

    fn parse_or(&mut self) -> Result<Expr, CompileError> {
        let mut left = self.parse_and()?;
        while self.matches(&TokenKind::OrOr) {
            let operator = self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary {
                op: BinaryOp::Or,
                left: Box::new(left),
                right: Box::new(right),
                position: operator.position,
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, CompileError> {
        let mut left = self.parse_equality()?;
        while self.matches(&TokenKind::AndAnd) {
            let operator = self.advance();
            let right = self.parse_equality()?;
            left = Expr::Binary {
                op: BinaryOp::And,
                left: Box::new(left),
                right: Box::new(right),
                position: operator.position,
            };
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr, CompileError> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = if self.matches(&TokenKind::EqEq) {
                BinaryOp::Eq
            } else if self.matches(&TokenKind::NotEq) {
                BinaryOp::Ne
            } else {
                break;
            };
            let operator = self.advance();
            let right = self.parse_comparison()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                position: operator.position,
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, CompileError> {
        let mut left = self.parse_additive()?;
        loop {
            let op = if self.matches(&TokenKind::Lt) {
                BinaryOp::Lt
            } else if self.matches(&TokenKind::LtEq) {
                BinaryOp::Lte
            } else if self.matches(&TokenKind::Gt) {
                BinaryOp::Gt
            } else if self.matches(&TokenKind::GtEq) {
                BinaryOp::Gte
            } else {
                break;
            };
            let operator = self.advance();
            let right = self.parse_additive()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                position: operator.position,
            };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, CompileError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = if self.matches(&TokenKind::Plus) {
                BinaryOp::Add
            } else if self.matches(&TokenKind::Minus) {
                BinaryOp::Sub
            } else {
                break;
            };
            let operator = self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                position: operator.position,
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, CompileError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = if self.matches(&TokenKind::Star) {
                BinaryOp::Mul
            } else if self.matches(&TokenKind::Slash) {
                BinaryOp::Div
            } else if self.matches(&TokenKind::Percent) {
                BinaryOp::Rem
            } else {
                break;
            };
            let operator = self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                position: operator.position,
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, CompileError> {
        if self.matches(&TokenKind::Minus) {
            let operator = self.advance();
            let operand = self.parse_unary()?;
            return Ok(Expr::Unary {
                op: UnaryOp::Neg,
                operand: Box::new(operand),
                position: operator.position,
            });
        }
        if self.matches(&TokenKind::Bang) {
            let operator = self.advance();
            let operand = self.parse_unary()?;
            return Ok(Expr::Unary {
                op: UnaryOp::Not,
                operand: Box::new(operand),
                position: operator.position,
            });
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, CompileError> {
        let token = self.current().clone();
        match token.kind {
            TokenKind::Null => {
                self.advance();
                Ok(Expr::Literal {
                    value: LiteralValue::Null,
                    position: token.position,
                })
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr::Literal {
                    value: LiteralValue::Boolean(true),
                    position: token.position,
                })
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr::Literal {
                    value: LiteralValue::Boolean(false),
                    position: token.position,
                })
            }
            TokenKind::Number(raw) => {
                self.advance();
                if raw.contains('.') {
                    let value = Decimal::from_str(&raw).map_err(|error| {
                        parse_error(token.position, format!("invalid decimal literal: {error}"))
                    })?;
                    Ok(Expr::Literal {
                        value: LiteralValue::Decimal(value),
                        position: token.position,
                    })
                } else {
                    let value = raw.parse::<i64>().map_err(|error| {
                        parse_error(token.position, format!("invalid integer literal: {error}"))
                    })?;
                    Ok(Expr::Literal {
                        value: LiteralValue::Integer(value),
                        position: token.position,
                    })
                }
            }
            TokenKind::String(value) => {
                self.advance();
                Ok(Expr::Literal {
                    value: LiteralValue::String(value),
                    position: token.position,
                })
            }
            TokenKind::Identifier(name) => {
                self.advance();
                if self.matches(&TokenKind::LParen) {
                    return self.parse_call(name, token.position);
                }
                let mut segments = vec![name];
                while self.matches(&TokenKind::Dot) {
                    self.advance();
                    let segment_token = self.current().clone();
                    match segment_token.kind {
                        TokenKind::Identifier(segment) => {
                            self.advance();
                            segments.push(segment);
                        }
                        _ => {
                            return Err(parse_error(
                                segment_token.position,
                                "expected identifier after `.`",
                            ));
                        }
                    }
                }
                Ok(Expr::Path {
                    segments,
                    position: token.position,
                })
            }
            TokenKind::LParen => {
                self.advance();
                let expression = self.parse_expression()?;
                self.expect(&TokenKind::RParen, "expected `)`")?;
                Ok(expression)
            }
            _ => Err(parse_error(token.position, "expected expression")),
        }
    }

    fn parse_call(&mut self, name: String, position: usize) -> Result<Expr, CompileError> {
        self.expect(&TokenKind::LParen, "expected `(`")?;
        let mut args = Vec::new();
        if !self.matches(&TokenKind::RParen) {
            loop {
                args.push(self.parse_expression()?);
                if self.matches(&TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RParen, "expected `)` after arguments")?;
        Ok(Expr::Call {
            name,
            args,
            position,
        })
    }
}
