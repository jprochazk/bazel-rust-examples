use ast::Expr;

pub fn parse(input: &str) -> Result<Expr, String> {
    let tokens = tokenize(input)?;
    let mut pos = 0;
    parse_expr(&tokens, &mut pos)
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            ' ' | '\t' | '\n' => { chars.next(); }
            '+' => { tokens.push(Token::Plus); chars.next(); }
            '-' => { tokens.push(Token::Minus); chars.next(); }
            '*' => { tokens.push(Token::Star); chars.next(); }
            '/' => { tokens.push(Token::Slash); chars.next(); }
            '(' => { tokens.push(Token::LParen); chars.next(); }
            ')' => { tokens.push(Token::RParen); chars.next(); }
            '0'..='9' | '.' => {
                let mut num = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() || c == '.' {
                        num.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Number(num.parse().map_err(|_| "Invalid number")?));
            }
            _ => return Err(format!("Unexpected character: {}", ch)),
        }
    }

    Ok(tokens)
}

#[derive(Debug, Clone)]
enum Token {
    Number(f64),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

fn parse_expr(tokens: &[Token], pos: &mut usize) -> Result<Expr, String> {
    parse_add_sub(tokens, pos)
}

fn parse_add_sub(tokens: &[Token], pos: &mut usize) -> Result<Expr, String> {
    let mut left = parse_mul_div(tokens, pos)?;

    while *pos < tokens.len() {
        match &tokens[*pos] {
            Token::Plus => {
                *pos += 1;
                let right = parse_mul_div(tokens, pos)?;
                left = Expr::Add(Box::new(left), Box::new(right));
            }
            Token::Minus => {
                *pos += 1;
                let right = parse_mul_div(tokens, pos)?;
                left = Expr::Sub(Box::new(left), Box::new(right));
            }
            _ => break,
        }
    }

    Ok(left)
}

fn parse_mul_div(tokens: &[Token], pos: &mut usize) -> Result<Expr, String> {
    let mut left = parse_primary(tokens, pos)?;

    while *pos < tokens.len() {
        match &tokens[*pos] {
            Token::Star => {
                *pos += 1;
                let right = parse_primary(tokens, pos)?;
                left = Expr::Mul(Box::new(left), Box::new(right));
            }
            Token::Slash => {
                *pos += 1;
                let right = parse_primary(tokens, pos)?;
                left = Expr::Div(Box::new(left), Box::new(right));
            }
            _ => break,
        }
    }

    Ok(left)
}

fn parse_primary(tokens: &[Token], pos: &mut usize) -> Result<Expr, String> {
    if *pos >= tokens.len() {
        return Err("Unexpected end of input".to_string());
    }

    match &tokens[*pos] {
        Token::Number(n) => {
            *pos += 1;
            Ok(Expr::Literal(*n))
        }
        Token::LParen => {
            *pos += 1;
            let expr = parse_expr(tokens, pos)?;
            if *pos >= tokens.len() || !matches!(tokens[*pos], Token::RParen) {
                return Err("Expected ')'".to_string());
            }
            *pos += 1;
            Ok(expr)
        }
        _ => Err(format!("Unexpected token: {:?}", tokens[*pos])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_literal() {
        let result = parse("42.5").unwrap();
        assert_eq!(result, Expr::Literal(42.5));
    }

    #[test]
    fn test_parse_addition() {
        let result = parse("1+2").unwrap();
        assert_eq!(result, Expr::Add(Box::new(Expr::Literal(1.0)), Box::new(Expr::Literal(2.0))));
    }

    #[test]
    fn test_parse_subtraction() {
        let result = parse("5-3").unwrap();
        assert_eq!(result, Expr::Sub(Box::new(Expr::Literal(5.0)), Box::new(Expr::Literal(3.0))));
    }

    #[test]
    fn test_parse_multiplication() {
        let result = parse("2*3").unwrap();
        assert_eq!(result, Expr::Mul(Box::new(Expr::Literal(2.0)), Box::new(Expr::Literal(3.0))));
    }

    #[test]
    fn test_parse_division() {
        let result = parse("10/2").unwrap();
        assert_eq!(result, Expr::Div(Box::new(Expr::Literal(10.0)), Box::new(Expr::Literal(2.0))));
    }

    #[test]
    fn test_parse_precedence() {
        let result = parse("2+3*4").unwrap();
        assert_eq!(
            result,
            Expr::Add(
                Box::new(Expr::Literal(2.0)),
                Box::new(Expr::Mul(Box::new(Expr::Literal(3.0)), Box::new(Expr::Literal(4.0))))
            )
        );
    }

    #[test]
    fn test_parse_parentheses() {
        let result = parse("(2+3)*4").unwrap();
        assert_eq!(
            result,
            Expr::Mul(
                Box::new(Expr::Add(Box::new(Expr::Literal(2.0)), Box::new(Expr::Literal(3.0)))),
                Box::new(Expr::Literal(4.0))
            )
        );
    }

    #[test]
    fn test_parse_complex() {
        let result = parse("(10-5)/2.5").unwrap();
        assert_eq!(
            result,
            Expr::Div(
                Box::new(Expr::Sub(Box::new(Expr::Literal(10.0)), Box::new(Expr::Literal(5.0)))),
                Box::new(Expr::Literal(2.5))
            )
        );
    }

    #[test]
    fn test_parse_error_invalid_char() {
        let result = parse("1&2");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_error_unmatched_paren() {
        let result = parse("(1+2");
        assert!(result.is_err());
    }
}
