// SPDX-License-Identifier: AGPL-3.0-only
use super::{chemistry, rational::BigRational as Q, Answer};

// Exact scale and offset to the dimension's base unit, including affine temperatures.
fn unit(symbol:&str) -> Option<(&'static str,i64,i64,i64,i64)> {
    Some(match symbol {
        "m"=>("length",1,1,0,1),"km"=>("length",1000,1,0,1),"cm"=>("length",1,100,0,1),"mm"=>("length",1,1000,0,1),
        "in"=>("length",127,5000,0,1),"ft"=>("length",381,1250,0,1),"mi"=>("length",201168,125,0,1),
        "s"=>("time",1,1,0,1),"min"=>("time",60,1,0,1),"h"=>("time",3600,1,0,1),
        "kg"=>("mass",1,1,0,1),"g"=>("mass",1,1000,0,1),"mg"=>("mass",1,1000000,0,1),
        "m/s"=>("speed",1,1,0,1),"km/h"|"km/hr"=>("speed",5,18,0,1),"km/s"=>("speed",1000,1,0,1),"mph"=>("speed",1397,3125,0,1),
        "K"=>("temperature",1,1,0,1),"C"|"°C"=>("temperature",1,1,27315,100),"F"|"°F"=>("temperature",5,9,45967,180),
        _=>return None,
    })
}

pub fn command(words:&[&str])->Result<Answer,String>{
    match words {
        ["chem","atoms",formula] => {
            let atoms=chemistry::atoms(formula)?;
            Ok(Answer::new("composition",atoms.iter().map(|(s,n)|format!("{s} {n}")).collect::<Vec<_>>().join(" · ")))
        }
        ["physics","convert",v,from,to]|["convert",v,from,to] => {
            let q=Q::from_str(v)?;
            let (d1,a,b,c,d)=unit(from).ok_or_else(||format!("Unknown unit {from}."))?;
            let (d2,e,f,g,h)=unit(to).ok_or_else(||format!("Unknown unit {to}."))?;
            if d1!=d2 {return Err(format!("Cannot convert {d1} to {d2}."));}
            let base=&(&q*&Q::from_fraction(a,b))+&Q::from_fraction(c,d);
            if d1=="temperature"&&base.is_negative(){return Err("Temperature is below absolute zero.".into());}
            let value=&(&base-&Q::from_fraction(g,h))/&Q::from_fraction(e,f);
            Ok(Answer::new("quantity",format!("{value} {to}")))
        }
        _=>Err("Use chem atoms FORMULA or physics convert VALUE FROM TO.".into()),
    }
}
