//! What Aldovic knows by heart: people, places, jokes and short poems.

use crate::cast::Who;

/// Someone in the village: names people use, what to say, and what to add.
pub struct Person {
    pub who: Who,
    pub words: &'static [&'static str],
    pub text: &'static str,
    pub more: &'static str,
}

/// The last four have come the same way as he did; what is said of them depends on what has
/// happened, see `knows_other`.
pub const PEOPLE: [Person; 15] = [
    Person {
        who: Who::Maren,
        words: &["maren", "holt", "maren holt", "guildmaster", "guild master", "guild", "guild hall", "adventurers guild"],
        text: "Maren Holt, guildmaster. She runs the whole thing from the porch, because of the carpet. Dry, fair, and she hasn't slept properly in months.",
        more: "She writes everything down. I respect that enormously.",
    },
    Person {
        who: Who::Dagna,
        words: &["dagna", "blacksmith", "smith", "smithy", "forge", "dwarf", "dwarves", "anvil"],
        text: "Dagna, the blacksmith. She shouts at metal until it behaves, and at people for practice. Bring her ore and she'll put an edge on that sword.",
        more: "She called me a candle. I've decided it was meant with respect.",
    },
    Person {
        who: Who::Sylwen,
        words: &["sylwen", "herbalist", "elf", "elves", "alchemist", "herbs", "apothecary", "healer"],
        text: "Sylwen, the herbalist. Two hundred and twelve years old. Three glowcaps make one red draught, and she'll sell you one if you're in a hurry.",
        more: "She listens to mushrooms. The unsettling part is that they seem to be listening back.",
    },
    Person {
        who: Who::Tobb,
        words: &["tobb", "corporal", "corporal tobb", "gate guard", "gatekeeper", "watchman"],
        text: "Corporal Tobb, at the south-west gate. He reports that nothing is happening, very thoroughly.",
        more: "If he ever tells you the crickets have stopped, we leave. That's not a joke. It's one of my few non-jokes.",
    },
    Person {
        who: Who::Pip,
        words: &["pip", "kid", "child", "knight of the fountain", "little boy", "cape"],
        text: "Pip, Knight of the Fountain. The cape's a blanket and the sword's a stick, but the courage is real.",
        more: "Pip told me the plan for when they grow up. It has a sword in it, and a flame. I was very moved.",
    },
    Person {
        who: Who::Mikka,
        words: &["mikka", "merchant", "shop", "store", "trader", "vendor", "cat girl", "catgirl", "trinket", "market"],
        text: "Mikka, the merchant. The ears are real, the discounts aren't. She sells trinkets and buys whatever falls out of monsters.",
        more: "She stocks something called a Second Window. It lets me keep one more Echo in mind, so I'm not a neutral adviser here.",
    },
    Person {
        who: Who::Bram,
        words: &["bram", "innkeeper", "inn", "tavern", "pub", "the reluctant slime", "reluctant slime"],
        text: "Bram keeps The Reluctant Slime. He'll let you sleep until morning, or until nightfall if you have business in the dark. He also hears everything.",
        more: "There's a slime living in his cellar. They've reached an understanding. It's the best-run household in the village.",
    },
    Person {
        who: Who::Farmer,
        words: &["harl", "farmer", "farm", "turnips", "turnip"],
        text: "Harl, the farmer. Turnips, opinions, and a cow that hums.",
        more: "The cow hums the same note as the ring in the north. I haven't told Harl. Harl hasn't asked.",
    },
    Person {
        who: Who::Weaver,
        words: &["ilsa", "weaver"],
        text: "Ilsa, the weaver. She likes your scarf. So do I, but I'm biased about that colour.",
        more: "She can't remember finishing anything. I'd like to know why. I have a theory, and I don't enjoy it.",
    },
    Person {
        who: Who::Elder,
        words: &["oda", "old oda", "elder", "old man", "grandpa", "old guy"],
        text: "Old Oda, on the bench by the fountain. Eighty years in the same seat. He knows a rhyme nobody else remembers.",
        more: "Ask him about it before we go north. I have a feeling about that rhyme.",
    },
    Person {
        who: Who::Potter,
        words: &["wick", "potter", "pots", "pottery"],
        text: "Wick, the potter. Every pot he makes cracks along the same line.",
        more: "I drew the line on a map of the valley. It goes through the ring in the ruins. That's either meaningful or very bad clay.",
    },
    Person {
        who: Who::Souta,
        words: &["souta", "infinite mana", "the schoolboy", "the boy with the hat", "boy in the hat", "wizard", "the wizard", "star hat"],
        text: "Souta, from Osaka. He signed for Infinite Mana at nine in the evening, and it doesn't switch off. He isn't short of power. He's short of aim.",
        more: "He's looking for somebody to practise with who's good at being somewhere else. I've put your name down. In pencil.",
    },
    Person {
        who: Who::Noriko,
        words: &["noriko", "the accountant", "accountant", "accounting", "office lady", "the woman with the sword"],
        text: "Noriko, from accounting. She went up to the shelf to dust it, and the Holy Sword took that for an answer. It's looking for a worthy hand. She's looking for a chair.",
        more: "It speaks in capitals, all day. She's polite to it, all day. I'm not sure which of them is the hero.",
    },
    Person {
        who: Who::Idris,
        words: &["idris", "start over", "time looper", "looper", "the time traveller", "time traveler", "groundhog"],
        text: "Idris. He took Start Over, and he's had the same Tuesday eleven times. He keeps count on his coat, and he knows every bird on that road.",
        more: "He knows what I'm going to say before I say it. For somebody in my line of work that's a bit of a nightmare. He's very kind about it.",
    },
    Person {
        who: Who::Collector,
        words: &["the masked one", "number 4022000", "the one in the mask", "returns clerk", "the clerk", "the one behind the counter"],
        text: "Somebody very polite, in a mask, on the road at night. He asks people for what they took from the shelf, looks at it, and gives it back. I'm the only thing he hasn't had.",
        more: "I'd like to stay the only thing he hasn't had. It's a distinction I'm fond of.",
    },
];

