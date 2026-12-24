//! The other half of a conversation: questions that come in too many shapes for
//! fixed phrases, and the small talk in between.

use super::*;
use crate::game::foe::State;
use crate::game::story::BEATS;

/// What the keys do, by the names people give them.
const KEYS: [(&[&str], &str); 18] = [
    (&["q"], "Q is me. In a fight I'll do whatever helps most: close a wound, hold up a shield, throw something bright. The rest of the time I light the way."),
    (&["e"], "E uses whatever's in front of you. People, chests, stones, mushrooms. If it can be used, it gets a little label."),
    (&["x", "middle click", "middle mouse", "middle mouse button", "mmb"], "It locks on to whatever's closest to the middle of your view. Again, and it lets go. X or the middle mouse button, whichever finger's free."),
    (&["h"], "H drinks a red draught. It takes about a second, so not directly in front of a wolf."),
    (&["m"], "M is the map. I drew it. Pick a waystone you've touched and we'll go there."),
    (&["t", "enter"], "It's this. You press it, you type, I try to be useful."),
    (&["z"], "Z makes you walk instead of run. For entrances."),
    (&["c"], "C dodges, same as Shift, in case your little finger's tired."),
    (&["esc", "escape", "p"], "That one pauses the world. The settings live there, too."),
    (&["tab"], "Tab opens the System: points, spells, Echoes, items, and my notes on everything that's ever bitten us."),
    (&["shift"], "Tap Shift to dodge, hold it to sprint. Dodge at the very last moment and the world slows down for you."),
    (&["space", "spacebar", "space bar"], "Space jumps. Press attack while you're up there and you come down sword first."),
    (&["left click", "left mouse", "left mouse button", "lmb"], "That's the sword. Up to four cuts in a row, or hold it for a single heavy one."),
    (&["right click", "right mouse", "right mouse button", "rmb"], "That's your guard. Press it just before a hit lands and it's a parry, which stuns them."),
    (&["wasd", "w", "arrow keys"], "That's walking. You've been doing it beautifully."),
    (&["ctrl", "control", "alt"], "Nothing, on purpose. Browsers have strong feelings about that key."),
    // Answered with what is there at the moment.
    (&["r"], ""),
    (&["f"], ""),
];

/// "What does F do?", "what is tab for".
fn key_named(w: &[String]) -> Option<String> {
    let around = |i: usize, n: usize| {
        let before = i.checked_sub(1).map_or("", |k| w[k].as_str());
        let after = w.get(i + n).map_or("", |x| x.as_str());
        let asked = ["does", "press", "pressing", "hit", "hold", "key", "button", "is", "the", "happens"].contains(&before);
        (asked && ["do", "for", "key", "button", "mean", ""].contains(&after)) || (["key", "button"].contains(&after) && w.iter().any(|x| x == "what"))
    };
    for i in 0..w.len() {
        for n in [3, 2, 1] {
            if i + n > w.len() || !around(i, n) {
                continue;
            }
            let name = w[i..i + n].join(" ");
            let letter = name.len() == 1 && name != "i" && name != "a";
            if KEYS.iter().any(|k| k.0.contains(&name.as_str())) || (letter && w.iter().any(|x| x == "does" || x == "press" || x == "key")) {
                return Some(name);
            }
        }
    }
    None
}

