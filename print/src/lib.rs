use ast::Expr;

pub fn print(expr: &Expr) -> String {
    match expr {
        Expr::Literal(n) => n.to_string(),
        Expr::Add(l, r) => format!("({} + {})", print(l), print(r)),
        Expr::Sub(l, r) => format!("({} - {})", print(l), print(r)),
        Expr::Mul(l, r) => format!("({} * {})", print(l), print(r)),
        Expr::Div(l, r) => format!("({} / {})", print(l), print(r)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_literal() {
        let expr = Expr::Literal(42.5);
        assert_eq!(print(&expr), "42.5");
    }

    #[test]
    fn test_print_addition() {
        let expr = Expr::Add(Box::new(Expr::Literal(1.0)), Box::new(Expr::Literal(2.0)));
        assert_eq!(print(&expr), "(1 + 2)");
    }

    #[test]
    fn test_print_subtraction() {
        let expr = Expr::Sub(Box::new(Expr::Literal(5.0)), Box::new(Expr::Literal(3.0)));
        assert_eq!(print(&expr), "(5 - 3)");
    }

    #[test]
    fn test_print_multiplication() {
        let expr = Expr::Mul(Box::new(Expr::Literal(2.0)), Box::new(Expr::Literal(3.0)));
        assert_eq!(print(&expr), "(2 * 3)");
    }

    #[test]
    fn test_print_division() {
        let expr = Expr::Div(Box::new(Expr::Literal(10.0)), Box::new(Expr::Literal(2.0)));
        assert_eq!(print(&expr), "(10 / 2)");
    }

    #[test]
    fn test_print_nested() {
        let expr = Expr::Add(
            Box::new(Expr::Literal(2.0)),
            Box::new(Expr::Mul(Box::new(Expr::Literal(3.0)), Box::new(Expr::Literal(4.0)))),
        );
        assert_eq!(print(&expr), "(2 + (3 * 4))");
    }

    #[test]
    fn test_print_complex() {
        let expr = Expr::Div(
            Box::new(Expr::Sub(Box::new(Expr::Literal(10.0)), Box::new(Expr::Literal(5.0)))),
            Box::new(Expr::Literal(2.5)),
        );
        assert_eq!(print(&expr), "((10 - 5) / 2.5)");
    }
}