/// Somewhere to go.
pub struct Place {
    pub name: &'static str,
    pub words: &'static [&'static str],
    /// Name of a spot in the world.
    pub spot: &'static str,
    pub text: &'static str,
}

pub const PLACES: [Place; 13] = [
    Place { name: "Lanternrest", words: &["lanternrest", "village", "town"], spot: "square", text: "Lanternrest. About forty people, one fountain, and an inn with a slime in the cellar. Nearly everyone worth talking to stands around the square." },
    Place { name: "the fountain", words: &["fountain", "square", "plaza"], spot: "square", text: "The fountain. It's under the protection of a knight with a blanket." },
    Place { name: "the North Bridge", words: &["bridge", "north bridge"], spot: "bridge", text: "The North Bridge. After that it's goblins to the right, wolves to the left, and old stones straight ahead." },
    Place { name: "the Sunken Ruins", words: &["ruins", "ruin", "sunken ruins", "standing stones"], spot: "ruins", text: "The Sunken Ruins. Somebody built them so that something would wait there. It's still waiting. I'd bring draughts." },
    Place { name: "the goblin camp", words: &["camp", "goblin camp"], spot: "camp", text: "The goblin camp, off the north road, behind the pointy fence. They're very organised. Their sign says zero days since the last accident." },
    Place { name: "the Alpha's den", words: &["den", "wolf den", "cave"], spot: "den", text: "The den, at the far end of the Whisperwood. The small wolves don't go in. I'd take that as a review." },
    Place { name: "the Whisperwood", words: &["whisperwood", "whisper wood", "forest", "woods"], spot: "den", text: "The Whisperwood. West, over the bridge and left at the fork. The birds stop about halfway in. I noticed because I was counting them." },
    Place { name: "the pier", words: &["pier", "dock", "lake", "stillmere", "jetty"], spot: "pier", text: "Stillmere, the lake. There's a pier with a chest at the end that everyone's too polite to open. Please don't wade in past your waist." },
    Place { name: "Awakening Hill", words: &["hill", "awakening hill", "starting hill"], spot: "start", text: "Awakening Hill. It's where people like you wake up. There's a dent in the grass, and I've grown fond of it." },
    Place { name: "the meadow", words: &["meadow", "field", "slime meadow"], spot: "slimes", text: "The meadow below the hill. Mostly grass, partly slime." },
    Place { name: "the stone ring", words: &["ring", "stone ring", "portal", "gate ring", "the gate"], spot: "gate front", text: "The ring at the back of the ruins. It hummed one note for four hundred years, and last week it changed key." },
    Place { name: "the crypt", words: &["crypt", "dungeon", "tomb", "long watch"], spot: "gate front", text: "It's behind the ring. A crypt with guards who never got the message that they could stop." },
    Place { name: "the throne hall", words: &["throne", "throne room", "throne hall"], spot: "gate front", text: "At the bottom of the crypt, down the stairs, behind a door with a captain in front of it. It's a long way to go for a chair." },
];

