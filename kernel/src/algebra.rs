// SPDX-License-Identifier: AGPL-3.0-only
use super::{rational::BigRational as Q, symbolic::{Expr, Polynomial as Poly}, Answer, Bindings};

const MAX_DEGREE: usize = 32;
const MAX_LIMBS: usize = 24;

fn checked(q: Q) -> Result<Q, String> {
    if q.numer.digits.len().max(q.denom.digits.len()) > MAX_LIMBS {
        return Err("Exact value exceeds the 216-digit work limit.".into());
    }
    Ok(q)
}

fn bounded(p: Poly) -> Result<Poly, String> {
    if p.coeffs.iter().any(|q| q.numer.digits.len().max(q.denom.digits.len()) > MAX_LIMBS) {
        return Err("Polynomial coefficient exceeds the 216-digit work limit.".into());
    }
    Ok(p)
}

fn product(a: &Poly, b: &Poly) -> Result<Poly, String> {
    if a.degree() + b.degree() > MAX_DEGREE { return Err("Polynomial degree exceeds 32.".into()); }
    bounded(a.mul(b)?)
}

fn scalar(p: &Poly) -> Result<&Q, String> {
    if p.degree() == 0 { Ok(&p.coeffs[0]) } else { Err("A rational number is required here.".into()) }
}

fn polynomial(e: &Expr, var: &str, vars: &Bindings) -> Result<Poly, String> {
    let compute = |arg| polynomial(arg, var, vars);
    match e {
        Expr::Number(n) => Ok(Poly::constant(var, checked(n.clone())?)),
        Expr::Variable(name) if name == var => Ok(Poly::variable(var)),
        Expr::Variable(name) => vars.get(name).map(|n| Poly::constant(var,n.clone()))
            .ok_or_else(|| format!("Give {name} a value or select one polynomial variable.")),
        Expr::Neg(a) => Poly::zero(var).sub(&compute(a)?),
        Expr::Add(a,b) => bounded(compute(a)?.add(&compute(b)?)?),
        Expr::Sub(a,b) => bounded(compute(a)?.sub(&compute(b)?)?),
        Expr::Mul(a,b) => product(&compute(a)?, &compute(b)?),
        Expr::Div(a,b) => bounded(compute(a)?.div_constant(scalar(&compute(b)?)?)?),
        Expr::Pow(a,k) => {
            let mut base = compute(a)?;
            if k.unsigned_abs() > 1024 { return Err("Power exceeds the exponent limit of 1024.".into()); }
            if *k < 0 { base = Poly::constant(var, scalar(&base)?.recip()?); }
            let mut n=k.unsigned_abs();
            let mut acc=Poly::constant(var,Q::one());
            while n>0 {
                if n%2==1 { acc=product(&acc,&base)?; }
                n/=2;
                if n>0 { base=product(&base,&base)?; }
            }
            Ok(acc)
        }
        Expr::Function(name,args) if name=="sqrt" && args.len()==1 => {
            let a=compute(&args[0])?;
            let root=scalar(&a)?.exact_sqrt().ok_or("An exact rational square root is unavailable. Use approx(sqrt(value)) for a real approximation.")?;
            Ok(Poly::constant(var,root))
        }
        _ => Err("This expression is outside the portable polynomial and rational operations.".into()),
    }
}

pub fn number(e: &Expr, vars: &Bindings) -> Result<Q,String> {
    Ok(scalar(&polynomial(e,"",vars)?)?.clone())
}

fn answer(p: &Poly) -> Answer {
    if p.degree()==0 { Answer::new("exact",p.coeffs[0].to_string()) }
    else { Answer::new("polynomial",p.to_expr().to_string()) }
}

fn at(p: &Poly,x: &Q) -> Result<Q,String> {
    let mut sum=Q::zero();
    for coefficient in p.coeffs.iter().rev() { sum=checked(&(&sum*x)+coefficient)?; }
    Ok(sum)
}

fn integral(p: &Poly) -> Result<Poly,String> {
    if p.degree()>=MAX_DEGREE { return Err("Antiderivative exceeds degree 32.".into()); }
    let mut result=Poly::zero(&p.var);
    for (i,c) in p.coeffs.iter().enumerate() { result.coeffs.push(checked(c / &Q::from_u64(i as u64+1))?); }
    result.normalize();
    Ok(result)
}

pub fn evaluate(e: &Expr,vars: &Bindings) -> Result<Answer,String> {
    if let Expr::Function(name,args)=e {
        if name=="approx" && args.len()==1 {
            let value=match &args[0] {
                Expr::Function(f,a) if f=="sqrt" && a.len()==1 => number(&a[0],vars)?.to_f64().sqrt(),
                expr => number(expr,vars)?.to_f64(),
            };
            if !value.is_finite() { return Err("A finite real approximation is unavailable.".into()); }
            return Ok(Answer::new("approximate",value.to_string()));
        }
        if matches!(name.as_str(),"diff"|"integrate"|"at"|"plot") {
            let Some(Expr::Variable(var))=args.get(1) else {return Err("Supply an expression and its variable, for example diff(x^3,x).".into())};
            let p=polynomial(&args[0],var,vars)?;
            return match (name.as_str(),args.as_slice()) {
                ("diff",[_,_]) => {
                    let mut d=Poly::zero(var);
                    for (i,c) in p.coeffs.iter().enumerate().skip(1) {
                        let v=checked(c*&Q::from_u64(i as u64))?;
                        if i==1 {d.coeffs[0]=v;}else{d.coeffs.push(v);}
                    }
                    Ok(answer(&d))
                }
                ("at",[_,_,x]) => Ok(Answer::new("exact",at(&p,&number(x,vars)?)?.to_string())),
                ("integrate",[_,_]) => Ok(Answer::new("antiderivative",format!("{} + C",integral(&p)?.to_expr()))),
                ("integrate",[_,_,l,h]) => {
                    let a=integral(&p)?;
                    let lo=at(&a,&number(l,vars)?)?;
                    let hi=at(&a,&number(h,vars)?)?;
                    Ok(Answer::new("exact",checked(&hi-&lo)?.to_string()))
                }
                ("plot",[_,_,l,h]) => {
                    let lo=number(l,vars)?; let hi=number(h,vars)?;
                    if lo>=hi {return Err("Choose an upper plot bound greater than the lower bound.".into());}
                    let step=checked(&(&hi-&lo)/&Q::from_u64(32))?;
                    let mut plot=Answer::new("plot",format!("{} on [{lo}, {hi}]",p.to_expr()));
                    for i in 0..=32 { let x=checked(&lo+&(&step*&Q::from_u64(i)))?; plot.points.push((x.to_string(),at(&p,&x)?.to_string())); }
                    Ok(plot)
                }
                _ => Err(format!("Incorrect number of arguments to {name}.")),
            }
        }
    }
    let free:Vec<_>=e.free_variables().into_iter().filter(|v|!vars.contains_key(v)).collect();
    if free.len()>1 {return Err("Use one free variable per polynomial.".into());}
    Ok(answer(&polynomial(e,free.first().map(String::as_str).unwrap_or(""),vars)?))
}
