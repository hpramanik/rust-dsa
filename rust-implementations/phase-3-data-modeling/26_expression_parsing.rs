/// Expression Parsing (AST)
///
/// # Rust Features Demonstrated
/// - **Enums with Data**: Algebraic Data Types (ADTs)
/// - **Recursive Enums**: Self-referential enum variants with Box
/// - **Pattern Matching on Enums**: Elegant expression evaluation
///
/// # Algorithm
/// Represent mathematical expressions as an Abstract Syntax Tree (AST).
/// Evaluate by recursively matching and computing.
///
/// # Complexity
/// - Evaluation: O(n) where n = number of nodes

/// Expression enum - Algebraic Data Type
#[derive(Debug, Clone)]
enum Expr {
    Val(i32),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

/// Evaluate expression recursively
fn eval(expr: &Expr) -> i32 {
    match expr {
        Expr::Val(x) => *x,
        Expr::Add(l, r) => eval(l) + eval(r),
        Expr::Sub(l, r) => eval(l) - eval(r),
        Expr::Mul(l, r) => eval(l) * eval(r),
        Expr::Div(l, r) => eval(l) / eval(r),
        Expr::Neg(e) => -eval(e),
    }
}

/// Pretty print expression
fn display(expr: &Expr) -> String {
    match expr {
        Expr::Val(x) => x.to_string(),
        Expr::Add(l, r) => format!("({} + {})", display(l), display(r)),
        Expr::Sub(l, r) => format!("({} - {})", display(l), display(r)),
        Expr::Mul(l, r) => format!("({} * {})", display(l), display(r)),
        Expr::Div(l, r) => format!("({} / {})", display(l), display(r)),
        Expr::Neg(e) => format!("(-{})", display(e)),
    }
}

/// Helper constructors
fn val(x: i32) -> Expr {
    Expr::Val(x)
}
fn add(l: Expr, r: Expr) -> Expr {
    Expr::Add(Box::new(l), Box::new(r))
}
fn sub(l: Expr, r: Expr) -> Expr {
    Expr::Sub(Box::new(l), Box::new(r))
}
fn mul(l: Expr, r: Expr) -> Expr {
    Expr::Mul(Box::new(l), Box::new(r))
}
fn div(l: Expr, r: Expr) -> Expr {
    Expr::Div(Box::new(l), Box::new(r))
}
fn neg(e: Expr) -> Expr {
    Expr::Neg(Box::new(e))
}

/// Count nodes in expression tree
fn count_nodes(expr: &Expr) -> usize {
    match expr {
        Expr::Val(_) => 1,
        Expr::Add(l, r) | Expr::Sub(l, r) | Expr::Mul(l, r) | Expr::Div(l, r) => {
            1 + count_nodes(l) + count_nodes(r)
        }
        Expr::Neg(e) => 1 + count_nodes(e),
    }
}

/// Simplify expression (basic constant folding)
fn simplify(expr: Expr) -> Expr {
    match expr {
        Expr::Add(l, r) => {
            let l = simplify(*l);
            let r = simplify(*r);
            match (&l, &r) {
                (Expr::Val(a), Expr::Val(b)) => Expr::Val(a + b),
                (Expr::Val(0), _) => r,
                (_, Expr::Val(0)) => l,
                _ => Expr::Add(Box::new(l), Box::new(r)),
            }
        }
        Expr::Mul(l, r) => {
            let l = simplify(*l);
            let r = simplify(*r);
            match (&l, &r) {
                (Expr::Val(a), Expr::Val(b)) => Expr::Val(a * b),
                (Expr::Val(0), _) | (_, Expr::Val(0)) => Expr::Val(0),
                (Expr::Val(1), _) => r,
                (_, Expr::Val(1)) => l,
                _ => Expr::Mul(Box::new(l), Box::new(r)),
            }
        }
        // Other cases simplified similarly
        other => other,
    }
}

fn main() {
    println!("=== Expression Parsing (AST) ===\n");

    // Build: (2 + 3) * (4 - 1)
    let expr = mul(add(val(2), val(3)), sub(val(4), val(1)));

    println!("Expression: {}", display(&expr));
    println!("Result: {}", eval(&expr));
    println!("Nodes: {}", count_nodes(&expr));

    // More complex: ((5 + 3) * 2) / 4
    let expr2 = div(mul(add(val(5), val(3)), val(2)), val(4));

    println!("\nExpression: {}", display(&expr2));
    println!("Result: {}", eval(&expr2));

    // With negation: -(2 + 3)
    let expr3 = neg(add(val(2), val(3)));
    println!("\nExpression: {}", display(&expr3));
    println!("Result: {}", eval(&expr3));

    println!("\n=== Rust Feature: Enums with Data ===");
    println!();
    println!("Rust enums are Algebraic Data Types (ADTs):");
    println!("  enum Expr {{");
    println!("      Val(i32),                    // Holds an i32");
    println!("      Add(Box<Expr>, Box<Expr>),  // Holds two sub-expressions");
    println!("  }}");
    println!();
    println!("Each variant can hold different types of data.");
    println!("Pattern matching extracts the data safely:");
    println!("  match expr {{");
    println!("      Expr::Val(x) => *x,");
    println!("      Expr::Add(l, r) => eval(l) + eval(r),");
    println!("  }}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_value() {
        assert_eq!(eval(&val(42)), 42);
    }

    #[test]
    fn test_addition() {
        assert_eq!(eval(&add(val(2), val(3))), 5);
    }

    #[test]
    fn test_nested() {
        // (2 + 3) * 4 = 20
        let expr = mul(add(val(2), val(3)), val(4));
        assert_eq!(eval(&expr), 20);
    }

    #[test]
    fn test_all_ops() {
        // ((10 + 2) * 3 - 6) / 3 = (12 * 3 - 6) / 3 = (36 - 6) / 3 = 10
        let expr = div(sub(mul(add(val(10), val(2)), val(3)), val(6)), val(3));
        assert_eq!(eval(&expr), 10);
    }

    #[test]
    fn test_negation() {
        assert_eq!(eval(&neg(val(5))), -5);
        assert_eq!(eval(&neg(add(val(2), val(3)))), -5);
    }

    #[test]
    fn test_count_nodes() {
        let expr = add(val(1), mul(val(2), val(3)));
        assert_eq!(count_nodes(&expr), 5); // add, val, mul, val, val
    }
}
