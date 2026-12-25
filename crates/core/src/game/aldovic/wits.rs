//! What makes Aldovic clever: several wishes in one breath, a memory, promises kept later,
//! plans, comparisons, games, and a long list of things worth asking.

use super::*;
use crate::fx::ELEMS;

/// Something Aldovic does by itself from now on. Kept with the story, like everything it is told.
const ORDERS: [(&str, &str, &str); 6] = [
    ("order:heal", "Heal me whenever I'm low", "patch you up whenever you're low in a fight"),
    ("order:drink", "Drink a potion when I'm about to fall", "hand you a red draught before you fall"),
    ("order:echo", "Call the Echoes whenever a fight starts", "call the Echoes when a fight starts"),
    ("order:points", "Spend my points automatically", "spend your points as they come in"),
    ("order:chest", "Tell me whenever there's a chest nearby", "tell you when there's a chest nearby"),
    ("order:night", "Tell me whenever it gets dark", "tell you when it gets dark"),
];

/// A game that is going on.
#[derive(Clone, Debug)]
enum Play {
    Guess { n: i64, tries: u32 },
    Quiz { at: usize, asked: usize, right: u32 },
    Word { word: &'static str, tried: Vec<char>, left: u32 },
}

#[derive(Default)]
pub(in crate::game) struct Wits {
    play: Option<Play>,
    /// When, and what to say then.
    timers: Vec<(f32, String)>,
    tick: f32,
    rest: f32,
    /// Chests that have been mentioned, and whether it was dark.
    told: Vec<usize>,
    dark: bool,
}

const QUIZ: [(&str, &[&str], &str); 18] = [
    ("Which stone never moves in Lanternrest's square, and has water in it?", &["fountain"], "The fountain. It has its own knight."),
    ("How many glowcaps make one red draught?", &["three", "3"], "Three. The arithmetic hasn't changed in a century."),
    ("Who runs the forge?", &["dagna"], "Dagna. She shouts at metal until it behaves."),
    ("What does the king of the crypt have too much of?", &["mana", "infinite mana", "magic"], "Mana. All there is, and no way to switch it off."),
    ("What's Pip's sword made of?", &["stick", "wood", "a stick"], "It's a stick. The courage is real."),
    ("Which element can't a Duskfang stand?", &["fire", "flame"], "Fire. The fur has a lot to do with it."),
    ("Who sells trinkets?", &["mikka"], "Mikka. The ears are real, the discounts aren't."),
    ("What's the inn called?", &["reluctant slime", "the reluctant slime", "slime"], "The Reluctant Slime. There's one in the cellar, too."),
    ("How many Echoes can I hold in mind when we've only just started?", &["one", "1"], "One. It gets livelier later."),
    ("What do you press just before a hit lands?", &["guard", "parry", "block", "right mouse", "rmb"], "Your guard. That's a parry, and it stuns them."),
    ("Who listens to mushrooms?", &["sylwen"], "Sylwen. The unsettling part is that they listen back."),
    ("What's the lake called?", &["stillmere"], "Stillmere. It has never dropped the moon."),
    ("What brought us here: a parcel, a wedding or a tax return?", &["parcel", "a parcel", "package", "truck"], "A parcel. We did sign for it."),
    ("Who guards the gate that needs no guarding?", &["tobb", "corporal tobb"], "Corporal Tobb, very thoroughly."),
    ("What number did you have in the queue: 4,022,001 or 7?", &["4022001", "4 022 001", "first", "022", "4"], "Four million, twenty-two thousand and one. And I was what was left on the shelf."),
    ("How many points do you get for a level?", &["three", "3"], "Three. I asked for more. I got a form."),
    ("What's Starfall made of?", &["star", "a star", "shard", "star shard"], "A star. Dagna says it was a small one."),
    ("What's an echo called before we bind it: a problem, a pet or a potion?", &["problem", "a problem"], "A problem. That was the easy one."),
];

const WORDS: [&str; 24] = ["lantern", "mushroom", "goblin", "waystone", "fountain", "parcel", "dragon", "blanket", "starfall", "crypt", "slime", "whisper", "captain", "umbrella", "potion", "turnip", "meadow", "wizard", "treasure", "shadow", "thunder", "crown", "golem", "dawn"];

/// Words with which an order begins, so that an "and" before them joins two orders.
const VERBS: [&str; 62] = [
    "heal", "show", "take", "lead", "guide", "make", "create", "craft", "cast", "conjure", "open", "tell", "what", "where", "who", "how", "why", "when", "which", "call", "send", "dismiss", "summon", "put", "spend", "remind", "remember", "give", "find", "scan", "save", "flip", "roll", "sing", "read", "explain",
    "describe", "protect", "shield", "attack", "help", "stop", "start", "quiz", "play", "compare", "plan", "prepare", "get", "bring", "forget", "rename", "is", "are", "can", "do", "warn", "look", "check", "list", "surprise", "write",
];

fn has(w: &[String], l: &[&str]) -> bool {
    w.iter().any(|x| l.contains(&x.as_str()))
}
fn says(w: &[String], phrase: &str) -> bool {
    let p: Vec<&str> = phrase.split(' ').collect();
    w.windows(p.len()).any(|x| x.iter().zip(&p).all(|(a, b)| a == b))
}
fn any(w: &[String], l: &[&str]) -> bool {
    l.iter().any(|p| says(w, p))
}

/// Seconds, from "5 minutes", "half an hour", "an hour and a half".
fn period(w: &[String]) -> Option<f32> {
    for (i, x) in w.iter().enumerate() {
        let unit = match x.as_str() {
            "second" | "seconds" | "sec" | "secs" | "s" => 1.0,
            "minute" | "minutes" | "min" | "mins" => 60.0,
            "hour" | "hours" => 3600.0,
            _ => continue,
        };
        let before = |k: usize| i.checked_sub(k).map(|j| w[j].as_str()).unwrap_or("");
        let n = match before(1) {
            "a" | "an" if before(2) == "half" => 0.5,
            "half" => 0.5,
            "a" | "an" | "one" => 1.0,
            b => number(b).filter(|n| *n > 0)? as f32,
        };
        let more = if any(&w[i..], &["and a half"]) { 0.5 } else { 0.0 };
        return Some((n + more) * unit);
    }
    None
}
fn long(s: f32) -> String {
    let (n, unit) = if s < 90.0 {
        (s.round() as u32, "second")
    } else if s < 5400.0 {
        ((s / 60.0).round() as u32, "minute")
    } else {
        ((s / 3600.0).round() as u32, "hour")
    };
    format!("{} {unit}{}", extra::count(n), if n == 1 { "" } else { "s" })
}

/// What was said about oneself, as the other one would say it.
fn mirror(text: &str) -> String {
    let mut out: Vec<String> = vec![];
    for w in text.split_whitespace() {
        let end: String = w.chars().rev().take_while(|c| ".,!?".contains(*c)).collect::<Vec<_>>().into_iter().rev().collect();
        let core = &w[..w.len() - end.len()];
        let new = match core.to_lowercase().replace('\u{2019}', "'").as_str() {
            "i" => "you",
            "i'm" | "im" => "you're",
            "i've" => "you've",
            "i'll" => "you'll",
            "i'd" => "you'd",
            "my" => "your",
            "mine" => "yours",
            "me" => "you",
            "myself" => "yourself",
            "am" => "are",
            "your" => "my",
            "you" => "I",
            _ => core,
        };
        out.push(format!("{new}{end}"));
    }
    out.join(" ").replace("you was", "you were")
}

/// The text after the first of these beginnings, wherever it stands.
fn after<'a>(text: &'a str, l: &[&str]) -> Option<&'a str> {
    let low = text.to_ascii_lowercase();
    l.iter().find_map(|p| low.find(p).map(|i| text[i + p.len()..].trim().trim_end_matches(['.', '!', '?']).trim())).filter(|t| !t.is_empty())
}