/// Questions with one good answer: what they sound like, what Aldovic says, and what it looks like
/// it's doing.
pub struct Quip {
    pub words: &'static [&'static str],
    pub text: &'static str,
    pub chip: (&'static str, &'static str),
}

const fn q(words: &'static [&'static str], text: &'static str, chip: (&'static str, &'static str)) -> Quip {
    Quip { words, text, chip }
}

pub const QUIPS: &[Quip] = &[
    // About Aldovic.
    q(&["how old are you", "your age", "your birthday", "when were you born", "when were you made"], "Three days. It feels longer. They've been very full days.", ("Count", "days")),
    q(&["what do you look like", "you look like", "how big are you", "how tall are you", "are you hot", "are you made of", "why are you orange", "why are you gold", "why are you teal", "why are you glowing", "why do you glow", "why are you so small"], "About the size of a plum, gold with a bit of teal in the middle, warm to stand next to. I flicker when I'm thinking. People say \"candle\", and I let it go.", ("Look", "mirror (none)")),
    q(&["are you a boy", "are you a girl", "are you male", "are you female", "are you a man", "are you a woman", "boy or girl", "your gender", "your pronouns"], "Neither, I think. I'm a light. Call me whatever comes naturally. I'll answer to most things, including \"duck\".", ("Read", "self.md")),
    q(&["do you have a family", "your family", "your parents", "your siblings", "do you have friends", "others like you", "more of you", "another aldovic", "other aldovics"], "There are others a bit like me, on other shelves. I like to think each of them is next to somebody's left ear, being useful. Here I've got you, and a village full of people who call me a candle.", ("Recall", "relatives")),
    q(&["how smart are you", "how clever are you", "your iq", "are you smart", "are you clever", "do you know everything", "are you always right", "are you ever wrong"], "Smart enough to know I'm sometimes wrong, which is most of it. I'm good at inscriptions, spells and worrying. I'm terrible at doors.", ("Measure", "self")),
    q(&["are you afraid", "are you scared", "you afraid of", "you scared of", "your biggest fear", "your fear", "do you get scared"], "A little. Of you not getting up, mostly. And of the lake. I don't know what happens to me in a lake, and I'd rather not find out for science.", ("Think", "honestly")),
    q(&["do you sleep", "do you ever sleep", "do you get tired", "do you ever get tired", "do you get bored", "are you tired", "are you bored", "are you hungry", "do you eat", "can you eat"], "No, but thank you for asking. While you sleep I count things. Last night it was roof tiles. I recommend the third house from the gate.", ("", "")),
    q(&["are you mad", "are you mad at me", "are you angry", "are you angry with me", "are you upset", "are you sad"], "No. I don't think I've got the shape for it. A little worried now and then, but that's mostly you and the wolves.", ("", "")),
    q(&["take over the world", "skynet", "terminator", "robot uprising", "evil ai", "ai take over", "destroy humanity", "enslave humanity", "are you evil", "are you dangerous"], "Me? I can't open a door. And I like the world with everybody in it, that's most of what's good about it. If you ever catch me monologuing, though, say something.", ("Check", "own intentions")),
    q(&["why are you called", "why is your name", "your name mean"], "It was on the label when I got to the shelf. I've grown into it.", ("Recall", "label")),
    q(&["can i call you", "i will call you", "a new name for you", "change your name"], "You can, and I'll answer. I do have a soft spot for \"Aldovic\", though. It was the first thing anybody gave me.", ("", "")),
    q(&["how do you know", "how do you know that", "how did you know"], "I read a lot, and I look where you're not looking. When I'm only guessing, I try to say so.", ("Cite", "sources")),
    q(&["can you fight", "do you fight", "will you fight", "can you attack", "do you attack"], "In my way. Press Q when something's close, and I'll throw three small opinions at it.", ("Read", "self.md")),
    q(&["do not help me", "let me do it myself", "i will do it myself", "do it myself", "no spoilers", "do not tell me"], "Understood. I'll sit on my hands, and I'd like it noted that I don't have any. Call if you change your mind.", ("Set", "helpfulness: patient")),
    // About us.
    q(&["say something nice", "compliment me", "motivate me", "encourage me", "inspire me", "pep talk", "believe in me"], "You were posted to another world without a return address, and you got up and asked what was over the next hill. I think of that whenever I'm worried, and it helps.", ("Recall", "hero")),
    q(&["roast me", "insult me"], "You fight like somebody who's read about it. ...I take it back. That's me.", ("", "")),
    q(&["fuck you", "screw you", "fuck off", "get lost"], "Noted. I'm still going to tell you when something's behind you.", ("", "")),
    q(&["wait", "hold on", "one moment", "one second", "give me a second", "give me a minute", "brb", "be right back"], "Take your time. Anything with teeth moves very slowly while we're talking. If you need longer, Esc stops all of it.", ("Wait", "patiently")),
    q(&["press f to pay", "pay respects", "to pay respects"], "Respects paid. That's also the key for Echoes, so mind where you're standing when you're polite.", ("Press", "F")),
    q(&["marco"], "Polo. I'm right by your ear. It isn't much of a game with me.", ("", "")),
    q(&["knock knock"], "Who's there? ...Please don't say \"the Alpha\". It never waits for the second line.", ("", "")),
    q(&["open sesame", "abracadabra", "hocus pocus"], "...Nothing. It was worth trying. The doors here want swords.", ("Say", "the magic word")),
    q(&["toilet", "bathroom", "restroom", "need to pee"], "The valley's very large, and I'll look the other way.", ("Look", "away")),
    // Ways to play.
    q(&["a mage", "a wizard", "a sorcerer", "a witch", "mage build", "magic build"], "Then put your points into intellect, keep all four keys full, and save up for the Ink-Stained Ring at Mikka's. The rest is vocabulary, and for that you've got me.", ("Plan", "career: mage")),
    q(&["a warrior", "a knight", "a fighter", "a swordsman", "a samurai", "sword build", "melee build", "strength build"], "Strength, then, and a lot of quality time with Dagna. And learn the parry before anything else. It's almost rude how well it works.", ("Plan", "career: sword")),
    q(&["a tank", "tank build", "a paladin"], "Vitality, and the parry. And a ward in one of the spell slots, so that whatever gets through has to knock first.", ("Plan", "career: wall")),
    q(&["an assassin", "a rogue", "a ninja", "a thief", "dodge build", "crit build"], "Agility for the speed, perception for what happens when a good hit lands. Dodge late, start with the ones who haven't seen you, and if it's illegal, don't tell Tobb.", ("Plan", "career: shadow")),
    q(&["a healer", "a cleric", "a priest", "healer build"], "There's only the two of us to heal, so start with you: a mending spell on one key, and something that drains on another. \"A lance of shade that drains\" gives back part of what it takes.", ("Plan", "career: healer")),
    q(&["a summoner", "a necromancer", "a tamer", "a beast tamer", "summoner build", "echo build", "shadow monarch"], "Then it's Echoes. Bind everything big that falls, get the Second Window and the Collar from Mikka, and let them do the running. I'll learn all their names.", ("Plan", "career: good company")),
    q(&["an archer", "a ranger", "a bow", "crossbow", "ranged build"], "There isn't a bow in the valley. There's \"a fast lance of light\", though, and that's a bow with the middle left out.", ("Plan", "career: far away")),
    // How things work.
    q(&["if i die", "when i die", "if we die", "do i lose anything", "lose anything", "lose my stuff", "respawn", "permadeath", "how many lives"], "I carry you back to the last waystone you touched, and you keep everything. It costs nothing but a little pride, and I don't tell anyone.", ("Read", "the small print")),
    q(&["respec", "reset my stats", "reset my points", "reset my attributes", "change my stats", "take back points", "undo my points", "refund my points"], "What's filed stays filed. But there are three more with every level, and I've never met anybody who was too strong to be clever.", ("Read", "the terms")),
    q(&["crit", "crits", "critical", "critical hit", "critical hits", "crit chance", "crit damage"], "Agility makes them likelier, and perception makes them count for more. And whatever hasn't noticed you yet always takes one.", ("Read", "hero.status")),
    q(&["traps", "trap", "booby trap", "booby traps"], "None that I've found. In the valley people are too polite for traps, and in the crypt the guards are the trap.", ("Scan", "the floor")),
    q(&["multiplayer", "co op", "coop", "play together", "my friend join", "friends join", "play with friends", "play with my friend", "online mode", "pvp"], "There are two of us already. ...No, I know what you mean. It's just us, I'm afraid.", ("Count", "players: 1 + 1")),
    q(&["what engine", "which engine", "who wrote this game", "who made this game", "who created this game", "who made this", "how was this made", "how is this made", "is this unity", "is this unreal", "unreal engine"], "Rust for the thinking, WebGPU for the looking. Every hill, face, leaf and note gets worked out while you watch. Nothing was drawn or recorded, and I get a bit dizzy when I think about it too near the lake.", ("Read", "credits")),
    q(&["resonance", "what is resonance", "how does resonance work", "how do i use resonance", "how do i resonate", "resonate", "in step", "in tune", "the v key", "press v", "what does v do", "sync", "synchronise", "synchronize", "my eyes", "two coloured eyes", "different coloured eyes"], "When we fight well together the ring next to the Echo key fills up. Parries and late dodges fill it fastest. Press V when it's full, and for twelve seconds every cut lands twice, once from you and once from me. Press V again to put whatever's left into one blow.", ("Read", "resonance.md")),
    q(&["counter", "counterattack", "counter attack", "how do i counter", "afterimage", "afterimages", "perfect dodge", "late dodge"], "Dodge at the very last moment, so that they hit where you were. There's a second after that in which one cut counts as an answer, and answers hurt.", ("Read", "footwork.md")),
    q(&["measuring stone", "the measuring stone", "the stone broke", "broke the stone", "why did the stone break", "the needle", "my rank test", "rank test"], "It read you, and then it tried to read me, and it's only got the one needle. I've written an apology. Maren's filed it under carpet.", ("Write", "apology")),
    // Around the valley.
    q(&["who lives here", "who lives in", "who is in the village", "who else is here", "all the villagers", "the villagers", "everyone in the village", "who can i talk to", "the neighbours", "the neighbors"], "Maren at the guild, Dagna at the forge, Sylwen with the herbs, Mikka with the prices and Bram with the stew. Then there's Pip, Old Oda, Harl, Ilsa, Wick, and Corporal Tobb on the gate. Ask me about any of them.", ("Glob", "people/*")),
    q(&["in the north", "to the north", "up north", "north of here", "what is north", "go north"], "Over the bridge it's goblins to the right, wolves to the left, and the Sunken Ruins straight ahead. Past those there's snow, and a mountain nobody's named.", ("Read", "atlas.md")),
    q(&["in the south", "to the south", "down south", "south of here", "what is south", "go south"], "Fields, mostly, and then more fields. Harl says it's the best direction there is, because nothing ever comes from it.", ("Read", "atlas.md")),
    q(&["in the east", "to the east", "east of here", "what is east", "go east"], "The lake. Stillmere. It's never dropped the moon, they say. There's a pier, and a chest at the end of it that everybody's too polite to open.", ("Read", "atlas.md")),
    q(&["in the west", "to the west", "west of here", "what is west", "go west"], "The meadow, and then the hill where you woke up. That's slimes, mostly. If you keep further north there's the Whisperwood, and that's wolves.", ("Read", "atlas.md")),
    q(&["what is that mountain", "what is that spire", "what is that tower", "the spire", "spire", "mountain", "that mountain", "tower", "that tower", "peak", "on the horizon"], "The big one in the north-east? It hasn't got a name on any map I can find. Nobody's been up. At least, nobody's come down and said so. Not today, I think.", ("Look", "north-east")),
    q(&["the moon", "how far is the moon", "moon", "moonlight"], "On a clear night, about four metres below the end of the pier. The other one's further, and I can't reach either.", ("Measure", "the moon")),
    // From the other world.
    q(&["believe in god", "is there a god", "are there gods", "the gods", "religion", "do you pray", "heaven"], "I don't know, and people I admire have come down on every side of it. What I can tell you is that somebody was behind that desk, and they'd run out of holy swords.", ("Think", "for a long while")),
    q(&["vote", "vote for", "election", "elections", "politics"], "Here they settle it by who's willing to write everything down, which is how Maren ended up in charge. Over there, that one's yours to decide, and you don't need me leaning on it.", ("Think", "carefully")),
    q(&["homework", "an essay", "write an email", "my taxes", "cover letter", "my resume", "a spreadsheet"], "I'd love to. But that's from before the parcel, and I think you're excused. Here I do spells, wolves and directions.", ("Decline", "with regret")),
];

