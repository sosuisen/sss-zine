use syn::spanned::Spanned;
use syn::{Error, Expr, ExprLit, ExprUnary, Lit, LitStr, Result, UnOp};

pub fn string(expr: &Expr) -> Result<LitStr> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Ok(text.clone()),
        _ => Err(Error::new(expr.span(), "expected a string literal")),
    }
}

fn number(expr: &Expr) -> Result<(bool, &Lit)> {
    match expr {
        Expr::Unary(ExprUnary {
            op: UnOp::Neg(_),
            expr,
            ..
        }) => number(expr).map(|(negative, lit)| (!negative, lit)),
        Expr::Lit(ExprLit { lit, .. }) if matches!(lit, Lit::Int(_) | Lit::Float(_)) => {
            Ok((false, lit))
        }
        _ => Err(Error::new(expr.span(), "expected a number literal")),
    }
}

pub fn integer(expr: &Expr) -> Result<i32> {
    let (negative, lit) = number(expr)?;
    let Lit::Int(digits) = lit else {
        return Err(Error::new(expr.span(), "expected an integer literal"));
    };
    let value = digits.base10_parse::<i64>()?;
    i32::try_from(if negative { -value } else { value })
        .map_err(|_| Error::new(expr.span(), "the value does not fit in i32"))
}

pub fn float(expr: &Expr) -> Result<f64> {
    let (negative, lit) = number(expr)?;
    let value = match lit {
        Lit::Int(digits) => digits.base10_parse::<f64>()?,
        Lit::Float(digits) => digits.base10_parse::<f64>()?,
        _ => return Err(Error::new(expr.span(), "expected a number literal")),
    };
    Ok(if negative { -value } else { value })
}

pub fn unsigned(expr: &Expr) -> Result<u32> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Int(digits),
            ..
        }) => digits.base10_parse::<u32>(),
        _ => Err(Error::new(
            expr.span(),
            "expected an integer literal from 0",
        )),
    }
}
