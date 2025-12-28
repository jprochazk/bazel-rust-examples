use ast::Expr;

pub fn eval(expr: &Expr) -> f64 {
    match expr {
        Expr::Literal(n) => *n,
        Expr::Add(l, r) => eval(l) + eval(r),
        Expr::Sub(l, r) => eval(l) - eval(r),
        Expr::Mul(l, r) => eval(l) * eval(r),
        Expr::Div(l, r) => eval(l) / eval(r),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eval_literal() {
        let expr = Expr::Literal(42.5);
        assert_eq!(eval(&expr), 42.5);
    }

    #[test]
    fn test_eval_addition() {
        let expr = Expr::Add(Box::new(Expr::Literal(1.0)), Box::new(Expr::Literal(2.0)));
        assert_eq!(eval(&expr), 3.0);
    }

    #[test]
    fn test_eval_subtraction() {
        let expr = Expr::Sub(Box::new(Expr::Literal(5.0)), Box::new(Expr::Literal(3.0)));
        assert_eq!(eval(&expr), 2.0);
    }

    #[test]
    fn test_eval_multiplication() {
        let expr = Expr::Mul(Box::new(Expr::Literal(2.0)), Box::new(Expr::Literal(3.0)));
        assert_eq!(eval(&expr), 6.0);
    }

    #[test]
    fn test_eval_division() {
        let expr = Expr::Div(Box::new(Expr::Literal(10.0)), Box::new(Expr::Literal(2.0)));
        assert_eq!(eval(&expr), 5.0);
    }

    #[test]
    fn test_eval_precedence() {
        let expr = Expr::Add(
            Box::new(Expr::Literal(2.0)),
            Box::new(Expr::Mul(Box::new(Expr::Literal(3.0)), Box::new(Expr::Literal(4.0)))),
        );
        assert_eq!(eval(&expr), 14.0);
    }

    #[test]
    fn test_eval_complex() {
        let expr = Expr::Div(
            Box::new(Expr::Sub(Box::new(Expr::Literal(10.0)), Box::new(Expr::Literal(5.0)))),
            Box::new(Expr::Literal(2.5)),
        );
        assert_eq!(eval(&expr), 2.0);
    }
}