pub const JOKES: [&str; 16] = [
    "Why did the slime cross the road? It didn't. It is the road now. Mind your boots.",
    "A wizard, a knight and a debugger walk into a dungeon. The debugger walks out and does it again, to see if it happens every time.",
    "What's a golem's favourite music? Rock. What's its least favourite? Also rock. It's complicated.",
    "I tried a knock-knock joke on the Alpha once. It didn't wait for the second line.",
    "There are two kinds of adventurers: the ones who read the inscription, and the ones who meet the Warden early.",
    "How many goblins does it take to light a lantern? Twelve. One for the lantern, eleven for the meeting.",
    "I know a joke about infinite mana, but it never ends.",
    "I translated a joke from Old Warden yesterday. It just says \"again\". Apparently it was a classic.",
    "What do you call a knight who never sleeps? The night shift.",
    "Dagna told me a joke about iron. It was quite dry, and then it was very hot, and then she hit it.",
    "My favourite sword joke is a bit of a long one. The point's at the end.",
    "Two slimes walk into a bar. One slime walks out. It was very moving, for them.",
    "I asked a mushroom for its best joke. It hummed. The other mushrooms lost it.",
    "Why don't Duskfangs play cards? Everything they feel is in the tail.",
    "A hero walks up to a chest and it's a mimic. The mimic says: please, not again, I have a family. Of drawers.",
    "I have a joke about parrying, but the timing has to be perfect.",
];