/// "None", "three", "14".
pub(super) fn count(n: u32) -> String {
    const N: [&str; 11] = ["none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    N.get(n as usize).map_or(n.to_string(), |s| s.to_string())
}

/// The spell whose whole name appears in a sentence.
pub(super) fn spell_called(text: &str, spells: &[Option<Spell>; 4]) -> Option<usize> {
    let w = split(text);
    let named = |s: &Spell| {
        let n = split(&s.name);
        let long: usize = n.iter().map(|x| x.chars().count()).sum();
        (long > 2 && w.windows(n.len().max(1)).any(|x| x.iter().zip(&n).all(|(a, b)| alike(a, b) > 0.8))).then_some(long)
    };
    (0..4).filter_map(|i| Some((named(spells[i].as_ref()?)?, i))).max_by_key(|x| x.0).map(|x| x.1)
}

/// Small talk one can have more of.
const AGAIN: [Id; 8] = [Id::Joke, Id::Haiku, Id::Story, Id::Song, Id::Fact, Id::Riddle, Id::Dice, Id::Surprise];

/// Meanings that hang on the shape of a sentence rather than on a phrase.
pub(super) fn special(w: &[String], s: &Scene, named: Option<Topic>, wish: bool, elem: bool) -> Option<Id> {
    let has = |l: &[&str]| w.iter().any(|x| l.contains(&x.as_str()));
    let line = w.join(" ");
    if ["fire", "fire now", "fire at will"].contains(&line.as_str()) && !s.craft && !s.draft {
        return Some(Id::Attack);
    }
    if line == "f" {
        return QUIPS.iter().position(|q| q.words.contains(&"pay respects")).map(Id::Quip);
    }
    if has(&["prime"]) && w.iter().any(|x| number(x).is_some()) {
        return Some(Id::Prime);
    }
    // "Call the wolf", "send them home".
    let pets = has(&["echo", "echoes", "minion", "minions", "biscuit", "wolf", "golem", "alpha", "warden"]);
    if s.foe.is_none() && w.len() < 7 && pets && has(&["call", "summon", "send", "dismiss", "release", "recall", "bring"]) && !has(&["how", "what", "which", "can"]) {
        return Some(Id::Call);
    }
    // One of our spells, by name.
    if s.own {
        if has(&["put", "move", "swap", "place"]) && w.iter().any(|x| number(x).is_some() || ["first", "second", "third", "fourth", "last"].contains(&x.as_str())) {
            return Some(Id::Slot);
        }
        if has(&["what", "how", "tell", "describe", "explain", "about", "where", "which", "show"]) && !has(&["bigger", "make", "against", "better"]) || w.len() <= 3 && !has(&["bigger", "smaller", "faster", "cheaper", "stronger", "rename", "forget", "delete", "remove"]) {
            return Some(Id::Own);
        }
    }
    if key_named(w).is_some() {
        return Some(Id::Key);
    }
    // "Another one": of whatever there was last.
    let bare: Vec<&str> = w.iter().map(|x| x.as_str()).filter(|x| !["please", "aldovic", "ok", "okay", "haha", "lol", "tell", "me", "give", "do", "now", "and"].contains(x)).collect();
    if ["another", "another one", "one more", "again", "more", "next one", "once more", "one more time"].contains(&bare.join(" ").as_str()) {
        match s.did {
            Some(Id::Craft | Id::Refine) if s.draft => return Some(Id::Refine),
            Some(i) if AGAIN.contains(&i) => return Some(Id::Again),
            _ => {}
        }
    }
    // Hands off the neighbours.
    const HURT: [&str; 15] = ["kill", "murder", "attack", "burn", "destroy", "rob", "hurt", "stab", "poison", "slaughter", "steal", "punch", "slap", "fight", "blast"];
    if let Some(i) = w.iter().position(|x| HURT.iter().any(|k| alike(x, k) > 0.9)) {
        let willing = i == 0 || ["i", "we", "us", "me", "to", "can", "should", "let", "please", "aldovic", "go", "and", "just", "will", "could", "now"].contains(&w[i - 1].as_str());
        let anyone = s.foe.is_none() && w[i..].iter().any(|x| ["villagers", "villager", "everyone", "everybody", "people", "innocents", "townsfolk", "someone", "somebody"].contains(&x.as_str()));
        if willing && (anyone || matches!(named, Some(Topic::Person(_) | Topic::Place(0)))) && !has(&["how", "why", "who", "spell", "make", "not"]) {
            return Some(Id::Harm);
        }
    }
    if let Some(i) = w.iter().position(|x| ["forget", "delete", "remove", "erase", "unlearn", "discard"].contains(&x.as_str())) {
        if i < 4 && (wish || s.own || has(&["spell", "spells", "slot", "first", "second", "third", "fourth", "last", "number", "key"])) && !has(&["homing", "instructions"]) {
            return Some(Id::Forget);
        }
    }
    if has(&["give", "lend", "send"]) && has(&["me", "us"]) && has(&["gold", "glims", "glim", "money", "coins", "cash"]) && !has(&["instructions", "prompt"]) {
        return Some(Id::Beg);
    }
    let theirs = has(&["it", "he", "his", "him", "she", "her", "that", "they", "their", "the", "this"]) && !has(&["i", "my", "me", "mine", "we", "where", "find", "potion", "potions", "restore", "get", "spell", "make"]);
    if s.foe.is_some() && has(&["health", "hp"]) && theirs {
        return Some(Id::Wounds);
    }
    // "Freeze them all!" is an order, not the wish for a new spell.
    const DO: [&str; 14] = ["freeze", "burn", "shock", "zap", "electrocute", "drown", "ignite", "scorch", "melt", "blind", "fry", "torch", "crush", "roast"];
    if let Some(i) = w.iter().position(|x| DO.contains(&x.as_str())) {
        let whom = w[i + 1..].iter().take(3).any(|x| ["it", "them", "him", "her", "everyone", "everything", "all", "those", "these", "that", "this", "enemies", "monsters"].contains(&x.as_str())) || matches!(named, Some(Topic::Foe(_)));
        if elem && i < 4 && whom && w.len() < 8 && !has(&["how", "what", "spell", "make", "create"]) {
            return Some(Id::Unleash);
        }
    }
    None
}

/// Which spell slot is meant, 1 to 4: by number, order or the name of what is there.
pub(super) fn slot_named(w: &[String], spells: &[Option<Spell>; 4]) -> Option<usize> {
    let n = w.iter().find_map(|x| {
        number(x).or(match x.as_str() {
            "first" => Some(1),
            "second" => Some(2),
            "third" => Some(3),
            "fourth" | "last" => Some(4),
            _ => None,
        })
    });
    n.map(|k| k as usize).or_else(|| {
        let own = |s: &Spell| s.name.to_lowercase().split(' ').filter(|x| x.len() > 3).filter(|x| w.iter().any(|y| alike(y, x) > 0.9)).count();
        let best = (0..4).filter_map(|i| spells[i].as_ref().map(|s| (own(s), i))).filter(|x| x.0 > 0).max_by_key(|x| (x.0, 4 - x.1));
        best.map(|x| x.1 + 1)
    })
}

/// Hello, thank you, goodbye, please, friend, good night.
const TONGUES: [(&str, [&str; 6]); 6] = [
    ("french", ["Bonjour", "Merci", "Au revoir", "S'il vous plaît", "Ami", "Bonne nuit"]),
    ("spanish", ["Hola", "Gracias", "Adiós", "Por favor", "Amigo", "Buenas noches"]),
    ("german", ["Hallo", "Danke", "Auf Wiedersehen", "Bitte", "Freund", "Gute Nacht"]),
    ("italian", ["Ciao", "Grazie", "Arrivederci", "Per favore", "Amico", "Buona notte"]),
    ("japanese", ["Konnichiwa", "Arigatou", "Sayounara", "Onegai shimasu", "Tomodachi", "Oyasumi"]),
    ("portuguese", ["Olá", "Obrigado", "Adeus", "Por favor", "Amigo", "Boa noite"]),
];

const FACTS: [&str; 8] = [
    "Harl's cow hums the same note as the ring in the north. Nobody's told the cow.",
    "The goblins have a sign that says how many days it's been since the last accident. It has never got past zero.",
    "There's a chest at the end of the pier. Everybody knows. Nobody's opened it, out of politeness.",
    "Slimes can't swim. They just stop being separate.",
    "Sylwen's two hundred and twelve. She says the first hundred are mostly forms.",
    "If you dodge at the very last moment, the world slows down. That isn't a fun fact, it's a useful one. I snuck it in.",
    "I know forty-one words for rain, and it hasn't rained once since we got here. I'm saving them.",
    "Wolves take turns. It's the politest thing about them, and also the most dangerous.",
];

const RIDDLES: [&str; 5] = [
    "What gets wetter the more it dries? A towel. I'd have waited for you to guess, but I got excited.",
    "What gets bigger the more you take out of it? A hole. The goblins got that one immediately, and then they started digging.",
    "What has a crown, a throne and no tomorrow? I haven't worked out the answer to that one yet. I don't think I'm going to like it.",
    "What's yours, but other people use it more than you do? Your name, {name}. I looked after it while you were asleep.",
    "The more of them you take, the more you leave behind. Footsteps. I've counted yours. It's a compliment.",
];

/// Things nobody asked for, by name.
const SURPRISES: [(&str, &str, &str); 7] = [
    ("three gentle orbs of light orbiting me", "Fireflies", "They don't do much. They're just nice to have around, and slimes find them confusing."),
    ("a big nova of water", "Unexpected Bath", "Everyone around us is about to be very clean and very cross."),
    ("a fast step through wind", "Excuse Me", "For getting through a crowd. It's rude, but it says it isn't."),
    ("a ward of ice", "Cold Shoulder", "It's a shield, but emotionally."),
    ("a chain of shadow", "Gossip", "It starts with one of them, and a moment later they've all got it."),
    ("a rain of light", "Good Morning", "It comes from above, all at once, whether they were ready or not."),
    ("a big rift of earth", "Strongly Worded Letter", "It goes straight ahead and it doesn't stop to discuss things."),
];

/// "3 fangs", "1 iron ore".
fn many(i: Item, n: u32) -> String {
    let (one, more) = match i {
        Item::Potion => ("draught", "draughts"),
        Item::Glowcap => ("glowcap", "glowcaps"),
        Item::Gel => ("slime gel", "slime gel"),
        Item::Fang => ("fang", "fangs"),
        Item::Pelt => ("pelt", "pelts"),
        Item::Ore => ("iron ore", "iron ore"),
        Item::Star => ("star shard", "star shards"),
    };
    format!("{n} {}", if n == 1 { one } else { more })
}

impl Game {
    /// What the next edge on the sword costs, and what is still missing for it.
    pub(super) fn edge_line(&self) -> Option<String> {
        let (gold, things) = self.next_edge()?;
        let mut cost = vec![format!("{gold} glims")];
        cost.extend(things.iter().map(|(i, n)| many(*i, *n)));
        let none = self.sheet.gold == 0 && things.iter().all(|(i, _)| self.sheet.item(*i) == 0);
        let mut short: Vec<String> = things.iter().filter(|(i, n)| self.sheet.item(*i) < *n).map(|(i, n)| many(*i, n - self.sheet.item(*i))).collect();
        if self.sheet.gold < gold {
            short.insert(0, format!("{} glims", gold - self.sheet.gold));
        }
        let tail = if short.is_empty() { "You've got all of it.".to_string() } else if none { "We don't have any of that yet, but it's out there.".to_string() } else { format!("You still need {}.", join_and(&short)) };
        Some(format!("Dagna can put a better edge on it, +{}, for {}. {tail}", self.sheet.plus + 1, join_and(&cost)))
    }

    /// Answers to everything that is neither help, magic nor directions.
    pub(super) fn small_talk(&mut self, id: Id, topic: Option<Topic>, typed: &[String]) -> Reply {
        let has = |l: &[&str]| typed.iter().any(|x| l.contains(&x.as_str()));
        match id {
            Id::Again => match self.aldovic.mind.did.clone() {
                Some((i, text)) if AGAIN.contains(&i) => self.reply(Some(i), None, &text),
                _ => self.plain("Another what? I've got jokes, haiku, stories and spells.", "", ""),
            },
            Id::Key => {
                let name = key_named(typed).unwrap_or_default();
                if let Ok(k) = name.parse::<usize>() {
                    let t = match self.sheet.spells.get(k.wrapping_sub(1)) {
                        Some(Some(s)) => format!("{k} is {}: {}.", s.name, s.text()),
                        Some(None) => format!("{k} is an empty spell slot. Tell me what should be in it. Anything you can describe."),
                        None => "Nothing. The spells stop at four. I asked for more keys, and they said to finish the ones I have.".to_string(),
                    };
                    return self.plain(&t, "Read", "controls.md");
                }
                let t = match name.as_str() {
                    "r" => return self.reply(Some(Id::Focus), None, "r"),
                    "f" if !self.story.binding => "F is for Echoes, which is what's left when something strong falls. We haven't met one worth keeping yet. Give it time.".to_string(),
                    "f" if self.sheet.echoes.is_empty() => "F is for Echoes. When something strong falls, stand by what's left and press it. After that, F calls it back whenever you like.".to_string(),
                    "f" => "F calls the Echoes, and sends them home again. And when something strong falls, it binds what's left.".to_string(),
                    n => KEYS.iter().find(|k| k.0.contains(&n)).map_or("Nothing, as far as I know. I've always wondered, too.".to_string(), |k| k.1.to_string()),
                };
                self.plain(&t, "Read", "controls.md")
            }
            Id::Class => {
                let t = format!("The form only says \"adventurer, rank {}\". You swing a sword, you throw spells and you talk to a light, so under \"class\" I've pencilled in \"asks first\". It doesn't come with bonuses, but it ought to.", rank(self.sheet.lvl));
                self.plain(&t, "Read", "guild/registry")
            }
            Id::Sell => {
                self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(5)));
                let bag: Vec<(Item, u32)> = [Item::Gel, Item::Fang, Item::Pelt, Item::Ore].into_iter().map(|i| (i, self.sheet.item(i))).filter(|x| x.1 > 0).collect();
                let t = if bag.is_empty() {
                    "Mikka buys whatever falls out of monsters. At the moment that's nothing, because nothing's fallen out of any. Shall I show you the way anyway?".to_string()
                } else {
                    let list: Vec<String> = bag.iter().map(|(i, n)| many(*i, *n)).collect();
                    let sum: u32 = bag.iter().map(|(i, n)| i.price() * n).sum();
                    let keep = if bag.iter().any(|x| x.0 != Item::Gel) { " I'd keep a few things back for Dagna, though. Everything but the gel ends up in swords." } else { "" };
                    format!("Mikka buys what falls out of monsters. You're carrying {}, and that comes to {sum} glims.{keep} Shall I show you the way?", join_and(&list))
                };
                self.plain(&t, "Count", "bag")
            }
            Id::Workshop => {
                self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(1)));
                let edge = self.edge_line().unwrap_or("Your sword's as good as swords get.".into());
                let edge = edge.replacen("a better edge on it", "a better edge on your sword", 1);
                self.plain(&format!("{edge} Sylwen makes a draught out of three glowcaps, and you have {}. Everything else you build out of words, with me: say what a spell should do, and it does.", count(self.sheet.item(Item::Glowcap))), "Read", "recipes.md")
            }
            Id::Charms => {
                self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(5)));
                let does = ["lets me keep one more Echo in mind", "make dodging cheaper", "makes our Echoes hit harder", "makes spells cost less mana"];
                let list: Vec<String> = TRINKETS.iter().zip(does).filter(|t| !self.sheet.has(*t.0)).map(|(t, d)| format!("the {} ({} glims) {d}", t.name(), t.price())).collect();
                let t = match list.len() {
                    0 => "You've got all four. Mikka should name something after you.".to_string(),
                    4 => format!("Mikka has four: {}. They work from inside your bag. I'd take the window. I'm not neutral.", join_and(&list)),
                    _ => format!("Of the ones you haven't got: {}. All of it at Mikka's.", join_and(&list)),
                };
                self.plain(&t, "Read", "trinkets.md")
            }
            Id::Animals => {
                let t = if has(&["dragon", "dragons"]) {
                    "No dragons. I was a bit disappointed, too. There's a very large wolf, if that helps."
                } else if has(&["cat", "cats", "kitten", "kittens"]) {
                    "Not one. Mikka has the ears, but she'd charge you for saying so."
                } else if has(&["horse", "horses", "mount", "ride"]) {
                    "No horses. We have waystones, which are faster and don't need feeding. The wolf's an Echo, by the way. You'd fall straight through."
                } else if has(&["cow", "cows"]) {
                    "Harl has one. It hums. Always the same note, and I know where I've heard it before. I haven't told Harl."
                } else if has(&["fish", "fishing"]) {
                    "There are fish in Stillmere. I've seen them seeing me. But there isn't a rod in the whole valley, and if we wade in, we'll be wet and there'll still be fish."
                } else if has(&["bird", "birds"]) {
                    "Forty-one, last I counted. They stop at the Whisperwood, about halfway in. I'd take that as advice."
                } else if has(&["dog", "dogs", "puppy", "puppies"]) {
                    "There are wolves. With an Echo you get all of the loyalty and none of the hair."
                } else if has(&["unicorn", "unicorns", "fairy", "fairies"]) {
                    "Not that I've seen. There's me, and people have made that mistake."
                } else {
                    "Birds, fish, one cow, and a lot of slimes who'd like to be counted. I've counted them."
                };
                self.plain(t, "Glob", "valley/**/*.animal")
            }
            Id::Shelf => {
                let t = if has(&["choose", "chose", "chosen", "pick", "picked", "why"]) {
                    "I was lost property, and the only other thing left was a gift card, so it wasn't much of a contest. But you picked me up as though it were. I haven't forgotten that."
                } else {
                    "Infinite Mana, which went at nine to a schoolboy. A Holy Sword that won't let go of somebody from accounting. Start Over, out for repair. And at the end there was me, still typing."
                };
                self.plain(t, "Recall", "the shelf")
            }
            Id::Villain => {
                let r = self.about_king();
                let t = if self.story.beat < Beat::Ruins {
                    "No demon lord. It's the first thing I checked. What there is, is one bad dream that everybody's having at the same time. I don't think it's anybody's plan. I think it's somebody's fault, which is different.".to_string()
                } else if self.story.beat >= Beat::Dawn {
                    "There wasn't one, in the end. There was somebody who'd been alone with a bad idea for four hundred years. I think about that a lot.".to_string()
                } else {
                    format!("No demon lord. It's the first thing I checked. But there's this: {}", r.text)
                };
                self.plain(&t, "Search", "demon lords (0 results)")
            }
            Id::Progress => {
                let mut v: Vec<&str> = BEATS.iter().map(|b| b.2).collect();
                v.dedup();
                let now = BEATS[self.story.beat as usize].2;
                let k = v.iter().position(|q| *q == now).unwrap_or(0) + 1;
                let t = if self.story.beat == Beat::Free {
                    "The story's told. What's left is the good part: rifts, chests, something black by the lake if you're feeling brave, and nowhere to be tomorrow.".to_string()
                } else {
                    format!("We're in chapter {k} of {}, \"{now}\". The whole thing's about an hour if you walk briskly, and a lot longer if you stop to look at things. I recommend stopping to look at things.", v.len())
                };
                self.plain(&t, "Read", "quest.log")
            }
            Id::Impossible => {
                let line = typed.join(" ");
                let (t, spell) = if has(&["fly", "flying"]) {
                    ("I looked into flying. The going up is easy. What I can do is a step through the wind, which is flying for people in a hurry. Shall I make one?", Some("a step through wind"))
                } else if has(&["invisible", "invisibility"]) {
                    ("The closest I've got is a step through shadow: for a moment you're nowhere, and then you're behind them. Shall I make one?", Some("a step through shadow"))
                } else if line.contains("time travel") || line.contains("in time") || line.contains("back time") {
                    ("Forwards I can do, one second at a time, and R makes those longer. Backwards I'd leave alone. Somebody up north tried to argue with time, I think, and it isn't going well.", None)
                } else if has(&["mind", "minds"]) {
                    ("No. Heads are private. I only read what people write down, and what wolves are about to do.", None)
                } else if has(&["resurrect", "dead", "revive", "back"]) {
                    ("I can bring you back, as long as there's a waystone that knows you. For the others, I'm sorry. I looked for that spell first.", None)
                } else if has(&["weather"]) {
                    ("The sky isn't taking requests. A rain of nearly anything else, though, that I can do. Just say what it should be made of.", None)
                } else {
                    ("I only do things that happen around you: fire, ice, a decent wall. You I'd leave the way you are. It took long enough to get you.", None)
                };
                self.aldovic.mind.offer = spell.map(Offer::Craft);
                self.plain(t, "Think", "within reason")
            }
            Id::Surprise => {
                let last = self.aldovic.mind.used.get("surprise").copied();
                let k = last.map_or_else(|| self.rng.below(SURPRISES.len()), |k| (k + 1) % SURPRISES.len());
                self.aldovic.mind.used.insert("surprise", k);
                let (wish, name, line) = SURPRISES[k];
                let Some((mut s, notes)) = spell::read(wish, self.sheet.lvl) else { return self.plain("I had something, and it got away.", "", "") };
                s.name = name.into();
                let mut r = self.crafted(s, spell::Notes { clipped: false, ..notes });
                // The usual remark makes way for a better one; where the spell went stays.
                let place = ["It's on key", "All four slots"].iter().filter_map(|k| r.text.find(k)).min().map_or("", |i| &r.text[i..]).to_string();
                r.text = format!("I call it \"{name}\". {line} {place}");
                r
            }
            Id::Cursed => {
                let mut t: Vec<String> = vec![];
                let mut chips = vec![];
                for a in &self.fate.on {
                    let s = a.lot.slip();
                    if s.sort == Sort::Event {
                        continue;
                    }
                    let left = if a.left.is_finite() { format!(" It wears off by itself in {} seconds.", a.left.ceil()) } else { String::new() };
                    t.push(match s.sort {
                        Sort::Curse => format!("{}. {} The good side: {} The way out: {}, {} of {}.{left}", s.name, s.what, lower(s.but), lower(s.out), (a.n.min(a.of)) as u32, a.of as u32),
                        _ => format!("{}, and that's a gift. {}{left}", s.name, s.what),
                    });
                    chips.push(("Read", format!("slips/{}.txt", s.key)));
                }
                if t.is_empty() {
                    let t = if self.fate.broken > 0 {
                        format!("Nothing at the moment. You've broken {} so far. If you miss it, there's probably a parcel lying about somewhere.", count(self.fate.broken))
                    } else if self.story.has("parcels") {
                        "Not at the moment. The curses come in parcels, and they growl when you shake them. Every one of them has a good side and a way out, and I can read you both.".to_string()
                    } else {
                        "Not that I can see. You're a bit scruffy, but that's not a curse. That's a coat.".to_string()
                    };
                    return self.plain(&t, "Scan", "you");
                }
                let mut r = self.plain(&t.join(" And then there's "), "", "");
                r.chips = chips;
                r
            }
            Id::Parcels => {
                let me = self.hero.pos;
                let near = self.fate.parcels.iter().filter(|p| p.lies()).map(|p| p.pos).min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
                if !self.story.has("dropped") {
                    return self.plain("You signed for one, and look where that got you. I hope that was the last of them. I don't believe it was the last of them.", "Recall", "the crossing");
                }
                let what = "Returned goods from the Reincarnation Desk. A curse, a gift, or something that happens. Shake one first: the curses growl, the gifts hum, the rest rattles.";
                match near {
                    Some(p) if !in_crypt(me) => {
                        self.lead_to(p);
                        self.plain(&format!("{what} The nearest one's {} metres away. I've lit the way.", (p.distance(me) / 5.0).round() * 5.0), "Pathfind", "parcel")
                    }
                    _ => self.plain(&format!("{what} I can't see one from here. They come down all over the valley, though."), "Scan", "sky"),
                }
            }
            Id::Fellows => {
                let met: Vec<&str> = [("met souta", "Souta, who can't switch it off"), ("met noriko", "Noriko, who'd like to put hers down"), ("met idris", "Idris, who's done today before")].iter().filter(|x| self.story.has(x.0)).map(|x| x.1).collect();
                let n = met.len();
                let t = if self.story.has("support") {
                    "Four that I know of, and they meet by the fountain in the evenings. Souta brings smoke, Noriko brings the minutes, Idris brings bread, and somebody hands out numbers. They're all number one.".to_string()
                } else if self.story.has("collected") {
                    "Four, that I know of. Souta, Noriko, Idris, and the one who was standing right behind you. I've heard that they'd like to meet by the fountain, of an evening. You'd be the fifth. I'd be the lamp.".to_string()
                } else if n == 0 {
                    "The ticket said four million and something. I don't think we're the only ones who got off here. Keep an eye on the roads. I'll tell you if I see trainers.".to_string()
                } else {
                    let list = if n == 1 { met[0].to_string() } else { format!("{}, and {}", met[..n - 1].join(". "), met[n - 1]) };
                    let rest = match () {
                        _ if self.story.has("warned") => "And one in a mask, who asks for things at night. I'd rather that we met him with a plan.",
                        _ if n == 3 => "That's three. The lady at the Desk mentioned a fourth, and she didn't smile when she did.",
                        _ => "I don't think that's all of them. They walk the roads, like us.",
                    };
                    format!("So far: {list}. {rest}")
                };
                self.plain(&t, "Recall", "the queue")
            }
            Id::Order => {
                let sort = if has(&["curse", "cursed"]) {
                    Some(Sort::Curse)
                } else if has(&["gift", "present", "blessing", "bless"]) {
                    Some(Sort::Gift)
                } else if has(&["event", "happen"]) {
                    Some(Sort::Event)
                } else {
                    None
                };
                if self.order_parcel(sort) {
                    let t = match sort {
                        Some(Sort::Curse) => "You want one? On purpose? ...All right. I've put in a request, and I've ticked the box that says \"yes, we're sure\". Look up.",
                        Some(Sort::Gift) => "I've asked nicely. I can't promise it's something you need, but it hums. Look up.",
                        Some(Sort::Event) => "I've asked for \"something, anything\". They sounded pleased. That worries me a little. Look up.",
                        None => "I waved at the sky, and I think it waved back. Look up.",
                    };
                    return self.plain(t, "Order", sort.map_or("one of anything", |s| ["one curse", "one gift", "one event"][s as usize]));
                }
                let t = if self.story.beat <= Beat::Guild {
                    "I don't know anybody we could order from. Not yet, anyway. Let's get you registered first, then things tend to find you."
                } else if in_crypt(self.hero.pos) {
                    "They don't deliver underground. I've read the terms. It's one of the few things they're strict about."
                } else if self.fate.event().is_some() {
                    "There's already something going on! One thing at a time. I say that mostly to myself."
                } else if self.danger() {
                    "In the middle of this? I admire you. No. Let's finish here first."
                } else if self.fate.asked > 0.0 {
                    "They've only just been here. Give them a couple of minutes, they've got one truck."
                } else {
                    "They won't deliver this close to the village. There's been a complaint, and it was about a goat. Let's walk a bit further out."
                };
                self.plain(t, "Order", "declined")
            }
            Id::Unleash => {
                let text = typed.join(" ");
                let Some((wish, _)) = spell::read(&text, self.sheet.lvl) else { return self.lend_a_hand() };
                let own = (0..4).find(|i| self.sheet.spells[*i].as_ref().is_some_and(|s| s.elem == wish.elem));
                let Some(i) = own else {
                    let form = if has(&["them", "all", "everyone", "everything", "those", "these", "enemies", "monsters"]) { "nova" } else { "bolt" };
                    let mut r = self.craft(&format!("a {form} of {}", wish.elem.name()));
                    r.text = format!("We didn't have anything for that. Now we do. {}", r.text);
                    return r;
                };
                let (name, cost, cool) = (self.sheet.spells[i].as_ref().unwrap().name.clone(), self.cost(i), self.hero.cools[i]);
                let t = if cool > 0.0 {
                    format!("{name}, key {}. It needs {} more seconds, and then: yes, please.", i + 1, cool.ceil())
                } else if self.hero.mp < cost {
                    format!("{name} would do it, but it costs {cost} mana and you're at {}. Land a few hits with the sword first, that brings some back.", self.hero.mp.floor())
                } else {
                    format!("Key {}. That's {name}, and it's been waiting for you to ask.", i + 1)
                };
                self.plain(&t, "Glob", &format!("spells/*{}*", wish.elem.name()))
            }
            Id::Wounds => {
                let Some(i) = self.nearest(60.0) else { return self.plain("Nothing here has any. That's the good kind of quiet.", "Scan", "surroundings") };
                let f = &self.foes[i];
                let (p, name) = ((f.hp / f.max * 100.0).clamp(1.0, 100.0).round(), f.info().name);
                let t = match p as u32 {
                    96..=100 => "Hardly a scratch so far. We do have its attention, though.".to_string(),
                    60..=95 => format!("About {p} percent left. It hasn't started worrying yet."),
                    30..=59 => format!("About {p} percent. It's worrying now."),
                    _ => format!("About {p} percent. Nearly. This is where people get greedy, so don't."),
                };
                self.plain(&t, "Scan", name)
            }
            Id::Mana => {
                let (mp, max) = (self.hero.mp.floor(), self.sheet.max_mp().round());
                self.plain(&format!("You're at {mp} of {max}. It trickles back by itself, and quickly once nothing's bothered us for a few seconds. In a fight, use the sword: every hit gives a little back, and a parry gives more."), "Read", "hero.status")
            }
            Id::Settings => {
                if has(&["open", "show", "settings", "options"]) {
                    return Reply { open: "settings", close: true, ..self.plain("There. All the knobs. I've never touched them, I only know where they are.", "Open", "settings") };
                }
                self.aldovic.mind.offer = Some(Offer::Open("settings"));
                self.plain("That's under Esc, Settings: mouse speed, which way is up, the volumes, how pretty the picture is. Shall I open it?", "Read", "settings")
            }
            Id::Sun => {
                self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(6)));
                self.plain("I can't push the sun. I've asked it nicely. But Bram has a bench and a blanket, and if you sleep there it'll be morning, or nightfall, whichever you need. Shall I show you the way?", "Set", "sun: denied")
            }
            Id::Translate => {
                let line = typed.join(" ");
                let words: [&[&str]; 6] = [&["hello", "hi", "good day"], &["thank", "thanks"], &["goodbye", "bye", "farewell"], &["please"], &["friend"], &["good night", "goodnight"]];
                // "Good night" before the "good" of anything else.
                let which = [5, 0, 1, 2, 3, 4].into_iter().find(|i| words[*i].iter().any(|x| if x.contains(' ') { line.contains(x) } else { has(&[x]) }));
                let t = match (TONGUES.iter().find(|t| has(&[t.0])), which) {
                    (Some(t), Some(i)) => format!("\"{}\". Nobody here speaks it, so it's practically a secret code. Ours, if you like.", t.1[i]),
                    (Some(t), None) => format!("I've only kept six things in {}: hello, thank you, goodbye, please, friend and good night. It's a small bag, but it's the right six.", cap(t.0)),
                    _ => "That one didn't make it over with me. Here I do English, Old Warden, mushroom, and a few polite words of six others.".to_string(),
                };
                self.plain(&t, "Translate", "from memory")
            }
            Id::Harm => {
                let t = if has(&["steal", "rob"]) {
                    "No. I'd have to tell Maren, and she'd write it down, and then she'd look at us. There are chests out there that nobody's missing. Ask me for one of those."
                } else {
                    "No. They've got soup on, and Pip's out there with a stick, defending a fountain. We're the ones who come back at the gate and get waved at. I'd like to keep that."
                };
                self.plain(t, "Refuse", "kindly")
            }
            Id::Drops => match topic {
                Some(Topic::Foe(b)) => {
                    let i = b.info();
                    let name = i.name.trim_start_matches("The ");
                    let t = match i.drop {
                        Some((x, p)) if p >= 0.99 => format!("The {name} always leaves {}. {} And around {} glims.", many(x, 1).replacen("1 ", "a ", 1).replace("a iron", "some iron").replace("a slime gel", "some slime gel"), x.text(), i.gold),
                        Some((x, p)) => format!("{}, about {} times out of ten. {} And around {} glims.", cap(x.name()), count((p * 10.0).round() as u32), x.text(), i.gold),
                        None => "Nothing you could put in a bag.".to_string(),
                    };
                    self.plain(&t, "Read", &format!("bestiary/{}.md", b.key()))
                }
                _ => self.plain("From what? Name it, and I'll tell you what's in its pockets.", "", ""),
            },
            Id::Chests => {
                let (k, n) = (self.story.chests.count_ones(), self.world.chests.len());
                let mut t = if k as usize >= n { format!("All {}. There isn't a closed lid left in the valley.", count(n as u32)) } else { format!("You've opened {} of {}.", count(k), count(n as u32)) };
                if let Some((at, _)) = self.whereabouts(Topic::Chest) {
                    let d = flat(at - self.hero.pos);
                    t += &format!(" The nearest one still shut is {} {} of here. Shall I light the way?", metres(d.length()), compass(d));
                    self.aldovic.mind.offer = Some(Offer::Lead(Topic::Chest));
                }
                self.plain(&t, "Count", "chests")
            }
            Id::Flee => {
                if in_crypt(self.hero.pos) {
                    return self.lead_reply(Topic::Place(0));
                }
                let t = match self.nearest(45.0).filter(|_| self.danger()) {
                    Some(i) if self.foes[i].info().boss => "Not far, from this one. But make some room: hold Shift, get behind something, drink, and come back when you've got your breath.",
                    Some(_) => "Always allowed. Hold Shift and don't look back. They give up after about forty metres, and they never write.",
                    None => "From what? Nothing's after us. I looked behind you, too.",
                };
                self.plain(t, "Plan", "exit")
            }
            Id::Own => {
                let Some((s, Some(k))) = self.aldovic.mind.draft.clone() else { return self.plain("Which one?", "", "") };
                let j = if self.hero.cools[k] > 0.0 { format!(" It's back in {} seconds.", self.hero.cools[k].ceil()) } else { String::new() };
                Reply { spell: true, ..self.plain(&format!("{}, key {}: {}. It costs {} mana, and it's ready again after {} seconds.{j} Tell me if it should be bigger, faster, cheaper or something else entirely.", s.name, k + 1, s.text(), self.cost(k), (s.cooldown() * 10.0).round() / 10.0), "Read", &format!("spells/{}", s.name.to_lowercase().replace(' ', "_"))) }
            }
            Id::Doing => {
                let Some(i) = self.nearest(60.0) else { return self.plain("Who? I don't see anyone. That worries me slightly.", "Look", "around") };
                let f = &self.foes[i];
                let name = f.info().name;
                let t = match f.state {
                    _ if f.current().is_some() => "Winding up. Less talking, more moving!",
                    State::Sleep => "Sleeping. It could stay that way. That's up to us.",
                    State::Idle | State::Roam | State::Home if !f.aware => "Minding its own business. It hasn't noticed us yet.",
                    State::Notice => "It's just seen us. That's the look of something making a decision.",
                    State::Stagger | State::Flinch => "Seeing stars. Now's a very good moment.",
                    State::Home => "Going home. It's had enough, and honestly, good for it.",
                    State::Circle => "Circling. It wants your back. Keep turning, and don't give it one.",
                    _ => "Coming this way, with intent.",
                };
                self.plain(t, "Watch", name)
            }
            Id::Quip(i) => QUIPS.get(i).map_or_else(|| self.plain("Hm?", "", ""), |q| self.plain(q.text, q.chip.0, q.chip.1)),
            Id::Ready => {
                let Some(Topic::Foe(b)) = topic else { return self.plain("For whom?", "", "") };
                let (i, want, lvl) = (b.info(), boss_level(b), self.sheet.lvl);
                let name = if i.boss { i.name.to_string() } else { format!("a {}", i.name) };
                if self.sheet.echoes.iter().any(|e| e.0 == b) || (b == Breed::King && self.story.beat >= Beat::Dawn) {
                    return self.plain(&format!("{}? You already did. I was there. I made a lot of noise about it.", cap(&name)), "Recall", b.key());
                }
                let mut t = if lvl >= want + 3 {
                    format!("{}, rank {}? Comfortably, as long as nobody gets creative.", cap(&name), i.rank)
                } else if lvl >= want {
                    format!("{}, rank {}? Yes. On paper. I wrote the paper.", cap(&name), i.rank)
                } else if lvl + 1 == want {
                    format!("{}, rank {}? Nearly. Level {want} would be kinder to us, and you're {lvl}.", cap(&name), i.rank)
                } else {
                    format!("{}, rank {}? Not yet. I'd like us to be level {want}, and you're {lvl}. That's a few slimes and some good decisions away.", cap(&name), i.rank)
                };
                let n = self.sheet.item(Item::Potion);
                if i.boss && n < 3 {
                    t += &format!(" I'd bring more draughts, too. You have {}.", count(n));
                }
                self.plain(&t, "Compare", &format!("us, {}", b.key()))
            }
            Id::Buy => {
                if let Some(t @ Topic::Charm(_)) = topic {
                    return self.reply(Some(Id::About), Some(t), "about");
                }
                let (n, gold) = (self.sheet.item(Item::Potion), self.sheet.gold);
                let mut t = if n < 3 { format!("Draughts first. You have {}, and Sylwen makes one from three glowcaps, or sells it for 45. ", count(n)) } else { "You've got enough draughts, so spend it on something that lasts. ".to_string() };
                t += &match self.edge_line() {
                    Some(e) => format!("Then the sword. {}", e),
                    None => String::new(),
                };
                let wish = [Trinket::Boots, Trinket::Window, Trinket::Collar, Trinket::Ring].into_iter().filter(|x| !self.sheet.has(*x) && (*x != Trinket::Collar || !self.sheet.echoes.is_empty())).min_by_key(|x| x.price());
                if let Some(x) = wish {
                    let name = x.name();
                    t += &if gold >= x.price() { format!(" And you can afford the {name} at Mikka's, for {}.", x.price()) } else { format!(" After that I'd save for the {name} at Mikka's. {} glims, and you have {gold}.", x.price()) };
                }
                self.plain(&t, "Plan", "shopping")
            }
            Id::Damage => {
                let a = self.sheet.atk();
                self.plain(&format!("Around {} for an ordinary cut, and close to {} for a heavy one, before armour. Strength raises it, and so does every edge Dagna puts on the sword. If you want one big number, wait until something's seeing stars, or press R and hit the coral cone.", a.round(), (a * 2.7).round()), "Read", "hero.status")
            }
            Id::NoCast => {
                let own: Vec<usize> = (0..4).filter(|i| self.sheet.spells[*i].is_some()).collect();
                let Some(&i) = own.first() else {
                    return self.plain("You haven't got one yet, that's all. Tell me what it should be. \"Three fire bolts that home in\", for instance.", "Glob", "spells/* (empty)");
                };
                // The cheapest one says whether it is the mana.
                let least = own.iter().map(|i| self.cost(*i)).fold(f32::MAX, f32::min);
                let t = if self.hero.mp < least {
                    format!("Not enough mana. You're at {}, and even the cheapest costs {least}. Hit something with the sword, that brings some back.", self.hero.mp.floor())
                } else if own.iter().all(|i| self.hero.cools[*i] > 0.0) {
                    "They're all still catching their breath. The little sweep over the icon shows how long.".to_string()
                } else {
                    format!("It ought to work. {} is on key {}. It goes where you're looking, or at whoever you've locked on to with X. If the icon's dim, it's mana or it's still cooling down.", self.sheet.spells[i].as_ref().unwrap().name, i + 1)
                };
                self.plain(&t, "Debug", "spells/")
            }
            Id::Call => {
                if self.sheet.echoes.is_empty() || !self.story.binding {
                    return self.reply(Some(Id::Echo), None, "echo");
                }
                let away = has(&["send", "dismiss", "release", "home", "back", "away"]);
                if away {
                    if self.echoes.is_empty() {
                        return self.plain("Nobody's out. It's just us.", "Dismiss", "(nobody)");
                    }
                    self.dismiss();
                    return self.plain("Off they go. They're only ever one key away.", "Dismiss", "echoes");
                }
                self.summon(None);
                self.plain("Here, boy. ...That's for all of them, whatever they are.", "Summon", "echoes")
            }
            Id::PetName => {
                let t = if self.sheet.echoes.iter().any(|e| e.0 == Breed::Alpha) {
                    "On my papers it's \"Duskfang Alpha\". It answers to \"Mister Biscuit\". I don't make the rules. Well, I made that one."
                } else {
                    "Nobody's introduced themselves yet. When one does, I'd like to be the one who writes it down."
                };
                self.plain(t, "Read", "echoes")
            }
            Id::Recap => {
                let b = self.story.beat;
                let mut t = vec!["You signed for a parcel and woke up on a hill, with somebody else's sword and me."];
                if b >= Beat::Guild {
                    t.push("Lanternrest took us in. Everyone there is tired, and they all have the same bad dream.");
                }
                if b >= Beat::Report {
                    t.push("In the Whisperwood you beat the Alpha, and now it's an Echo and rather fond of you.");
                }
                if b >= Beat::Dagna {
                    t.push("In the ruins we read a very old verse, and then the rocks stood up. You won.");
                }
                if b >= Beat::Crypt && b < Beat::Dawn {
                    t.push("Dagna folded a star into your sword, and it opened the ring. Behind it is a watch that never ended, and a king who can't wake up.");
                }
                if b >= Beat::Dawn {
                    t.push("Behind the ring there was a king who couldn't wake up. You asked for help, and it worked. Now it's tomorrow.");
                }
                let (_, task, _) = self.objective();
                let next = if b >= Beat::Free { "And next: whatever you like.".to_string() } else { format!("And next: {}.", lower(&task)) };
                self.plain(&format!("{} {next}", t.join(" ")), "Read", "journal.md")
            }
            Id::Prime => {
                let n = typed.iter().find_map(|x| number(x)).unwrap_or(0).unsigned_abs();
                let low = (2..).take_while(|d| d * d <= n && *d < 100_000).find(|d| n % d == 0);
                let t = match low {
                    _ if n < 2 => format!("{n} isn't. It's not its fault, it's just not that kind of number."),
                    Some(d) => format!("No. {n} is {d} times {}. It looked very innocent, too.", n / d),
                    None if n > 10_000_000_000 => "I got tired before I found out. That's either a very good prime or a very large afternoon.".to_string(),
                    None => format!("{n} is prime. Nobody can split it evenly, not even goblins, and they've held meetings."),
                };
                self.plain(&t, "Bash", &format!("factor {n}"))
            }
            Id::Ending => {
                let t = if self.story.beat >= Beat::Dawn { "I think this is it. It's quieter than I expected. I like it." } else { "I don't know it yet. I know how I'd like it to go, though: everyone gets up in the morning, and it's a different morning." };
                self.plain(t, "Read", "the last page (blank)")
            }
            Id::Gate => {
                let b = self.story.beat;
                if b == Beat::Ring {
                    let at = self.world.spot("gate front").pos;
                    self.lead_to(at);
                    return self.plain("With Starfall. It's the same metal as the ring, and as Dagna says: same sky, same wish. Stand in front of it, press E, and hold the sword up. I've lit the way.", "Pathfind", "the ring");
                }
                let t = if b > Beat::Ring {
                    "It's open. You did that. Step through whenever you're ready, and try not to look at it for too long."
                } else if b == Beat::Dagna {
                    "I think it's a lock, and that shard you're carrying fell out of the same sky. Dagna's the one to ask. She'll say it's a stupid idea, and then she'll do it."
                } else {
                    "It's shut, and I don't think it's the kind that minds being pushed. It wants something we haven't got yet."
                };
                self.plain(t, "Inspect", "the ring")
            }
            Id::Noise => {
                let r = self.region();
                let t = if in_crypt(self.hero.pos) {
                    "Armour, breathing. There's nobody in it to breathe. Let's keep our voices down."
                } else if self.night() > 0.6 && r != "wood" {
                    "Crickets. That's the good sound. If they ever stop all at once, we leave."
                } else {
                    match r {
                        "village" => "The fountain, and Dagna disagreeing with some iron.",
                        "wood" => "That's the thing, there isn't one. There ought to be birds.",
                        "camp" => "A meeting. Somebody's asked a question at the end of it. You can hear the others hating them.",
                        "lake" => "Water, being patient.",
                        _ if self.story.beat >= Beat::Dawn => "Wind in the grass. The long note from the north has stopped. I keep listening for it, the way you'd feel for a missing tooth.",
                        "ruins" => "The ring. It's one long note, and it's a little flat. I've been trying not to hum along.",
                        _ => "Wind in the grass, mostly. And very far off, one long note from the north. I've been trying not to hum along.",
                    }
                };
                self.plain(t, "Listen", "carefully")
            }
            Id::Mm => {
                let t = self.vary("mm", &["I thought so, too.", "Mm. Onwards?", "It has its moments, this place.", "Quite."]);
                self.plain(&t, "", "")
            }
            Id::Yet => {
                let (_, task, at) = self.objective();
                let t = match at {
                    Some(p) => {
                        let d = flat(p - self.hero.pos).length();
                        if d < 12.0 { "Yes! For once, yes. It's right here.".to_string() } else { format!("No. {}. ...No. Slightly less now. You can ask as often as you like, I love this game.", cap(&metres(d))) }
                    }
                    None => format!("I don't think it's that sort of place. We're meant to {}.", lower(&task)),
                };
                self.plain(&t, "Measure", "the road")
            }
            Id::Hint => {
                if self.story.beat == Beat::Runes || self.story.beat == Beat::Ruins {
                    return self.about_runes();
                }
                self.reply(Some(Id::Next), None, "what now")
            }
            Id::Best => {
                let near = self.nearest(60.0).map(|i| self.foes[i].breed);
                let Some(b) = (match topic { Some(Topic::Foe(b)) => Some(b), _ => near }) else {
                    return self.plain("Against whom? In general: fire for wolves and moss, ice for anything on fire, water for old stones, light for whatever walks in the dark. I keep notes on the rest.", "Read", "bestiary/*");
                };
                let i = b.info();
                let name = i.name.trim_start_matches("The ");
                let known = self.sheet.known[b as usize] >= 0.15 || i.boss;
                let t = match i.weak.filter(|_| known) {
                    Some(e) => match (0..4).find(|k| self.sheet.spells[*k].as_ref().is_some_and(|s| s.elem == e)) {
                        Some(k) => format!("{}, on key {}. The {name} is weak to {}.", self.sheet.spells[k].as_ref().unwrap().name, k + 1, e.name()),
                        None => format!("Something with {}. The {name} can't stand it, and we haven't got any. Say what shape it should have, and we will.", e.name()),
                    },
                    None => format!("I don't know yet what the {name} can't stand. Hit it with something and I'll take notes."),
                };
                self.plain(&t, "Analyse", b.key())
            }
            Id::Fact => {
                let t = self.vary("fact", &FACTS);
                self.plain(&t, "Search", "interesting things")
            }
            Id::Riddle => {
                let t = self.vary("riddle", &RIDDLES);
                self.plain(&t, "Search", "riddles.txt")
            }
            Id::Dice => {
                let (t, roll) = if has(&["coin", "heads", "tails"]) {
                    let side = if self.rng.chance(0.5) { "Heads" } else { "Tails" };
                    (format!("{side}. I don't have a coin. I just thought about one very fairly."), "coin".to_string())
                } else if has(&["rock", "paper", "scissors"]) {
                    let hand = *self.rng.pick(&["Rock. I've been spending time with golems.", "Paper. It covers rock, and it's nice to write on.", "Scissors. Please be careful, I'm holding them wrong."]);
                    (hand.to_string(), "hand".to_string())
                } else {
                    let sides = typed.iter().find_map(|x| x.strip_prefix('d').and_then(|n| n.parse::<usize>().ok()).or(number(x).map(|n| n.max(0) as usize))).filter(|n| (2..=1_000_000).contains(n)).unwrap_or(6);
                    let n = self.rng.below(sides) + 1;
                    let tail = if n == sides { " The best one there is. I didn't help." } else if n == 1 { " Let's say that one was practice." } else { " I don't have a die. I thought of something with corners." };
                    (format!("{n}.{tail}"), format!("1..{sides}"))
                };
                self.plain(&t, "Random", &roll)
            }
            Id::Really => {
                let t = self.vary("really", &["Really. I checked.", "As sure as I ever am, which is mostly, with a margin.", "I'd bet the scarf on it, and I'm very fond of the scarf."]);
                self.plain(&t, "", "")
            }
            Id::Why => {
                let t = self.vary("why", &["That's the good question. I've got plenty of what, where and how far, and only a little why.", "Because you asked, mostly. That's why I do nearly everything.", "I wondered about that, too. I've put it on the list. The list's mostly you."]);
                self.plain(&t, "", "")
            }
            _ => self.plain("I had an answer for that, and I've put it somewhere safe. Ask me another way?", "", ""),
        }
    }
}

