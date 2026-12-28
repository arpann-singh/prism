//! The calculator inside search: `2*(3+4)`, `sqrt(2)`, `15% of 80`.

/// `comma`: the user writes decimals with one, so `1,500` is one and a half. Everybody else means fifteen hundred.
pub fn eval(src: &str, comma: bool) -> Option<f64> {
    let s = src.trim().trim_end_matches('=');
    let s = if comma { s.to_string() } else { ungroup(s) };
    let s = s.replace(',', ".").replace('×', "*").replace('÷', "/").replace(" of ", "*").replace(" z ", "*");
    if !s.chars().any(|c| c.is_ascii_digit()) && !s.contains("pi") {
        return None;
    }
    let whole: String = s.split_whitespace().collect();
    // A bare number is not a calculation.
    if whole.parse::<f64>().is_ok() || !spaced(&s) {
        return None;
    }
    let mut p = P { c: whole.chars().collect(), i: 0, depth: 0 };
    let v = p.sum()?;
    (p.i == p.c.len() && v.is_finite()).then_some(v)
}

/// `5,000` → `5000`. What is not grouped in thousands stays as it is: `1,5`, `0,500`.
fn ungroup(s: &str) -> String {
    let number = |c: char| c.is_ascii_digit() || matches!(c, ',' | '.');
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find(number) {
        let (before, from) = rest.split_at(at);
        let (n, after) = from.split_at(from.find(|c| !number(c)).unwrap_or(from.len()));
        let whole = n.split('.').next().unwrap_or("");
        let groups: Vec<&str> = whole.split(',').collect();
        let grouped = match groups[..] {
            [first, ref more @ ..] => !more.is_empty() && (1..=3).contains(&first.len()) && !first.starts_with('0') && more.iter().all(|g| g.len() == 3),
            _ => false,
        };
        out += before;
        out += &if grouped { whole.replace(',', "") + &n[whole.len()..] } else { n.to_string() };
        rest = after;
    }
    out + rest
}

/// Between two digits a space can only part thousands: `10 000`, but not `2 3`.
fn spaced(s: &str) -> bool {
    let other = |c: char| !c.is_ascii_digit() && c != '.';
    let words: Vec<&str> = s.split_whitespace().collect();
    words.windows(2).all(|w| {
        let (a, b) = (w[0].rsplit(other).next().unwrap_or(""), w[1].split(other).next().unwrap_or(""));
        a.is_empty() || b.is_empty() || a.len() <= 3 && !a.contains('.') && b.split('.').next().is_some_and(|b| b.len() == 3)
    })
}