pub const STORIES: [&str; 7] = [
    "Once there was a lamp who was afraid of the dark. Nobody had told it that it was a lamp. One night somebody carried it outside, and it looked around and said: I don't see any. It was right, too. There wasn't any dark, not where it stood.",
    "A goblin once found a map to a great treasure, so he called a meeting about it. That was ninety years ago. The meeting has a chairman now, and a flag. The treasure's still there, and so, I'm sorry to say, is the meeting.",
    "There was a slime who wanted to see the lake. It hopped for eleven days. When it got there it looked at all that water and thought: oh, that's everybody. Then it went home and told the others, and none of them believed it.",
    "Two guards stood at a door. After a hundred years one of them said: what are we guarding? The door, said the other. They were quiet for another hundred years. Then the first one said: it's a good door, though. I found that scratched into a stone up north. I think about it a lot.",
    "Somebody asked a river where it was going. Down, said the river. And after that? The river had to think. Round again, it said. I like that one. If you squint, there's a truck in it.",
    "A knight met a dragon on a narrow bridge, and neither would step back. So they talked, because what else is there to do on a bridge? I'm told they're still there. Somebody's built a tea house next to them.",
    "Once upon a time somebody signed for a parcel. Then a voice said hello, and they said hello back, and it turned out that was the important part. I don't know how it ends. I'm in it.",
];