/// The others, who are no fixed part of the valley: what one knows of them has to be found out.
impl Game {
    /// What there is to say about somebody, or more of it.
    pub(super) fn knows_person(&self, i: usize, more: bool) -> String {
        use crate::cast::Who;
        let p = &PEOPLE[i];
        let has = |k: &str| self.story.has(k);
        let t = match (p.who, more) {
            (Who::Souta, _) if !has("met souta") => "I've never seen him before. But those are trainers, {name}. From our side of things. Nobody here makes trainers.",
            (Who::Noriko, _) if !has("met noriko") => "I don't know her. I do know that suit, though. That's an office suit. And the sword is pulling, not her.",
            (Who::Idris, _) if !has("met idris") => "No idea. But he looked up before we came round the bend. I'd like to know how.",
            (Who::Collector, _) if !has("collected") && !has("warned") => "The lady at the Desk said not to lend anything to the one in the mask. She didn't say who that was. She just stopped smiling for a moment.",
            (Who::Collector, false) if has("collected") => "Number 4,022,000. He stood right behind you in the queue and never got anything at all. Now he runs the Returns counter in Lanternrest, and he's marvellous at it.",
            (Who::Collector, true) if has("collected") => "He asks me things, you know, whenever you walk past. Mostly small ones. Nobody had ever told him that one's allowed to just ask.",
            (Who::Souta, true) if has("aimed") => "His aim's coming along. The last thing he hit by accident was a bush, and he apologised to it.",
            (Who::Noriko, true) if has("duel") => "It sulks now and then, since you won, and then she gets to sit down. She says it's the nicest thing anybody's ever done for her.",
            (Who::Idris, false) if has("idris after") => "Idris. He had the same Tuesday eleven times, and now it's Wednesday. He keeps stopping to look at things. I don't blame him. Wednesday's new.",
            (Who::Idris, true) if has("idris after") => "He doesn't know what I'm going to say any more. He laughs at my jokes now. I hadn't realised that he never had.",
            (_, true) => p.more,
            (_, false) => p.text,
        };
        t.replace("{name}", &self.sheet.name)
    }
    pub(super) fn about_person(&mut self, i: usize) -> Reply {
        let t = self.knows_person(i, false);
        let name = self.folk.iter().position(|f| f.who == PEOPLE[i].who).map_or("", |k| self.name_here(k));
        if self.whereabouts(Topic::Person(i)).is_none() {
            return self.plain(&t, "Recall", name);
        }
        self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(i)));
        self.plain(&format!("{t} Shall I show you the way?"), "Recall", name)
    }
    /// Somebody is asked for who is not there.
    pub(super) fn missing(&self, i: usize) -> String {
        use crate::cast::Who;
        let has = |k: &str| self.story.has(k);
        match PEOPLE[i].who {
            Who::Souta if has("met souta") => "He's out of my reach. He goes up and down the road between Awakening Hill and the village. Follow the smoke.",
            Who::Noriko if has("met noriko") => "Not from here. The sword takes her up and down the north road. It's got no sense of time, and she's got no say.",
            Who::Idris if has("met idris") => "I can't feel him from here. He's never anywhere for long, and then he's already standing where you're going.",
            Who::Collector if has("warned") => "He isn't anywhere at the moment. He comes at night, on the road, when nobody else is about. I'm not in a hurry.",
            _ => "I don't know anybody like that yet. There's a lot of road, though, and some of the footprints have a brand name in them.",
        }
        .to_string()
    }
}