/// All creatures that are named, each once, longest names first.
fn creatures(typed: &[String]) -> Vec<Breed> {
    let mut left = typed.to_vec();
    let mut names: Vec<(Breed, Vec<String>)> = FOE_WORDS.iter().flat_map(|(b, l)| l.iter().map(|w| (*b, norm(w)))).collect();
    names.sort_by_key(|n| std::cmp::Reverse(n.1.len()));
    let mut found: Vec<(usize, Breed)> = vec![];
    for (b, n) in names {
        while let Some(i) = (0..=left.len().saturating_sub(n.len())).find(|i| left.len() >= n.len() && left[*i..*i + n.len()].iter().zip(&n).all(|(a, b)| alike(a, b) > 0.9)) {
            left[i..i + n.len()].iter_mut().for_each(|x| *x = "-".into());
            if !found.iter().any(|f| f.1 == b) {
                found.push((i, b));
            }
        }
    }
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|f| f.1).collect()
}

/// One breath, taken apart into its wishes. A single one if it cannot be.
fn clauses(text: &str) -> Vec<String> {
    let first = norm(text);
    if first.iter().take(3).any(|w| ["remember", "remind", "call", "name", "rename", "note"].contains(&w.as_str())) || text.chars().any(|c| c == '"') {
        return vec![text.to_string()];
    }
    let mut out: Vec<String> = vec![String::new()];
    let words: Vec<&str> = text.split_whitespace().collect();
    let plain = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'').to_lowercase();
    let mut i = 0;
    while i < words.len() {
        let w = plain(words[i]);
        let mut k = i;
        // "and then please", "then", "also".
        while k < words.len() && ["and", "then", "also", "after", "that", "please", "next"].contains(&plain(words[k]).as_str()) {
            k += 1;
        }
        let begins = |k: usize| words.get(k).is_some_and(|x| VERBS.contains(&plain(x).as_str()));
        let ended = i > 0 && words[i - 1].ends_with(['.', '!', '?', ';']);
        let comma = i > 0 && words[i - 1].ends_with(',');
        let here = i > 0 && ((k > i && begins(k) && ["and", "then", "also"].contains(&w.as_str())) || (comma && begins(i)) || ended);
        if here {
            out.push(String::new());
            i = if k > i && begins(k) { k } else { i };
        }
        let last = out.last_mut().unwrap();
        if !last.is_empty() {
            last.push(' ');
        }
        last.push_str(words[i]);
        i += 1;
    }
    out.iter_mut().for_each(|c| *c = c.trim_end_matches([',', ';']).trim().to_string());
    out.retain(|c| c.chars().any(|c| c.is_alphanumeric()));
    out
}

/// Things one may say that are wishes of nobody.
const POLITE: [Id; 9] = [Id::Greet, Id::Thanks, Id::Mm, Id::Yes, Id::No, Id::Really, Id::Why, Id::Laugh, Id::Praise];

impl Game {
    // ------------------------------------------------------------ Several things at once

    /// Everything that was asked for in one breath, one after another. None if it is one thing.
    pub(super) fn several(&mut self, text: &str) -> Option<Reply> {
        if matches!(self.story.beat, Beat::Craft | Beat::Ask) || self.aldovic.mind.wits.play.is_some() {
            return None;
        }
        let parts = clauses(text);
        if parts.len() < 2 {
            return None;
        }
        let mut list: Vec<(String, Option<Id>, Option<Topic>)> = vec![];
        for p in parts {
            let own = extra::spell_called(&p, &self.sheet.spells).is_some();
            let s = Scene { own, topic: list.last().and_then(|l| l.2).or(self.aldovic.mind.topic), ..self.scene() };
            let (id, topic) = sense(&p, &s);
            if id == Some(Id::Crisis) {
                return None;
            }
            if id.is_some_and(|i| POLITE.contains(&i)) {
                continue;
            }
            // One that means nothing by itself belongs to the others.
            if id.is_none() && !self.clever(&p) {
                return None;
            }
            list.push((p, id, topic));
        }
        let magic = |i: &Option<Id>| matches!(i, Some(Id::Craft | Id::Refine | Id::Slot | Id::Spend));
        let whole = spell::read(text, self.sheet.lvl).is_some();
        let two = list.iter().filter(|l| l.1 == Some(Id::Craft) && spell::read(&l.0, 60).is_some_and(|(_, n)| !n.guessed_elem && !n.guessed_form)).count();
        if list.len() < 2 || (list.iter().all(|l| magic(&l.1)) && two < 2) || (whole && two == 0 && list.iter().all(|l| magic(&l.1))) {
            return None;
        }
        list.truncate(4);
        let mut all = Reply::default();
        // The window only goes when nothing is left to read.
        let mut shut = true;
        for (p, id, topic) in list {
            let r = match self.wits(&p) {
                Some(r) => r,
                None => self.reply(id, topic, &p),
            };
            if topic.is_some() && id != Some(Id::Craft) {
                self.aldovic.mind.topic = topic;
            }
            if !all.text.is_empty() {
                all.text.push(' ');
            }
            all.text += &r.text;
            all.chips.extend(r.chips);
            all.spell |= r.spell;
            shut &= r.close;
            if all.open.is_empty() {
                all.open = r.open;
            }
        }
        all.chips.retain(|c| !c.0.is_empty());
        all.chips.truncate(7);
        all.close = shut || !all.open.is_empty();
        Some(all)
    }

    /// Whether these are words for this file, without doing anything.
    fn clever(&self, text: &str) -> bool {
        let w = norm(text);
        self.order_named(&w).is_some() || any(&w, &["remind me", "get me ready", "timer for", "quiz me", "play a game", "guess the number"]) || (creatures(&w).len() > 1 && has(&w, &["or", "compare", "versus", "vs"]))
    }

    // ------------------------------------------------------------ Everything clever

    pub(super) fn wits(&mut self, text: &str) -> Option<Reply> {
        let w = norm(text);
        if w.is_empty() {
            return None;
        }
        if let Some(r) = self.playing(text, &w) {
            return Some(r);
        }
        self.recall(text, &w).or_else(|| self.promise(text, &w)).or_else(|| self.order(&w)).or_else(|| self.advise(&w)).or_else(|| self.reckon(text, &w)).or_else(|| self.compose(text, &w)).or_else(|| self.begin_game(&w))
    }

    // ------------------------------------------------------------ Memory