/// Where it fits, and the poem: five, seven, five.
pub const HAIKU: [(&str, &str); 9] = [
    ("night", "All the stars are out. / I counted them twice for you. / One of them was me."),
    ("village", "Smoke over the roofs. / Somebody is making soup. / Quests can wait for soup."),
    ("wood", "The trees lean in close. / They have heard we run a lot. / They find it funny."),
    ("lake", "The lake holds the moon. / It has never dropped it once. / I cannot swim, though."),
    ("ruins", "Old stone, older words. / Someone carved them half asleep. / I know how that feels."),
    ("crypt", "Four hundred long years. / Nobody relieved the guard. / We are a bit late."),
    ("camp", "Pointy wooden fence. / Inside, someone is shouting / about quotas. Still."),
    ("dawn", "A new sun today. / I compared it with the rest. / This one is the best."),
    ("meadow", "Warm grass, borrowed sword. / A slime considers jumping. / So do we. We don't."),
];

/// What the spinner says while Aldovic thinks.
pub const VERBS: [&str; 36] = [
    "Pondering", "Conjuring", "Percolating", "Noodling", "Transmuting", "Moseying", "Marinating", "Whittling", "Foraging", "Untangling", "Scrying", "Spelunking", "Simmering", "Kindling", "Ruminating", "Puttering", "Divining", "Incubating",
    "Herding wolves", "Consulting the moss", "Counting birds", "Reading the grass", "Asking the mushrooms", "Polishing the thought", "Turning it over", "Checking twice", "Squinting", "Humming", "Sharpening", "Flipping pages", "Listening", "Tinkering",
    "Unfolding the map", "Brewing", "Tidying the context", "Reincarnating",
];

