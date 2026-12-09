// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

const ELEMENTS: &str = "H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn Fe Co Ni Cu Zn Ga Ge As Se Br Kr Rb Sr Y Zr Nb Mo Tc Ru Rh Pd Ag Cd In Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm Yb Lu Hf Ta W Re Os Ir Pt Au Hg Tl Pb Bi Po At Rn Fr Ra Ac Th Pa U Np Pu Am Cm Bk Cf Es Fm Md No Lr Rf Db Sg Bh Hs Mt Ds Rg Cn Nh Fl Mc Lv Ts Og";

pub fn atoms(formula: &str) -> Result<BTreeMap<String,u64>,String> {
    if !formula.is_ascii() || formula.is_empty() || formula.len()>256 {return Err("Enter a formula of up to 256 ASCII characters.".into());}
    let bytes=formula.as_bytes();
    let mut pos=0;
    let mut groups=vec![(0u8,BTreeMap::<String,u64>::new())];
    while pos<bytes.len() {
        let ch=bytes[pos]; pos+=1;
        if matches!(ch,b'('|b'[') {
            if groups.len()>=32 {return Err("Formula nesting exceeds 31 groups.".into());}
            groups.push((if ch==b'(' {b')'}else{b']'},BTreeMap::new()));
            continue;
        }
        let counts=if ch.is_ascii_uppercase() {
            let start=pos-1;
            if bytes.get(pos).is_some_and(u8::is_ascii_lowercase) {pos+=1;}
            let symbol=&formula[start..pos];
            if !ELEMENTS.split_ascii_whitespace().any(|s| s==symbol) {return Err(format!("Unknown element {symbol}."));}
            BTreeMap::from([(symbol.to_string(),1u64)])
        }else if matches!(ch,b')'|b']') {
            let (expected,group)=groups.pop().unwrap();
            if ch!=expected || group.is_empty() {return Err("Mismatched or empty formula group.".into());}
            group
        }else {return Err(format!("Unexpected character at position {pos}."));};
        let start=pos;
        while bytes.get(pos).is_some_and(u8::is_ascii_digit) {pos+=1;}
        let multiplier=if pos==start {1}else{formula[start..pos].parse::<u64>().map_err(|_|"Atom count exceeds 64 bits.")?};
        if multiplier==0 {return Err("Atom counts must be positive.".into());}
        let current=&mut groups.last_mut().unwrap().1;
        for (symbol,count) in counts {
            let total=current.entry(symbol).or_default();
            *total=count.checked_mul(multiplier).and_then(|v|total.checked_add(v)).ok_or("Atom count exceeds 64 bits.")?;
        }
    }
    if groups.len()!=1 || groups[0].1.is_empty() {return Err("Incomplete chemical formula.".into());}
    Ok(groups.pop().unwrap().1)
}