    fn notes(&self) -> Vec<String> {
        self.story.flags.iter().filter_map(|f| f.strip_prefix("note:").and_then(|n| n.get(3..)).map(str::to_string)).collect()
    }
    fn write_down(&mut self, t: &str) {
        let t: String = t.chars().filter(|c| *c != '|').take(120).collect();
        let n = self.story.flags.iter().filter_map(|f| f.strip_prefix("note:")?.get(..2)?.parse::<u32>().ok()).max().map_or(0, |n| n + 1);
        // What has been known the longest goes first.
        if self.notes().len() >= 20 {
            if let Some(f) = self.story.flags.iter().find(|f| f.starts_with("note:")).cloned() {
                self.story.flags.remove(&f);
            }
        }
        // Another favourite of the same kind takes the place of the last one.
        if let Some((what, _)) = t.split_once(" is ").filter(|(a, _)| a.starts_with("your favo")) {
            let old: Vec<String> = self.story.flags.iter().filter(|f| f.starts_with("note:") && f.contains(&format!("{what} is "))).cloned().collect();
            old.iter().for_each(|o| {
                self.story.flags.remove(o);
            });
        }
        self.story.flags.insert(format!("note:{:02}:{t}", n.min(99)));
        self.save();
    }
    fn recall(&mut self, text: &str, w: &[String]) -> Option<Reply> {
        let ask = has(&w[..w.len().min(3)], &["what", "do", "where", "when", "who", "which", "can", "did", "tell"]);
        if any(w, &["forget what i told you", "forget everything i told you", "forget my notes", "delete my notes", "forget everything about me", "clear your memory", "clear my notes"]) {
            let n = self.notes().len();
            self.story.flags.retain(|f| !f.starts_with("note:"));
            self.save();
            return Some(self.plain(if n > 0 { "Gone, all of it. I'll still know you when I see you." } else { "There was nothing to forget. You've been very mysterious." }, "Delete", "notes.md"));
        }
        if !ask {
            if let Some(t) = after(text, &["remember that ", "remember this: ", "remember: ", "remember my ", "keep in mind that ", "note that ", "take a note: ", "do not forget that ", "don't forget that "]).filter(|_| !says(w, "you remember")) {
                let t = if text.to_ascii_lowercase().contains("remember my ") { format!("my {t}") } else { t.to_string() };
                let m = mirror(&t);
                self.write_down(&m);
                let line = self.vary("noted", &["Noted", "Got it, and I won't lose it", "Written down, in ink"]);
                return Some(self.plain(&format!("{line}: {m}. Ask me any time."), "Write", "notes.md"));
            }
            let fond = (says(w, "my favorite") || says(w, "my favourite")) && has(w, &["is", "are"]);
            let likes = w.len() > 2 && w[0] == "i" && ["like", "love", "hate", "prefer"].contains(&w[1].as_str()) && !["you", "this", "it", "that", "to", "how", "your", "when", "aldovic"].contains(&w[2].as_str());
            if fond || likes {
                let m = mirror(text.trim().trim_end_matches(['.', '!']));
                self.write_down(&m);
                let line = self.vary("fond", &["Noted. I collect these.", "Good to know. I've written it down next to your name.", "I'll remember that. I'm good at that part."]);
                return Some(self.plain(&line, "Write", "notes.md"));
            }
            return None;
        }
        if any(w, &["know about me", "remember about me", "i tell you", "i told you", "have i told you", "do you remember", "my notes", "your notes"]) && !has(w, &["name", "again"]) {
            let v = self.notes();
            if v.is_empty() {
                return Some(self.plain("About you? Your level, your sword, and that you ask before you touch things. Tell me more. Say \"remember that\", and whatever comes after it stays with me.", "Read", "notes.md (empty)"));
            }
            let n = v.len();
            let last: Vec<String> = v.into_iter().rev().take(6).map(|x| cap(&x)).collect();
            return Some(self.plain(&format!("{}. {}", last.join(". "), if n > 6 { "And more. I've got pages." } else { "That's all of it, word for word." }), "Read", "notes.md"));
        }
        // "What's my favourite colour?", "where did I park the horse?"
        if has(w, &["my", "i"]) {
            const SMALL: [&str; 34] = ["what", "is", "my", "the", "a", "do", "did", "i", "you", "where", "when", "who", "which", "are", "am", "of", "to", "in", "favorite", "favourite", "can", "me", "tell", "it", "was", "we", "have", "for", "about", "that", "should", "how", "put", "on"];
            let keys: Vec<&String> = w.iter().filter(|x| !SMALL.contains(&x.as_str())).collect();
            let hit = self.notes().into_iter().rev().find(|n| {
                let l = norm(n);
                !keys.is_empty() && keys.iter().all(|k| l.iter().any(|x| alike(x, k) > 0.88))
            });
            if let Some(n) = hit {
                return Some(self.plain(&format!("{}. You told me, and I kept it.", cap(&n)), "Recall", "notes.md"));
            }
            if has(w, &["favorite", "favourite"]) && !has(w, &["your"]) {
                return Some(self.plain("You haven't told me yet. Tell me, and next time I'll know.", "Grep", "notes.md (no matches)"));
            }
        }
        None
    }

    // ------------------------------------------------------------ Later

    fn promise(&mut self, text: &str, w: &[String]) -> Option<Reply> {
        let list = any(w, &["my reminders", "my timers", "my timer", "the timer", "what reminders", "which reminders"]) || any(w, &["stop reminding", "all reminders", "reminders"]);
        if list && has(w, &["cancel", "stop", "delete", "clear", "forget"]) {
            self.aldovic.mind.wits.timers.clear();
            return Some(self.plain("Cancelled. Time may do as it likes again.", "Clear", "reminders"));
        }
        if list && !has(w, &["set"]) {
            let v: Vec<String> = self.aldovic.mind.wits.timers.iter().map(|(at, t)| format!("in {}: {}", long((at - self.real).max(1.0)), t.trim_end_matches('.'))).collect();
            return Some(if v.is_empty() { self.plain("There's nothing on the list. Say \"remind me in ten minutes to\", and something.", "Read", "reminders (none)") } else { self.plain(&format!("{}.", cap(&v.join(". "))), "Read", "reminders") });
        }
        let remind = any(w, &["remind me", "wake me"]) && !any(w, &["remind me what", "remind me who", "remind me where", "remind me how"]);
        let timer = has(w, &["timer", "alarm"]) && (has(w, &["set", "start"]) || period(w).is_some());
        if !remind && !timer {
            return None;
        }
        let Some(secs) = period(w) else {
            return Some(self.plain("Gladly. In how long? Say it like \"remind me in ten minutes to stretch\".", "Set", "reminder (when?)"));
        };
        let secs = secs.clamp(3.0, 6.0 * 3600.0);
        let what = if remind { after(text, &[" to ", " that ", " about "]) } else { None }.map(|t| {
            // "To feed the cat in five minutes": the time is not part of it.
            let low = t.to_ascii_lowercase();
            let cut = low.rfind(" in ").filter(|i| period(&norm(&t[*i..])).is_some()).unwrap_or(t.len());
            mirror(t[..cut].trim())
        });
        let line = match &what {
            Some(t) if !t.is_empty() => format!("You asked me to remind you: {t}."),
            _ => "Time's up. You asked me to say so.".to_string(),
        };
        self.aldovic.mind.wits.timers.push((self.real + secs, line));
        self.aldovic.mind.wits.timers.truncate(8);
        Some(self.plain(&format!("I'll tell you in {}. I count while you fight.", long(secs)), "Set", &format!("reminder: {}", long(secs))))
    }

    /// Which standing order is meant.
    fn order_named(&self, w: &[String]) -> Option<usize> {
        let standing = has(w, &["whenever", "always", "automatically", "automatic", "auto", "every"]) || any(w, &["from now on", "when i am low", "when i am hurt", "if i am low", "when i am about", "when a fight", "when we fight", "when there is", "if there is", "when it gets", "when you see", "on your own", "by yourself"]);
        if !standing || (has(w, &["why", "how"]) && !says(w, "how about")) {
            return None;
        }
        Some(if has(w, &["drink", "drinking", "potion", "potions", "draught", "draughts"]) {
            1
        } else if has(w, &["heal", "healing", "patch", "patching", "hp", "health", "mend"]) {
            0
        } else if has(w, &["echo", "echoes", "wolf", "summon", "summons", "pets"]) {
            2
        } else if has(w, &["points", "stats", "point"]) {
            3
        } else if has(w, &["chest", "chests", "treasure", "treasures", "loot"]) {
            4
        } else if has(w, &["night", "dark"]) {
            5
        } else {
            return None;
        })
    }
    fn order(&mut self, w: &[String]) -> Option<Reply> {
        let on: Vec<usize> = (0..ORDERS.len()).filter(|i| self.story.has(ORDERS[*i].0)).collect();
        let stop = has(w, &["stop", "cancel", "clear", "end", "no", "forget", "not", "never"]);
        if any(w, &["your orders", "standing orders", "my orders", "all orders", "the orders", "your instructions for"]) {
            if stop {
                self.story.flags.retain(|f| !f.starts_with("order:"));
                self.save();
                return Some(self.plain("All standing orders are cancelled. I'll wait to be asked.", "Clear", "orders.md"));
            }
            if on.is_empty() {
                return Some(self.plain("None at the moment. Try \"heal me whenever I'm low\", \"spend my points automatically\" or \"tell me when there's a chest nearby\", and I'll do it without being asked.", "Read", "orders.md (empty)"));
            }
            let v: Vec<&str> = on.iter().map(|i| ORDERS[*i].2).collect();
            return Some(self.plain(&format!("From now on I {}. Say \"stop\" and which one, or \"cancel all orders\".", join_and(&v)), "Read", "orders.md"));
        }
        let i = self.order_named(w)?;
        let (key, _, does) = ORDERS[i];
        if stop {
            let was = self.story.flags.remove(key);
            self.save();
            return Some(self.plain(&if was { format!("All right, I won't {does} any more unless you ask.") } else { "I wasn't doing that. But I'll carry on not doing it.".into() }, "Remove", "orders.md"));
        }
        self.story.flags.insert(key.into());
        self.save();
        let tail = match i {
            1 if self.sheet.item(Item::Potion) == 0 => " We haven't got one just now, though.",
            2 if self.sheet.echoes.is_empty() => " We'll need an Echo first, of course.",
            _ => " No need to ask again.",
        };
        Some(self.plain(&format!("From now on I'll {does}.{tail}"), "Write", "orders.md"))
    }