pub fn show(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    let s = format!("{v:.10}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    // What rounds away to nothing has no sign either: `1-0.9-0.1` is a hair below zero.
    if s == "-0" { "0" } else { s }.to_string()
}

/// Unit & developer conversions: `100 km to mi`, `72f to c`, `255 to hex`, `0xff`.
pub fn convert(src: &str) -> Option<String> {
    let q = src.trim().to_ascii_lowercase();
    if let Some(hex) = q.strip_prefix("0x") {
        let n = u64::from_str_radix(hex, 16).ok()?;
        return Some(n.to_string());
    }
    let parts: Vec<&str> = q.split_whitespace().collect();
    let (num_str, from, to) = match parts[..] {
        [n, f, "to" | "in", t] => (n, f, t),
        [nf, "to" | "in", t] => {
            let split = nf.find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')?;
            (&nf[..split], &nf[split..], t)
        }
        _ => return None,
    };
    let val: f64 = num_str.parse().ok()?;
    let round = |v: f64| format!("{:.2}", v).trim_end_matches('0').trim_end_matches('.').to_string();
    match (from, to) {
        ("c", "f") => Some(format!("{} °F", round(val * 1.8 + 32.0))),
        ("f", "c") => Some(format!("{} °C", round((val - 32.0) / 1.8))),
        ("c", "k") => Some(format!("{} K", round(val + 273.15))),
        ("k", "c") => Some(format!("{} °C", round(val - 273.15))),
        ("km", "mi") => Some(format!("{} mi", round(val * 0.621371))),
        ("mi", "km") => Some(format!("{} km", round(val * 1.60934))),
        ("m", "ft") => Some(format!("{} ft", round(val * 3.28084))),
        ("ft", "m") => Some(format!("{} m", round(val * 0.3048))),
        ("cm", "in") => Some(format!("{} in", round(val * 0.393701))),
        ("in", "cm") => Some(format!("{} cm", round(val * 2.54))),
        ("kg", "lb") => Some(format!("{} lb", round(val * 2.20462))),
        ("lb", "kg") => Some(format!("{} kg", round(val * 0.453592))),
        ("g", "oz") => Some(format!("{} oz", round(val * 0.035274))),
        ("oz", "g") => Some(format!("{} g", round(val * 28.3495))),
        ("gb", "mb") => Some(format!("{} MB", round(val * 1024.0))),
        ("mb", "gb") => Some(format!("{} GB", round(val / 1024.0))),
        ("tb", "gb") => Some(format!("{} GB", round(val * 1024.0))),
        ("gb", "tb") => Some(format!("{} TB", round(val / 1024.0))),
        ("", "hex") if val >= 0.0 && val.fract() == 0.0 => Some(format!("0x{:x}", val as u64)),
        _ => None,
    }
}

struct P {
    c: Vec<char>,
    i: usize,
    depth: u32,
}

impl P {
    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }
    fn eat(&mut self, c: char) -> bool {
        let ok = self.peek() == Some(c);
        self.i += ok as usize;
        ok
    }
    fn sum(&mut self) -> Option<f64> {
        self.depth += 1;
        if self.depth > 64 {
            return None;
        }
        let mut v = self.product()?;
        loop {
            if self.eat('+') {
                v += self.product()?
            } else if self.eat('-') {
                v -= self.product()?
            } else {
                self.depth -= 1;
                return Some(v);
            }
        }
    }
    fn product(&mut self) -> Option<f64> {
        let mut v = self.unary()?;
        loop {
            if self.eat('*') {
                v *= self.unary()?
            } else if self.eat('/') {
                v /= self.unary()?
            } else if self.peek() == Some('(') {
                v *= self.unary()?
            } else {
                return Some(v);
            }
        }
    }
    fn unary(&mut self) -> Option<f64> {
        let mut neg = false;
        while let Some(c @ ('-' | '+')) = self.peek() {
            neg ^= c == '-';
            self.i += 1;
        }
        let v = self.power()?;
        Some(if neg { -v } else { v })
    }
    fn power(&mut self) -> Option<f64> {
        let mut b = self.atom()?;
        while self.eat('%') {
            b /= 100.0;
        }
        if self.eat('^') {
            self.depth += 1;
            if self.depth > 64 {
                return None;
            }
            b = b.powf(self.unary()?);
            self.depth -= 1;
        }
        Some(b)
    }
    fn atom(&mut self) -> Option<f64> {
        if self.eat('(') {
            let v = self.sum()?;
            return self.eat(')').then_some(v);
        }
        let s = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
            self.i += 1;
        }
        if self.i > s {
            return self.c[s..self.i].iter().collect::<String>().parse().ok();
        }
        while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            self.i += 1;
        }
        let name: String = self.c[s..self.i].iter().collect();
        match name.as_str() {
            "pi" => return Some(std::f64::consts::PI),
            "e" => return Some(std::f64::consts::E),
            _ => {}
        }
        if !self.eat('(') {
            return None;
        }
        let v = self.sum()?;
        if !self.eat(')') {
            return None;
        }
        Some(match name.as_str() {
            "sqrt" => v.sqrt(),
            "sin" => v.sin(),
            "cos" => v.cos(),
            "tan" => v.tan(),
            "ln" => v.ln(),
            "log" => v.log10(),
            "abs" => v.abs(),
            "round" => v.round(),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn works() {
        let ok = |s: &str, v: &str| assert_eq!(eval(s, false).map(show).as_deref(), Some(v), "{s}");
        ok("2*(3+4)", "14");
        ok("2+3*4-1", "13");
        ok("-2^2", "-4");
        ok("15% of 80", "12");
        ok("1,5 * 2", "3");
        ok("0.1+0.2", "0.3");
        ok("sqrt(2)*10", "14.1421356237");
        ok("2(3)", "6");
        for bad in ["42", "disc", "3+", "1/0", "c++", "2026-", "x64"] {
            assert_eq!(eval(bad, false), None, "{bad}");
        }
        assert_eq!(eval(&"(".repeat(100_000), false), None);
        assert_eq!(eval(&"2^".repeat(100_000), false), None);
        ok("2^3^2", "512");
        ok("1-0.9-0.1", "0");
        ok("-sin(pi)", "0");
        ok("10 000 * 2", "20000");
        ok("1 000 000.5+1", "1000001.5");
        ok(" 2 * ( 3 + 4 ) ", "14");
        for bad in ["7 11", "2026 12", "10 000", "2 3*4", "4*2 3", "1.5 000+1", "1000 000+1"] {
            assert_eq!(eval(bad, false), None, "{bad}");
        }
    }
    #[test]
    fn commas() {
        for (s, point, comma) in [
            ("5,000+500", "5500", "505"),
            ("1,234.56*2", "2469.12", ""),
            ("1,000,000+1", "1000001", ""),
            ("1,00,000+1", "", ""),
            ("(2,000+1)*1,000", "2001000", "3"),
            ("1,5 * 2", "3", "3"),
            ("0,500*2", "1", "1"),
            ("1,5000*2", "3", "3"),
            ("1.234,500*2", "", ""),
            (",500*2", "1", "1"),
        ] {
            assert_eq!(eval(s, false).map(show).unwrap_or_default(), point, "{s}");
            assert_eq!(eval(s, true).map(show).unwrap_or_default(), comma, "{s} where decimals have a comma");
        }
    }
    #[test]
    fn unit_conversions() {
        assert_eq!(convert("100 km to mi").as_deref(), Some("62.14 mi"));
        assert_eq!(convert("72f to c").as_deref(), Some("22.22 °C"));
        assert_eq!(convert("0xff").as_deref(), Some("255"));
        assert_eq!(convert("255  to hex").as_deref(), None);
        assert_eq!(convert("10 kg in lb").as_deref(), Some("22.05 lb"));
    }
}
