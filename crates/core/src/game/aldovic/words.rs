//! A little language kit: splitting, stemming and forgiving comparison of words.

/// Lower-case words without punctuation; apostrophes vanish ("don't" -> "dont").
pub fn split(text: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    for c in text.chars().flat_map(|c| c.to_lowercase()) {
        if c.is_alphanumeric() {
            cur.push(c);
        } else if c == '\'' || c == '\u{2019}' {
            continue;
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Cuts common endings, so that "burning", "burned" and "burns" meet at "burn".
pub fn stem(w: &str) -> String {
    let n = w.chars().count();
    if !w.is_ascii() || n < 4 {
        return w.to_string();
    }
    let cut = |k: usize| w[..n - k].to_string();
    let undouble = |s: String| {
        let b = s.as_bytes();
        let l = b.len();
        if l > 3 && b[l - 1] == b[l - 2] && !matches!(b[l - 1], b'l' | b's' | b'e' | b'o') {
            s[..l - 1].to_string()
        } else {
            s
        }
    };
    if n > 5 && w.ends_with("ies") {
        return format!("{}y", cut(3));
    }
    if n > 5 && w.ends_with("ing") {
        return undouble(cut(3));
    }
    if n > 4 && w.ends_with("ed") && !w.ends_with("eed") {
        return undouble(cut(2));
    }
    if n > 4 && (w.ends_with("ches") || w.ends_with("shes") || w.ends_with("xes") || w.ends_with("sses")) {
        return cut(2);
    }
    if w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("us") && !w.ends_with("is") {
        return cut(1);
    }
    w.to_string()
}

/// Everyday words that must not be mistaken for typos of others.
pub const EVERYDAY: &str = "the there their then than that this these those thing things think with without would could should have has had been being were was will wont they them your yours mine ours here hear heard near next text test best rest nest west east north south left right over under after before again about above below because while where when what which who whom whose why how much many some someone something anything everything nothing nobody everybody people person place really very just only even still also well good great nice fine little long short high low same other another every each both few most more less make made take took taken give gave given come came goes going went done doing does say said says tell told talk speak spoke ask asked answer want wants need needs like likes look looks looking feel feels know knows knew keep kept let lets put puts use used work works try tries call called back down into onto from around through between against during until since today day days week year years time times once twice always never sometimes maybe perhaps please yes okay sure cool wait stop start begin end close open play game games world door house road tree trees grass bird birds animal animals man woman boy girl kid old young new real big small huge tiny fast slow hard easy strong hot cold dark light bright black white red blue green yellow orange purple lore wolf wolves king ring rings love hate live life lives death dead alive kill killed fight fights walk walks run runs jump jumps sing song wing wind mind kind find hand hands head face eyes hair heart part start smart sword word words story stories write wrote read touch order stone stones power powerful spell spells magic master water weather bread sweet sleep steal steel wheel while white write whole hole hold told gold mold cave gave save safe sale tale tall wall well will fill feel fell fall";

/// Edit distance, swaps of neighbours counting once, given up past `max`.
fn distance(a: &[u8], b: &[u8], max: usize) -> usize {
    if a.len().abs_diff(b.len()) > max {
        return max + 1;
    }
    let mut two: Vec<usize> = vec![];
    let mut one: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let mut d = (one[j] + 1).min(row[j - 1] + 1).min(one[j - 1] + (a[i - 1] != b[j - 1]) as usize);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(two[j - 2] + 1);
            }
            row.push(d);
        }
        two = one;
        one = row;
    }
    one[b.len()]
}

/// How well a typed word matches a known one: 1 exact, less for typos, 0 no.
pub fn alike(typed: &str, known: &str) -> f32 {
    if typed == known {
        return 1.0;
    }
    let (a, b) = (stem(typed), stem(known));
    if a == b {
        return 0.97;
    }
    let trim = |s: &str| s.trim_end_matches('e').to_string();
    if trim(&a) == trim(&b) {
        return 0.95;
    }
    // Typos, before or after cutting the ending.
    slip(&a, &b).max(slip(typed, known))
}

/// Swapped letters in a short word, one slip in a middling one, two in a long
/// one, never in the first letter.
fn slip(a: &str, b: &str) -> f32 {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let n = a.len().min(b.len());
    if n < 4 || a[0] != b[0] {
        return 0.0;
    }
    let max = if n >= 8 { 2 } else { 1 };
    let d = distance(a, b, max);
    // "heal" is not a misspelt "heat", but "fier" is a misspelt "fire".
    let swapped = || {
        let (mut x, mut y) = (a.to_vec(), b.to_vec());
        x.sort_unstable();
        y.sort_unstable();
        x == y
    };
    if d > max || (n == 4 && !swapped()) {
        return 0.0;
    }
    0.86 - 0.12 * d.saturating_sub(1) as f32
}

/// Like [`alike`], but a word that means something already is taken at its word.
pub fn alike_in(typed: &str, known: &str, familiar: bool) -> f32 {
    let s = alike(typed, known);
    if familiar && s < 0.9 {
        0.0
    } else {
        s
    }
}

/// Small whole numbers, as digits or words.
pub fn number(w: &str) -> Option<i64> {
    if let Ok(n) = w.parse::<i64>() {
        return Some(n);
    }
    const N: [&str; 21] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty",
    ];
    N.iter().position(|x| *x == w).map(|i| i as i64).or(match w {
        "single" => Some(1),
        "couple" | "pair" | "double" | "twin" => Some(2),
        "few" | "several" | "triple" => Some(3),
        "many" | "lots" | "bunch" => Some(5),
        "dozen" => Some(12),
        "hundred" => Some(100),
        "thousand" => Some(1000),
        "million" => Some(1_000_000),
        _ => None,
    })
}

/// Does the word mean something as it stands?
pub fn everyday(w: &str) -> bool {
    use std::sync::OnceLock;
    static S: OnceLock<std::collections::HashSet<&'static str>> = OnceLock::new();
    S.get_or_init(|| EVERYDAY.split(' ').collect()).contains(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_split_and_stem() {
        assert_eq!(split("Don't PANIC, it's fine!"), ["dont", "panic", "its", "fine"]);
        for (a, b) in [("burning", "burn"), ("wolves", "wolve"), ("running", "run"), ("spears", "spear"), ("enemies", "enemy"), ("glass", "glass"), ("exploded", "explod")] {
            assert_eq!(stem(a), b);
        }
    }

    #[test]
    fn typos_are_forgiven_but_not_everything() {
        assert!(alike("firball", "fireball") > 0.7);
        assert!(alike("lightnign", "lightning") > 0.7);
        assert!(alike("explodes", "explode") > 0.9);
        assert!(alike("ice", "ace") == 0.0);
        assert!(alike("wolf", "golf") == 0.0);
        assert!(alike("heal", "health") == 0.0);
        assert!(alike("heal", "heat") == 0.0);
        assert!(alike("fier", "fire") > 0.7);
        assert!(alike_in("shield", "shiel", false) > 0.7 && alike_in("shield", "shiel", true) == 0.0);
        assert!(number("seven") == Some(7) && number("42") == Some(42) && number("cat").is_none());
    }
}