    /// Keeps promises. Runs with the game, not with the page.
    pub(in crate::game) fn step_wits(&mut self, real: f32) {
        let t = &mut self.aldovic.mind.wits;
        t.rest -= real;
        t.tick += real;
        if t.tick < 0.4 {
            return;
        }
        t.tick = 0.0;
        if !self.story.met || self.others.taken || self.title_on || self.chat || self.quiet() || matches!(self.hero.act, Act::Dead | Act::Lie) {
            return;
        }
        let now = self.real;
        if let Some(i) = self.aldovic.mind.wits.timers.iter().position(|t| t.0 <= now) {
            let (_, line) = self.aldovic.mind.wits.timers.remove(i);
            self.fx.ui("ding");
            let line = self.fill(&line);
            self.say(&line);
        }
        let fight = self.danger();
        let hp = self.hero.hp / self.sheet.max_hp();
        if fight && hp < 0.42 && self.story.has("order:heal") && self.hero.assist <= 0.0 && self.story.beat != Beat::Ask {
            self.assist();
        } else if fight && hp < 0.25 && self.story.has("order:drink") && self.sheet.item(Item::Potion) > 0 && self.hero.potion <= 0.0 {
            self.drink();
        }
        if fight && self.story.has("order:echo") && self.story.binding && self.echoes.is_empty() && !self.sheet.echoes.is_empty() && self.aldovic.mind.wits.rest <= 0.0 {
            self.aldovic.mind.wits.rest = 25.0;
            self.summon(None);
        }
        if !fight && self.sheet.points > 0 && self.story.has("order:points") {
            let plan = self.plan_points();
            let n = plan.iter().filter(|k| self.spend(**k)).count();
            if n > 0 {
                self.save();
                self.say(&format!("I've filed your {} points, as agreed. You look taller.", extra::count(n as u32)));
            }
        }
        if !fight && self.story.has("order:chest") {
            let p = self.hero.pos;
            let new = (0..self.world.chests.len()).find(|i| {
                let c = &self.world.chests[*i];
                self.story.chests & (1 << i) == 0 && in_crypt(c.pos) == in_crypt(p) && c.pos.distance(p) < 45.0 && !self.aldovic.mind.wits.told.contains(i)
            });
            if let Some(i) = new {
                self.aldovic.mind.wits.told.push(i);
                let d = flat(self.world.chests[i].pos - p);
                self.say(&format!("There's a chest nearby. {} {}. You asked me to mention it.", cap(&metres(d.length())), compass(d)));
            }
        }
        let dark = self.night() > 0.5;
        if dark && !self.aldovic.mind.wits.dark && self.story.has("order:night") {
            self.say("It's getting dark. You wanted to know. The dark wanted you not to.");
        }
        self.aldovic.mind.wits.dark = dark;
    }

    // ------------------------------------------------------------ Advice

    /// The next enemy that matters for the story.
    fn next_boss(&self) -> Option<Breed> {
        [(Beat::Bind, Breed::Alpha), (Beat::Dagna, Breed::Golem), (Beat::Hall, Breed::Captain), (Beat::Dawn, Breed::King)].into_iter().find(|x| self.story.beat < x.0).map(|x| x.1)
    }
    fn weakness(&self, b: Breed) -> Option<Elem> {
        b.info().weak.filter(|_| b.info().boss || self.sheet.known[b as usize] >= 0.15)
    }

    fn advise(&mut self, w: &[String]) -> Option<Reply> {
        let foes = creatures(w);
        if any(w, &["get me ready", "get ready", "prepare me", "set me up", "sort me out", "optimize me", "optimise me", "do everything", "take care of everything", "get everything ready", "make me ready", "fix my build", "best build"]) {
            return Some(self.make_ready(foes.first().copied()));
        }
        let choice = has(w, &["or", "versus", "vs", "compare", "than", "between", "difference"]);
        if foes.len() > 1 && choice {
            return Some(self.compare(foes[0], foes[1]));
        }
        if has(w, &["compare", "strongest", "cheapest", "fastest", "best"]) && any(w, &["my spells", "of my spells", "spells do i have", "spell do i have"]) {
            return Some(self.compare_spells(w));
        }
        if any(w, &["protect me", "defend me", "shield me", "cover me"]) && w.len() < 5 && !self.danger() {
            return Some(self.plain("From what? It's quiet. If you want to be sure for later, say \"heal me whenever I'm low\", or have me put a shield on a key. In a fight, press Q, and I'm in front of you.", "Scan", "threats (none)"));
        }
        let plan = has(w, &["plan", "prepare", "preparation", "ready", "checklist", "steps"]) || any(w, &["do i need for", "do i need to beat", "do i need to defeat", "do we need for"]);
        if plan && !has(w, &["what"]) || any(w, &["do i need for", "do i need to beat", "do i need to defeat", "do we need for", "make a plan"]) {
            if let Some(b) = foes.first().copied().or(if any(w, &["make a plan", "a plan", "plan ahead", "checklist"]) { self.next_boss() } else { None }) {
                return Some(self.plan_for(b));
            }
        }
        if has(w, &["where", "what", "who", "which", "good", "best"]) && has(w, &["train", "farm", "grind", "hunt", "training", "farming", "grinding", "hunting"]) || any(w, &["what should i fight", "what should we fight", "who should i fight", "what can i fight", "something to fight", "find me a fight"]) {
            return Some(self.training());
        }
        if (has(w, &["set", "loadout", "kit"]) && has(w, &["spell", "spells", "magic"]) && !has(w, &["how"])) || any(w, &["fill my slots", "fill my spell slots", "fill the slots", "fill my empty slots", "fill all my slots", "four spells", "all my spells", "loadout"]) && has(w, &["make", "create", "build", "fill", "give", "craft"]) {
            return Some(self.loadout(w));
        }
        None
    }

    fn compare(&mut self, a: Breed, b: Breed) -> Reply {
        let power = |b: Breed| {
            let i = b.info();
            i.hp * i.atk * (1.0 + i.def * 0.02) * (1.0 + 0.1 * boss_level(b) as f32)
        };
        let (x, y) = (a.info(), b.info());
        let short = |n: &str| n.trim_start_matches("The ").to_string();
        let (hard, soft, hb) = if power(a) >= power(b) { (x, y, a) } else { (y, x, b) };
        let mut t = vec![format!("The {} is the harder one: about {} against {} health, and {} against {} in the blow.", short(hard.name), hard.hp.round(), soft.hp.round(), hard.atk.round(), soft.atk.round())];
        t.push(if (x.run - y.run).abs() < 0.3 { "They're about equally fast.".into() } else { format!("The {} is the faster one.", short(if x.run > y.run { x.name } else { y.name })) });
        match (self.weakness(a), self.weakness(b)) {
            (Some(p), Some(q)) if p == q => t.push(format!("Both dislike {}, which saves us a slot.", p.name())),
            (Some(p), Some(q)) => t.push(format!("Bring {} for the {}, and {} for the {}.", p.name(), short(x.name), q.name(), short(y.name))),
            _ => {}
        }
        let want = boss_level(hb);
        t.push(if self.sheet.lvl >= want { "You can take either.".into() } else { format!("I'd start with the {}. You're level {}, and the other one's more of a level {want} evening.", short(soft.name), self.sheet.lvl) });
        self.aldovic.mind.topic = Some(Topic::Foe(hb));
        Reply { text: t.join(" "), chips: vec![("Read", format!("bestiary/{}.md", a.key())), ("Read", format!("bestiary/{}.md", b.key())), ("Compare", "health, blows, speed".into())], ..Default::default() }
    }

    fn compare_spells(&mut self, w: &[String]) -> Reply {
        let own: Vec<(usize, Spell)> = (0..4).filter_map(|k| self.sheet.spells[k].clone().map(|s| (k + 1, s))).collect();
        if own.is_empty() {
            return self.plain("There's nothing to compare yet. Describe one to me, and we've got a winner by default.", "Read", "spells/ (empty)");
        }
        let top = |f: &dyn Fn(&Spell) -> f32| own.iter().max_by(|a, b| f(&a.1).total_cmp(&f(&b.1))).map(|(k, s)| format!("{} on key {k}", s.name)).unwrap();
        let hard = top(&|s| if matches!(s.form, Form::Mend | Form::Ward) { 0.0 } else { s.force() });
        let cheap = top(&|s| -s.cost());
        let quick = top(&|s| -s.cooldown());
        let t = if has(w, &["cheapest"]) {
            format!("The cheapest is {cheap}.")
        } else if has(w, &["fastest"]) {
            format!("The quickest to come back is {quick}.")
        } else {
            format!("Hits hardest: {hard}. Costs least: {cheap}. Back soonest: {quick}.{}", if own.len() < 4 { " And there's room for more." } else { "" })
        };
        self.plain(&t, "Compare", "spells/*")
    }