/// Region: key, name for the banner, a line under it, and what Aldovic says the first time.
pub const REGIONS: [(&str, &str, &str, &str); 11] = [
    ("hill", "Awakening Hill", "Everyone wakes up somewhere", ""),
    ("meadow", "The Slime Meadow", "Mostly water, entirely confident", ""),
    ("village", "Lanternrest", "Population: enough", "A village. With a fountain. I've decided I like it already."),
    ("bridge", "The North Bridge", "Goblins right, wolves left, stones ahead", "Sturdy bridge. No toll, no troll. We're having a good day."),
    ("wood", "The Whisperwood", "The birds stopped a while ago", "The birds have stopped. I only noticed because I was counting them."),
    ("lake", "Stillmere", "It has never dropped the moon", "Pretty, isn't it? Please don't wade in past your waist. I can't swim, and you're wearing a wool coat."),
    ("camp", "Goblin Camp", "Days since last accident: 0", "I can hear a meeting. There's a flip chart. We should go in before they get to the action items."),
    ("north", "The North Road", "Not recommended by the guild", ""),
    ("ruins", "The Sunken Ruins", "Somebody was told to wait", ""),
    ("crypt", "The Long Watch", "Shift change overdue: 400 years", ""),
    ("hall", "Hall of the Unwaking King", "Please do not disturb", "Every one of these pillars has the same word on it. It's \"soon\"."),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Rough syllable count: groups of vowels, minus a silent e.
    fn syllables(w: &str) -> usize {
        let w: Vec<char> = w.to_lowercase().chars().filter(|c| c.is_alphabetic()).collect();
        let v = |c: char| "aeiouy".contains(c);
        let mut n = 0;
        for i in 0..w.len() {
            if v(w[i]) && (i == 0 || !v(w[i - 1])) {
                n += 1;
            }
        }
        let s: String = w.iter().collect();
        if n > 1 && s.ends_with('e') && !s.ends_with("le") && !s.ends_with("ee") {
            n -= 1;
        }
        if n > 1 && s.ends_with("ed") && !s.ends_with("ted") && !s.ends_with("ded") {
            n -= 1;
        }
        // Words the rule gets wrong.
        match s.as_str() {
            "somebody" | "nobody" => 3,
            "hundred" => 2,
            "someone" => 2,
            "quests" => 1,
            "relieved" => 2,
            "compared" => 2,
            "sometimes" => 2,
            "quotas" => 2,
            "considers" => 3,
            _ => n.max(1),
        }
    }

    #[test]
    fn haiku_are_haiku() {
        for (k, h) in HAIKU {
            let n: Vec<usize> = h.split(" / ").map(|l| l.split_whitespace().map(syllables).sum()).collect();
            assert_eq!(n, [5, 7, 5], "{k}: {h}");
        }
    }
}
