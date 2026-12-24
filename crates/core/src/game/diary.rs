//! The quest log. Aldovic keeps it, so it is not entirely neutral.

use super::json::object;
use super::story::{Beat, BEATS};
use super::Game;

/// What it says about a quest while it lasts, and once it is over.
const PAGES: [(&str, &str); 8] = [
    (
        "You died, and then you didn't. We're on a hill in somebody else's world. First something to hold, then something to cast, and then we'll see.",
        "You died, and then you didn't. We pulled a sword out of a hill, woke a stone that remembers people, and you described a spell until I could write it down. For a first day, that's a lot.",
    ),
    (
        "The meadow is full of slimes. They're round, they're confident, and they jump at people. Somebody should look into it. I think that's us.",
        "Five slimes and one mossy relative. That was the day we found out that I can think very hard for a few seconds, and that the world waits while I do.",
    ),
    (
        "There's a village down the road, with lanterns. Where there are lanterns there are people, and people know things.",
        "Corporal Tobb guarded the gate at us. Maren put you in the big book as rank E, special skill \"other\". I'm the other. I've decided to be proud of it.",
    ),
    (
        "Every night the wolves come a little closer to the road. Maren would like fewer of them. I'd like to know what they're running from.",
        "The pack was running from something bigger. We found it, and what was left of it walks with us now. It still growls at doors.",
    ),
    (
        "North of the bridge lie ruins that nobody can read any more. I can, which is the good news. The bad news is asleep on the doorstep.",
        "The stones wanted an old skipping rhyme, in the right order. The Warden wanted us gone. We left with a piece of somebody's wish, and Dagna folded it into a sword. She says it was a small star.",
    ),
    (
        "The ring in the ruins is a door, and Starfall is the key. Behind it, somebody is still doing their rounds.",
        "Four hundred years on watch, because nobody ever came to relieve them. So we did. The Captain took some convincing.",
    ),
    (
        "There's a king asleep in the hall at the bottom, and the whole valley is stuck in his dream. The same day, over and over. Somebody should wake him. Gently, if possible.",
        "He had asked for a world that never ends, and it never did. All he needed was somebody to tell him it was morning. You asked for help, by the way. That's what did it.",
    ),
    (
        "The clock is running. There are rifts to close, a bounty or two, and breakfast. We can do them in any order. That's the nice part.",
        "",
    ),
];

impl Game {
    /// Every quest up to now with its steps, and how many are still to come.
    pub fn diary(&self) -> Vec<String> {
        let now = self.story.beat;
        let mut names: Vec<&'static str> = vec![];
        for b in &BEATS {
            if names.last() != Some(&b.2) {
                names.push(b.2);
            }
        }
        names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let steps: Vec<_> = BEATS.iter().filter(|b| b.2 == *name).collect();
                let (first, last) = (steps[0].0, steps[steps.len() - 1].0);
                let (known, over) = (now >= first, now > last);
                object(|j| {
                    j.str("t", if known { name } else { "?" }).yes("known", known).yes("done", over);
                    if !known {
                        return;
                    }
                    j.str("x", if over { PAGES[i].1 } else { PAGES[i].0 });
                    let list: Vec<String> = steps
                        .iter()
                        .filter(|b| b.0 <= now && b.0 != Beat::Wake)
                        .map(|b| {
                            let text = if b.0 == now { self.objective().1 } else { b.3.to_string() };
                            object(|j| {
                                j.str("t", &text).yes("done", b.0 < now);
                            })
                        })
                        .collect();
                    j.list("steps", &list);
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_a_page_for_every_quest() {
        let mut n = 1;
        for w in BEATS.windows(2) {
            n += (w[0].2 != w[1].2) as usize;
        }
        assert_eq!(n, PAGES.len());
    }
}
