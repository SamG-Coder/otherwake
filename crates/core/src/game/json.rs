//! Just enough JSON to talk to the page.

#[derive(Default)]
pub struct J {
    s: String,
}

pub fn quote(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn number(v: f32) -> String {
    // JSON has no NaN; two decimals are plenty for a HUD.
    if !v.is_finite() {
        return "0".into();
    }
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

impl J {
    fn key(&mut self, k: &str) -> &mut Self {
        if !self.s.is_empty() {
            self.s.push(',');
        }
        self.s.push('"');
        self.s.push_str(k);
        self.s.push_str("\":");
        self
    }
    pub fn str(&mut self, k: &str, v: &str) -> &mut Self {
        self.key(k).s.push_str(&quote(v));
        self
    }
    pub fn num(&mut self, k: &str, v: f32) -> &mut Self {
        self.key(k).s.push_str(&number(v));
        self
    }
    pub fn int(&mut self, k: &str, v: u32) -> &mut Self {
        self.key(k).s.push_str(&v.to_string());
        self
    }
    pub fn yes(&mut self, k: &str, v: bool) -> &mut Self {
        self.key(k).s.push_str(if v { "true" } else { "false" });
        self
    }
    /// Already JSON.
    pub fn raw(&mut self, k: &str, v: &str) -> &mut Self {
        self.key(k).s.push_str(v);
        self
    }
    pub fn obj(&mut self, k: &str, f: impl FnOnce(&mut J)) -> &mut Self {
        let o = object(f);
        self.raw(k, &o)
    }
    pub fn list(&mut self, k: &str, items: &[String]) -> &mut Self {
        let a = format!("[{}]", items.join(","));
        self.raw(k, &a)
    }
    pub fn strs<S: AsRef<str>>(&mut self, k: &str, items: &[S]) -> &mut Self {
        let v: Vec<String> = items.iter().map(|s| quote(s.as_ref())).collect();
        self.list(k, &v)
    }
}

pub fn object(f: impl FnOnce(&mut J)) -> String {
    let mut j = J::default();
    f(&mut j);
    format!("{{{}}}", j.s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_objects() {
        let s = object(|j| {
            j.str("a", "say \"hi\"\n\u{1}").num("b", 1.50).num("c", f32::NAN).int("d", 7).yes("e", true).strs("f", &["x", "y"]).obj("g", |j| {
                j.num("h", -0.001);
            });
        });
        assert_eq!(s, r#"{"a":"say \"hi\"\n\u0001","b":1.5,"c":0,"d":7,"e":true,"f":["x","y"],"g":{"h":0}}"#);
        assert_eq!(object(|_| {}), "{}");
    }
}
