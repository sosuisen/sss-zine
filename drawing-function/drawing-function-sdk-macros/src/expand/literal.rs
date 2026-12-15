use syn::spanned::Spanned;
use syn::{Error, Expr, ExprLit, ExprUnary, Lit, LitFloat, LitInt, LitStr, Result, UnOp};

pub fn string(expr: &Expr) -> Result<LitStr> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Ok(text.clone()),
        _ => Err(Error::new(expr.span(), "expected a string literal")),
    }
}

enum Number<'a> {
    Integer(&'a LitInt),
    Float(&'a LitFloat),
}

fn number(expr: &Expr) -> Result<(bool, Number<'_>)> {
    match expr {
        Expr::Unary(ExprUnary {
            op: UnOp::Neg(_),
            expr,
            ..
        }) => number(expr).map(|(negative, number)| (!negative, number)),
        Expr::Lit(ExprLit {
            lit: Lit::Int(digits),
            ..
        }) => Ok((false, Number::Integer(digits))),
        Expr::Lit(ExprLit {
            lit: Lit::Float(digits),
            ..
        }) => Ok((false, Number::Float(digits))),
        _ => Err(Error::new(expr.span(), "expected a number literal")),
    }
}

pub fn integer(expr: &Expr) -> Result<i32> {
    let (negative, Number::Integer(digits)) = number(expr)? else {
        return Err(Error::new(expr.span(), "expected an integer literal"));
    };
    let value = digits.base10_parse::<i64>()?;
    i32::try_from(if negative { -value } else { value })
        .map_err(|_| Error::new(expr.span(), "the value does not fit in i32"))
}

pub fn float(expr: &Expr) -> Result<f64> {
    let (negative, number) = number(expr)?;
    let value = match number {
        Number::Integer(digits) => digits.base10_parse::<f64>()?,
        Number::Float(digits) => digits.base10_parse::<f64>()?,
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