    /// Everything between us and beating somebody, in order.
    fn plan_for(&mut self, b: Breed) -> Reply {
        let i = b.info();
        let s = &self.sheet;
        let mut v: Vec<String> = vec![];
        let want = boss_level(b);
        if s.lvl < want {
            v.push(format!("Get to level {want}, you're {}", s.lvl));
        }
        if s.points > 0 {
            v.push(format!("spend the {} points you've got lying about", s.points));
        }
        if let Some(e) = self.weakness(b) {
            match s.spells.iter().flatten().find(|x| x.elem == e && !matches!(x.form, Form::Mend | Form::Ward | Form::Step)) {
                Some(x) => v.push(format!("keep {} ready, it can't stand {}", x.name, e.name())),
                None => v.push(format!("let me make you something with {}, it can't stand that", e.name())),
            }
        } else if !i.boss {
            v.push("let me watch one or two, so that I find out what it can't stand".into());
        }
        if !s.spells.iter().flatten().any(|x| x.form == Form::Mend) && s.spells.iter().any(|x| x.is_none()) {
            v.push("put a healing spell on a free key".into());
        }
        if s.item(Item::Potion) < 3 && self.story.beat > Beat::Guild {
            v.push(format!("carry three red draughts, you've got {}", extra::count(s.item(Item::Potion))));
        }
        if s.plus < 5 && s.item(Item::Ore) >= 2 {
            v.push("take that ore to Dagna".into());
        }
        if self.story.binding && !s.echoes.is_empty() {
            v.push("have the Echoes out before it sees us".into());
        }
        v.push(match b {
            Breed::King => "and when he lets the night in, stand behind me",
            Breed::Golem => "and when it staggers, go for the heart",
            Breed::Alpha | Breed::Nocturne => "and parry the bites, dodge the leaps",
            Breed::Captain | Breed::Guard => "and parry the first cut, so the others never happen",
            _ => "and dodge late, hit while it's catching its breath",
        }.into());
        let n = v.len();
        let list: Vec<String> = v.iter().enumerate().map(|(k, x)| format!("{}. {}.", k + 1, cap(x.trim_start_matches(if k + 1 == n && k == 0 { "and " } else { "\u{0}" })))).collect();
        self.aldovic.mind.topic = Some(Topic::Foe(b));
        let name = i.name.trim_start_matches("The ").to_string();
        Reply { text: format!("The plan for the {name}. {} Say \"get me ready\", and I'll do my half of it.", list.join(" ")), chips: vec![("Read", format!("bestiary/{}.md", b.key())), ("Read", "hero.status".into()), ("Plan", format!("{n} steps"))], ..Default::default() }
    }

