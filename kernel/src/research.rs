// SPDX-License-Identifier: AGPL-3.0-only
use super::{rational::BigInt, Answer};

fn check(numbers: [&str; 4]) -> Result<Answer, String> {
    let integer = |s: &str| -> Result<BigInt, String> {
        if s.len() > 128 || !s.bytes().all(|c| c.is_ascii_digit()) {
            return Err("Use positive decimal integers of at most 128 digits.".into());
        }
        let number = BigInt::from_str(s)?;
        if number.is_zero() { return Err("Denominators must be positive.".into()); }
        Ok(number)
    };
    let [n,x,y,z] = numbers.map(integer);
    let (n,x,y,z) = (n?,x?,y?,z?);
    if n.is_one() { return Err("The conjecture concerns n ≥ 2.".into()); }
    let xy = &x * &y;
    let lhs = &(&xy * &z) * &BigInt::from_i64(4);
    let rhs = &n * &(&(&xy + &(&x * &z)) + &(&y * &z));
    let mut answer = if lhs == rhs {
        Answer::new("witness",format!("4/{n} = 1/{x} + 1/{y} + 1/{z}"))
    } else {
        Answer::new("invalid",format!("4xyz = {lhs}, n(xy + xz + yz) = {rhs}"))
    };
    if lhs == rhs { answer.certificate = Some([n,x,y,z].map(|v| v.to_string())); }
    Ok(answer)
}

fn solve(raw: &str) -> Result<Answer, String> {
    let n: u128 = raw.parse().map_err(|_| "Enter an integer from 2 through 1000000.".to_string())?;
    if !(2..=1_000_000).contains(&n) { return Err("Search accepts 2 ≤ n ≤ 1000000.".into()); }
    let certify = |x:u128,y:u128,z:u128| {
        let mut ds = [x,y,z]; ds.sort();
        check([&n.to_string(),&ds[0].to_string(),&ds[1].to_string(),&ds[2].to_string()])
    };
    if n % 2 == 0 { return certify(n/2,n,n); }
    if n % 3 == 2 { let k=(n+1)/3; return certify(k,n,n*k); }
    if n % 4 == 3 { let x=(n+1)/4; let a=n*x; return certify(x,a+1,a*(a+1)); }
    let mut visited=0;
    for x in n/4+1..=3*n/4 {
        let a=4*x-n; let b=n*x;
        for y in x.max(b/a+1)..=2*b/a {
            if visited == 100_000 { return Ok(Answer::new("inconclusive","Search limit reached after 100000 candidate pairs.")); }
            visited+=1;
            let d=a*y-b;
            if b*y%d==0 { return certify(x,y,b*y/d); }
        }
    }
    Ok(Answer::new("inconclusive",format!("No witness returned after {visited} candidate pairs.")))
}

pub fn command(args: &[&str]) -> Result<Answer, String> {
    match args {
        ["solve", n] => solve(n),
        ["verify", n, x, y, z] => check([n,x,y,z]),
        _ => Err("Use es solve n or es verify n x y z.".into()),
    }
}