    /// Does whatever Aldovic can do alone: points, spells, wounds, the way.
    fn make_ready(&mut self, b: Option<Breed>) -> Reply {
        let b = b.or(self.next_boss());
        let mut done: Vec<String> = vec![];
        let mut chips: Vec<(&'static str, String)> = vec![("Read", "hero.status".into())];
        if self.sheet.points > 0 {
            let plan = self.plan_points();
            let mut n = [0u32; 5];
            for k in plan {
                if self.spend(k) {
                    n[k] += 1;
                }
            }
            let list: Vec<String> = (0..5).filter(|k| n[*k] > 0).map(|k| format!("{} into {}", n[k], STATS[k].1.to_lowercase())).collect();
            if !list.is_empty() {
                done.push(format!("Points: {}", join_and(&list)));
                chips.push(("Write", "hero.status".into()));
            }
        }
        let wish = b.and_then(|b| self.weakness(b));
        let made = self.fill_slots(wish, false);
        if !made.is_empty() {
            chips.extend(made.iter().map(|m| ("Write", format!("spells/{}", m.to_lowercase().replace(' ', "_").replace('\'', "")))));
            done.push(format!("New spells: {}", join_and(&made)));
        }
        let hp = self.hero.hp / self.sheet.max_hp();
        if hp < 0.6 && self.hero.assist <= 0.0 {
            self.assist();
            done.push("Your wounds are closed, mostly".into());
            chips.push(("Mend", "hero".into()));
        }
        if self.sheet.item(Item::Potion) < 3 && self.story.beat > Beat::Guild {
            done.push(format!("What I can't do is drinks: you've got {}, and Sylwen makes more", extra::count(self.sheet.item(Item::Potion))));
        }
        if self.objective().2.is_some() && !self.danger() {
            self.guide();
            done.push("And I've lit the way".into());
            chips.push(("Pathfind", "next quest".into()));
        }
        self.save();
        let head = if done.is_empty() { "I went through everything twice, and you're as ready as I can make you.".to_string() } else { format!("Done. {}.", done.join(". ")) };
        let tail = b.map_or(String::new(), |b| {
            let (n, want) = (b.info().name.trim_start_matches("The ").to_string(), boss_level(b));
            if self.sheet.lvl >= want { format!(" The {n} should be nervous.") } else { format!(" For the {n} I'd still like us to be level {want}.") }
        });
        Reply { text: head + &tail, chips, ..Default::default() }
    }

    /// Something for every empty slot, or for all of them. Returns the names.
    fn fill_slots(&mut self, elem: Option<Elem>, all: bool) -> Vec<String> {
        let mut made = vec![];
        let have = |g: &Game, f: Form| !all && g.sheet.spells.iter().flatten().any(|s| s.form == f);
        let e = elem.map_or("fire", |e| e.name());
        let mut wishes = vec![];
        if all || !self.sheet.spells.iter().flatten().any(|s| Some(s.elem) == elem && !matches!(s.form, Form::Mend | Form::Ward | Form::Step)) {
            wishes.push(format!("three {e} bolts that home in"));
        }
        if !have(self, Form::Mend) {
            wishes.push("a healing light".to_string());
        }
        if !have(self, Form::Ward) {
            wishes.push(format!("a shield of {}", if all { e } else { "ice" }));
        }
        wishes.extend([format!("a ring of {e} around me"), format!("a rain of {e}"), "a lance of light, fast".to_string(), "lightning that jumps between enemies".to_string()]);
        let mut wishes = wishes.into_iter();
        for k in 0..4 {
            if self.sheet.spells[k].is_some() && !all {
                continue;
            }
            for wish in wishes.by_ref() {
                let Some((s, _)) = spell::read(&wish, self.sheet.lvl) else { continue };
                if made.contains(&s.name) || (!all && self.sheet.spells.iter().flatten().any(|x| x.name == s.name)) {
                    continue;
                }
                made.push(s.name.clone());
                self.learn(k, s.clone());
                self.aldovic.mind.draft = Some((s, Some(k)));
                self.aldovic.mind.draft_turn = self.aldovic.mind.turns;
                break;
            }
        }
        made
    }
    fn loadout(&mut self, w: &[String]) -> Reply {
        let line = w.join(" ");
        let elem = ELEMS.into_iter().find(|_| spell::elements(&line) > 0).and_then(|_| spell::read(&format!("a bolt of {line}"), self.sheet.lvl)).filter(|x| !x.1.guessed_elem).map(|x| x.0.elem);
        let all = has(w, &["replace", "all", "new", "whole", "complete", "full", "four"]);
        let made = self.fill_slots(elem, all);
        if made.is_empty() {
            return self.plain("All four slots are taken, and I don't throw things out without being told. Say \"make me a whole new set of spells\", with an element if you like, and I'll start over.", "Read", "spells/*");
        }
        self.save();
        let chips = made.iter().map(|m| ("Write", format!("spells/{}", m.to_lowercase().replace(' ', "_").replace('\'', "")))).collect();
        Reply { text: format!("Done: {}. {} Any of them can still be bigger, cheaper or a different colour. Just say which.", join_and(&made), if made.len() > 2 { "A set that goes together, like cutlery." } else { "That fills the gaps." }), chips, ..Default::default() }
    }

    /// Where fighting pays best for somebody of our size.
    fn training(&mut self) -> Reply {
        let (p, lvl, deep) = (self.hero.pos, self.sheet.lvl, in_crypt(self.hero.pos));
        let night = self.night() > 0.5;
        let best = self
            .nests
            .iter()
            .filter(|n| n.on && in_crypt(n.pos) == deep && n.lvl <= lvl + 1 && (night || !n.night) && !n.breed.info().boss)
            .map(|n| {
                let i = n.breed.info();
                (i.xp as f32 * n.n as f32 * (1.0 + 0.1 * n.lvl as f32) / (60.0 + flat(n.pos - p).length()), n.breed, n.pos, n.lvl, n.n)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, b, at, l, n)) = best else {
            return self.plain("Nothing about our size is out just now. They come back after a while, so we could look for chests, or sit down. I'm in favour of sitting down.", "Search", "nests (none)");
        };
        let far = self.lead_to(at);
        self.aldovic.mind.topic = Some(Topic::Foe(b));
        let i = b.info();
        let weak = self.weakness(b).map_or(String::new(), |e| format!(" Bring {}.", e.name()));
        let t = format!("{}, level {l}, {} of them, {} {} of here. That's the best trade of effort for experience I can find for a level {lvl}, and I've lit the way.{weak}", i.name, extra::count(n as u32), metres(far.max(flat(at - p).length())), compass(flat(at - p)));
        Reply { text: t, chips: vec![("Search", "nests".into()), ("Compare", "experience per minute".into()), ("Pathfind", metres(far))], ..Default::default() }
    }

    // ------------------------------------------------------------ Sums and words

    fn reckon(&mut self, text: &str, w: &[String]) -> Option<Reply> {
        let low = text.to_lowercase();
        let nums: Vec<f64> = low.split(|c: char| !(c.is_ascii_digit() || c == '.')).filter_map(|x| x.trim_matches('.').parse().ok()).collect();
        let show = |x: f64| {
            let r = (x * 100.0).round() / 100.0;
            if r.fract() == 0.0 { format!("{r:.0}") } else { format!("{r}") }
        };
        if (low.contains('%') || has(w, &["percent"])) && nums.len() == 2 && has(w, &["of", "off"]) {
            let part = nums[0] / 100.0 * nums[1];
            let r = if has(w, &["off"]) { nums[1] - part } else { part };
            return Some(self.plain(&format!("{}. I did it on my fingers. I don't have any fingers.", show(r)), "Calculate", &format!("{} % of {}", show(nums[0]), show(nums[1]))));
        }
        if nums.len() == 1 && has(w, &["in", "to", "into"]) && w.len() < 10 {
            const UNITS: [(&[&str], &[&str], f64, f64); 10] = [
                (&["km", "kilometers", "kilometres"], &["miles", "mile"], 0.621_371, 0.0),
                (&["miles", "mile"], &["km", "kilometers", "kilometres"], 1.609_344, 0.0),
                (&["kg", "kilos", "kilograms"], &["pounds", "lbs", "lb"], 2.204_623, 0.0),
                (&["pounds", "lbs", "lb"], &["kg", "kilos", "kilograms"], 0.453_592, 0.0),
                (&["feet", "foot", "ft"], &["meters", "metres", "m"], 0.3048, 0.0),
                (&["meters", "metres", "m"], &["feet", "foot", "ft"], 3.280_84, 0.0),
                (&["inches", "inch"], &["cm", "centimeters", "centimetres"], 2.54, 0.0),
                (&["cm", "centimeters", "centimetres"], &["inches", "inch"], 0.393_701, 0.0),
                (&["celsius", "c"], &["fahrenheit", "f"], 1.8, 32.0),
                (&["fahrenheit", "f"], &["celsius", "c"], 1.0 / 1.8, -32.0 / 1.8),
            ];
            let to = w.iter().rposition(|x| ["in", "to", "into"].contains(&x.as_str()))?;
            // "5km" is one word.
            let head: Vec<String> = w[..to].iter().map(|x| x.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.').to_string()).collect();
            if let Some(u) = UNITS.iter().find(|u| has(&head, u.0) && has(&w[to..], u.1)) {
                return Some(self.plain(&format!("{} {}. Here we mostly measure in \"a bit further than you'd like\".", show(nums[0] * u.2 + u.3), u.1[0]), "Calculate", "units"));
            }
        }
        if has(w, &["backwards", "reverse", "backward"]) {
            let x = after(text, &["reverse the word ", "reverse ", "spell the word ", "spell ", "write ", "say ", "what is "])?;
            let x = x.to_lowercase().replace(" backwards", "").replace(" backward", "").replace("reversed", "");
            let x = x.trim().trim_matches('"');
            if !x.is_empty() && x.chars().count() < 40 {
                let r: String = x.chars().rev().collect();
                return Some(self.plain(&format!("\"{r}\". {}", if r == x { "The same thing. I love it when that happens." } else { "Said aloud, that opens at least one door I know of." }), "Reverse", x));
            }
        }
        None
    }

    fn compose(&mut self, text: &str, w: &[String]) -> Option<Reply> {
        let about = || after(text, &[" about a ", " about an ", " about the ", " about ", " for the ", " for a ", " for my "]).map(|t| t.chars().take(30).collect::<String>().to_lowercase()).map(|t| if ["me", "myself", "us"].contains(&t.as_str()) { "{name}".to_string() } else if t == "you" || t == "yourself" { "a small flame".into() } else { mirror(&t) });
        if has(w, &["poem", "verse", "rhyme", "limerick"]) {
            let t = about()?;
            let p = self.vary("poem", &[
                "I thought of {x} at half past nine, / and wondered if it thought of mine. / It didn't. That's all right, you see: / there's room for {x}, and you, and me.",
                "They say of {x}, and it is true, / that nobody knows what to do. / I've written down the thing I'd try: / be kind, bring soup, and don't ask why.",
                "The night was long, the road was wet, / and {x} was not over yet. / But someone held a light up high. / (It's me. I am the light. Hi. Hi.)",
                "If I had hands, I'd build a shelf / for {x}, right beside myself. / I'd dust it once a week with care, / and tell the slimes it isn't there.",
            ]);
            return Some(self.plain(&p.replace("{x}", &t).replace(" / ", " "), "Compose", &format!("poem: {t}")));
        }
        if has(w, &["story", "tale"]) && has(w, &["about"]) && find_topic(w, &vec![true; w.len()]).is_none() {
            let t = about()?;
            let p = self.vary("tale", &[
                "Once there was {x}, and nobody in the valley knew what to make of it. So they held a meeting. The meeting went on until it was dark, and then somebody had the idea of asking. It turned out that all it had ever wanted was to be asked.",
                "A traveller came to the inn and paid with a story about {x}. Bram said it was worth a bowl of soup. The slime in the cellar said nothing, but the next morning the bowl was clean, and there were two spoons.",
                "They say that far in the north, {x} waited at a bridge for a hundred years. Everybody who came by was afraid of it, until a child asked what it was waiting for. \"Company\", it said. There's a bench there now.",
            ]);
            return Some(self.plain(&p.replace("{x}", &if t == "{name}" { t } else { {
                let first = t.split(' ').next().unwrap_or("");
                let given = ["a", "an", "the", "my", "your", "our", "two", "three"].contains(&first);
                let one = !t.ends_with('s') && has(w, &["a", "an"]);
                if given || !one { t } else { format!("{} {t}", if t.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" }) }
            } }), "Compose", "a story"));
        }
        if any(w, &["compliment me", "a compliment", "say something nice", "encourage me", "motivate me", "motivation", "pep talk"]) {
            let k: u32 = self.sheet.kills.iter().sum();
            let own = if k > 30 { format!("You've got past {k} things that wanted to eat you, and you still say please.") } else { "You signed for a parcel in the rain, and you were polite about it. Everything since then has been a bonus.".to_string() };
            let t = self.vary("kind", &[&own, "You get up. Every time. I've been counting, and it's the best number I've got.", "You talk to a flame as though it were somebody. That says a good deal more about you than about the flame.", "If I had to pick again, off that same shelf, I'd wave harder."]);
            return Some(self.plain(&t, "Think", "about you"));
        }
        if has(w, &["name", "names"]) && has(w, &["suggest", "ideas", "idea", "invent", "need"]) || any(w, &["a name for", "names for"]) {
            const A: [&str; 10] = ["Ember", "Quiet", "Gerald's", "Second", "Moon", "Lantern", "Thistle", "Old", "Winter", "Honest"];
            const B: [&str; 10] = ["Answer", "Wake", "Teeth", "Promise", "Thorn", "Morning", "Argument", "Lullaby", "Star", "Apology"];
            let mut v: Vec<String> = vec![];
            while v.len() < 4 {
                let n = format!("{} {}", self.rng.pick(&A), self.rng.pick(&B));
                if !v.contains(&n) {
                    v.push(n);
                }
            }
            return Some(self.plain(&format!("How about {}, {}, {} or {}? If it's for a spell, say \"call it\", and the one you like.", v[0], v[1], v[2], v[3]), "Think", "names"));
        }
        // "Tea or coffee?", "should I go left or right?"
        if let Some(i) = w.iter().position(|x| x == "or").filter(|i| *i > 0 && *i + 1 < w.len()) {
            let clear = has(&w[..1], &["should", "which", "what", "choose", "pick", "is"]) || w.len() < 6 || text.trim().ends_with('?');
            let known = [Id::Next, Id::Mm, Id::Yes, Id::No, Id::Hungry, Id::Favourite];
            let (mut id, topic) = sense(text, &self.scene());
            // "Or" is not iron ore with a letter missing.
            if topic == Some(Topic::Thing(Item::Ore)) && !w.contains(&"ore".to_string()) {
                id = None;
            }
            if clear && w.len() < 16 && !w.contains(&"not".to_string()) && id.is_none_or(|i| known.contains(&i)) {
                let skip = ["should", "i", "we", "go", "with", "which", "is", "better", "what", "do", "you", "prefer", "like", "choose", "pick", "between", "the", "a", "take", "to", "would", "rather"];
                let from = w[..i].iter().rposition(|x| skip.contains(&x.as_str())).map_or(0, |k| k + 1).min(i - 1);
                let (a, b) = (w[from..i].join(" "), w[i + 1..].join(" "));
                let (one, two) = if self.rng.chance(0.5) { (a, b) } else { (b, a) };
                let t = self.vary("either", &["{a}. You can always do {b} tomorrow, and then you'll have an opinion.", "{a}. I weighed it up, and {b} blinked first.", "If you hoped I'd say {b}, do that. That's how you find out. Otherwise: {a}."]);
                return Some(self.plain(&cap(&t.replace("{a}", &one).replace("{b}", &two)), "Decide", &format!("{one} > {two}")));
            }
        }
        None
    }

    // ------------------------------------------------------------ Games

    fn begin_game(&mut self, w: &[String]) -> Option<Reply> {
        if any(w, &["guess the number", "number game", "guess a number", "guessing game"]) {
            self.aldovic.mind.wits.play = Some(Play::Guess { n: self.rng.below(100) as i64 + 1, tries: 0 });
            return Some(self.plain("I'm thinking of a number from one to a hundred. I'll say higher or lower. No reading my mind, it's rude.", "Think", "of a number"));
        }
        if any(w, &["quiz me", "quiz", "a quiz", "trivia game", "test me", "ask me a question", "ask me something"]) {
            let at = self.rng.below(QUIZ.len());
            self.aldovic.mind.wits.play = Some(Play::Quiz { at, asked: 1, right: 0 });
            return Some(self.plain(&format!("Five questions about our valley. The first: {}", QUIZ[at].0), "Open", "quiz.md"));
        }
        if any(w, &["hangman", "word game", "guess the word", "guess a word"]) {
            let word = *self.rng.pick(&WORDS);
            self.aldovic.mind.wits.play = Some(Play::Word { word, tried: vec![], left: 7 });
            return Some(self.plain(&format!("A word with {} letters: {} Give me a letter, or the whole word. You've got seven mistakes. I'd never use them all.", extra::count(word.len() as u32), "_ ".repeat(word.len()).trim_end()), "Think", "of a word"));
        }
        if any(w, &["play a game", "play something", "play with me", "a game", "let us play", "lets play", "want to play", "games"]) {
            return Some(self.plain("I'd love to. I know \"guess the number\", \"guess the word\", a quiz about the valley, riddles, dice, and rock, paper, scissors. Say which.", "List", "games/"));
        }
        None
    }

    fn playing(&mut self, text: &str, w: &[String]) -> Option<Reply> {
        let mut play = self.aldovic.mind.wits.play.take()?;
        if has(w, &["stop", "quit", "enough", "cancel", "end"]) && w.len() < 5 || any(w, &["i give up", "give up"]) {
            let t = match play {
                Play::Guess { n, .. } => format!("It was {n}. It was very proud of being {n}."),
                Play::Quiz { asked, right, .. } => format!("All right. {} out of {}, and no marks lost for leaving.", right, asked - 1),
                Play::Word { word, .. } => format!("It was \"{word}\". It'll wait for you."),
            };
            return Some(self.plain(&t, "Close", "game"));
        }
        // Whoever asks something else in the middle of it gets an answer, and the game waits.
        let id = sense(text, &self.scene()).0;
        let other = self.danger() || matches!(id, Some(Id::Crisis | Id::Heal | Id::Help | Id::Find | Id::Next | Id::Beat | Id::Craft | Id::Map | Id::Menu | Id::Status | Id::Settings));
        let r = match &mut play {
            Play::Guess { n, tries } => {
                let Some(g) = w.iter().find_map(|x| number(x)) else {
                    self.aldovic.mind.wits.play = Some(play);
                    return None;
                };
                *tries += 1;
                if g == *n {
                    let t = format!("{n}! That's it, in {} {}. {}", extra::count(*tries), if *tries == 1 { "try" } else { "tries" }, if *tries < 6 { "Are you sure you're not the cheat skill?" } else { "Slow and steady, like a golem." });
                    self.fx.ui("ding");
                    return Some(self.plain(&t, "Check", "right"));
                }
                let t = if g < *n { "Higher." } else { "Lower." };
                let near = if (g - *n).abs() < 4 { " You're close enough to smell it." } else { "" };
                self.plain(&format!("{t}{near}"), "Check", &format!("try {tries}"))
            }
            Play::Word { word, tried, left } => {
                let said = w.join("");
                let letter = (said.chars().count() == 1).then(|| said.chars().next().unwrap());
                if letter.is_none() && (w.len() > 1 || other) {
                    self.aldovic.mind.wits.play = Some(play);
                    return None;
                }
                let hit = letter.map_or(said == *word, |c| word.contains(c));
                if let Some(c) = letter.filter(|c| !tried.contains(c)) {
                    tried.push(c);
                }
                if !hit {
                    *left -= 1;
                }
                let shown: Vec<String> = word.chars().map(|c| if tried.contains(&c) { c.to_string() } else { "_".into() }).collect();
                if said == *word || !shown.contains(&"_".to_string()) {
                    self.fx.ui("ding");
                    return Some(self.plain(&format!("\"{}\"! That's the one. I'd have been insufferable if I'd won.", cap(word)), "Check", "right"));
                }
                if *left == 0 {
                    return Some(self.plain(&format!("That was the last one. It was \"{word}\". Another round?"), "Check", "out of tries"));
                }
                let t = format!("{} {}  You've got {} left.", if hit { "Yes." } else { "No, sorry." }, shown.join(" "), extra::count(*left));
                self.plain(&t, "Check", &said)
            }
            Play::Quiz { at, asked, right } => {
                let (_, good, why) = QUIZ[*at];
                let ok = good.iter().any(|g| heard(w, &vec![false; w.len()], &norm(g).join(" ")) > 0.8);
                if !ok && other {
                    self.aldovic.mind.wits.play = Some(play);
                    return None;
                }
                *right += ok as u32;
                self.fx.ui(if ok { "ding" } else { "deny" });
                let head = format!("{} {why}", if ok { "Right!" } else { "Not quite." });
                if *asked >= 5 {
                    let n = *right;
                    let end = ["None out of five. That takes a kind of talent.", "One out of five. A start is a start.", "Two out of five. The valley forgives you.", "Three out of five. More than half, which is how kings are made.", "Four out of five! Maren would hire you.", "Five out of five! I've nothing left to teach you. That's worrying."][n as usize];
                    return Some(self.plain(&format!("{head} {end}"), "Grade", &format!("{n} / 5")));
                }
                *asked += 1;
                *at = (*at + 5) % QUIZ.len();
                let (n, r) = (*asked, *right);
                self.plain(&format!("{head} Number {}: {}", extra::count(n as u32), QUIZ[*at].0), "Grade", &format!("{r} / {}", n - 1))
            }
        };
        self.aldovic.mind.wits.play = Some(play);
        Some(r)
    }

    // ------------------------------------------------------------ What else one could say

    /// The nearest things that would have been understood.
    pub(super) fn guesses(&self, text: &str) -> Vec<String> {
        let small = |w: &str| ["the", "a", "an", "me", "my", "i", "to", "is", "do", "you", "it", "of", "what", "how", "can", "in", "and", "for", "please", "with", "are", "this", "that"].contains(&w);
        let w: Vec<String> = norm(text).into_iter().filter(|x| !small(x)).map(|x| stem(&x)).collect();
        let mut v: Vec<(f32, String)> = vec![];
        for line in self.options().into_iter().flat_map(|g| g.1) {
            let l: Vec<String> = norm(&line).into_iter().filter(|x| !small(x)).map(|x| stem(&x)).collect();
            let n: f32 = w.iter().map(|x| l.iter().map(|y| alike(x, y)).fold(0.0, f32::max)).filter(|q| *q > 0.8).sum();
            if n > 0.0 && !v.iter().any(|x| x.1 == line) {
                v.push((n / (l.len() as f32).sqrt(), line));
            }
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().take(3).map(|x| x.1).collect()
    }

    /// What one might say next, after this.
    pub(super) fn next_words(&self, id: Option<Id>, topic: Option<Topic>) -> Vec<String> {
        let line = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        if let Some(p) = &self.aldovic.mind.wits.play {
            return match p {
                Play::Guess { .. } => line(&["50", "25", "75", "I give up"]),
                Play::Quiz { .. } => line(&["I don't know", "Stop the quiz"]),
                Play::Word { .. } => line(&["e", "a", "r", "I give up"]),
            };
        }
        match (id, topic) {
            (Some(Id::Craft | Id::Refine | Id::Surprise | Id::Explosion), _) if self.aldovic.mind.draft.is_some() => line(&["Make it bigger", "Make it cheaper", "Two more", "Make it ice instead"]),
            (Some(Id::Joke), _) => line(&["Another one", "Tell me a story"]),
            (Some(Id::Riddle), _) => line(&["What's the answer?", "Another one"]),
            (_, Some(Topic::Foe(b))) => {
                let n = b.info().name.trim_start_matches("The ");
                let mut v = vec![format!("How do I beat the {n}?"), format!("Make a plan for the {n}"), format!("What does the {n} drop?")];
                if let Some(e) = self.weakness(b).filter(|e| !self.sheet.spells.iter().flatten().any(|s| s.elem == *e)) {
                    v.insert(1, format!("Make me a bolt of {}", e.name()));
                }
                v
            }
            (_, Some(Topic::Person(i))) if i < 11 => {
                let n = PEOPLE[i].words[0];
                vec![format!("Take me to {}", cap(n)), format!("Tell me more about {}", cap(n))]
            }
            (_, Some(Topic::Place(i))) => vec![format!("Take me to {}", PLACES[i].name), "Is it dangerous here?".into()],
            _ => vec![],
        }
    }

    /// Everything worth asking, sorted: what the window shows behind its tabs.
    pub(in crate::game) fn options(&self) -> Vec<(&'static str, Vec<String>)> {
        let own = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<String>>();
        let beat = self.story.beat;
        let mut now = self.hints();
        now.extend(own(&["Get me ready", "Is it dangerous here?", "How am I doing?", "Recap the story so far", "Where should I train?", "What should I buy?"]));
        if let Some(b) = self.next_boss().filter(|_| beat >= Beat::Guild) {
            now.push(format!("Make a plan for the {}", b.info().name.trim_start_matches("The ")));
        }
        let mut act = own(&["Heal me", "Protect me", "Show me the way", "Scan the area", "Open the map", "Open the System", "Save the game", "Think harder", "Heal me and show me the way", "Get me ready, then tell me the plan"]);
        if self.sheet.points > 0 {
            act.push("Spend my points for me: you decide".into());
        }
        if self.story.binding && !self.sheet.echoes.is_empty() {
            act.extend(own(&["Call the Echoes", "Send the Echoes home"]));
        }
        act.push("Send me a parcel".into());
        let mut magic = own(&["Fill my empty slots", "Make me a whole set of fire spells", "Make me a whole set of ice spells", "Three ice spears", "Fire bolts that home in", "A healing light", "A shield of stone", "Lightning that jumps between enemies", "A rain of stars", "Shadow orbs that circle me", "A step through the wind", "Set my sword on fire", "A huge slow ball of water", "Surprise me with a spell", "Compare my spells", "My spells"]);
        for s in self.sheet.spells.iter().flatten() {
            magic.push(format!("What does {} do?", s.name));
        }
        // Only what we have met, or what everybody talks about.
        let mut foes = vec![];
        let met: Vec<Breed> = BREEDS.iter().copied().filter(|b| self.sheet.kills[*b as usize] > 0 || self.sheet.known[*b as usize] > 0.0).collect();
        let mut names: Vec<Breed> = [Breed::Slime, Breed::Wolf, Breed::Cutter].into_iter().chain(self.next_boss()).chain(met).collect();
        let mut seen = vec![];
        names.retain(|b| !seen.contains(b) && { seen.push(*b); true });
        for b in &names {
            foes.push(format!("How do I beat the {}?", b.info().name.trim_start_matches("The ")));
        }
        foes.extend(own(&["What is this?", "Slime or wolf: which is stronger?", "What should I fight?", "How many have I killed?"]));
        for b in names.iter().take(6) {
            foes.push(format!("What does the {} drop?", b.info().name.trim_start_matches("The ")));
        }
        let mut folk: Vec<String> = PEOPLE.iter().take(11).map(|p| format!("Who is {}?", cap(p.words[0]))).collect();
        folk.extend(["Dagna", "Sylwen", "Maren", "Mikka", "Bram"].map(|n| format!("Take me to {n}")));
        folk.extend(own(&["Are there others like us?", "Who is the king?"]));
        let mut places: Vec<String> = [0, 2, 3, 4, 6, 7].into_iter().map(|i| format!("Tell me about {}", PLACES[i].name)).collect();
        places.extend(own(&["Where am I?", "Nearest waystone", "Any treasure nearby?", "Where do I find glowcaps?", "Where do I get iron ore?", "How many chests are left?", "What's in the north?", "What's in the west?", "Take me to the pier"]));
        let hero = own(&["What should I put my points into?", "How do I get stronger?", "How much damage do I do?", "What class am I?", "What rank am I?", "What does vitality do?", "Upgrade my sword", "What can I craft?", "Best trinket?", "Why did I die?", "Make it easier", "Make it harder"]);
        let mut orders: Vec<String> = ORDERS.iter().map(|o| if self.story.has(o.0) { format!("Stop: {}", o.1.to_lowercase().replace("i'm", "I'm")) } else { o.1.to_string() }).collect();
        orders.extend(own(&["What are your orders?", "Cancel all orders", "Remind me in ten minutes to stretch", "Set a timer for five minutes", "Remember that I owe Bram a soup", "What do you know about me?", "Talk less"]));
        let you = own(&["Who are you?", "What can you do?", "Why did you pick me?", "What are you thinking about?", "Are you real?", "What's your favourite place?", "Do you dream?", "Say something nice", "What's wrong with everyone here?", "How did I get here?"]);
        let fun = own(&["Play a game", "Guess the number", "Guess the word", "Quiz me", "Ask me a riddle", "Rock, paper, scissors", "Roll a d20", "Flip a coin", "Tell me a joke", "Tell me a story", "A haiku, please", "A poem about slimes", "A story about a teapot", "Sing me something", "Tell me something interesting", "Names for my sword", "Tea or coffee?"]);
        let help = own(&["How do I parry?", "How do I dodge?", "What does R do?", "What does F do?", "What does V do?", "What are curses?", "What is an Echo?", "What is resonance?", "How do I fast travel?", "Controls", "Open the settings"]);
        let mut all = vec![("Now", now), ("Do it", act), ("Magic", magic), ("Monsters", foes), ("People", folk), ("Places", places), ("Me", hero), ("Orders", orders), ("Fun", fun), ("You", you), ("Help", help)];
        for g in &mut all {
            let mut seen = HashSet::new();
            g.1.retain(|x| seen.insert(x.clone()));
        }
        all
    }
}
