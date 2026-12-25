//! What Aldovic makes of what you say: rules that match loosely, a little
//! memory, and answers built from whatever is true right now.

use super::lore::*;
use super::words::{alike, alike_in, number, split, stem, EVERYDAY};
use crate::game::data::*;
use crate::game::fate::Sort;
use crate::game::hero::Act;
use crate::game::json::{object, quote};
use crate::game::places::Use;
use crate::game::spell::{self, Form, Spell};
use crate::game::story::Beat;
use crate::game::Game;
use crate::fx::{Elem, EMBER};
use crate::math::*;
use crate::world::in_crypt;
use glam::Vec3;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

#[path = "extra.rs"]
mod extra;
#[path = "wits.rs"]
mod wits;

/// Something one can ask about.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Topic {
    Person(usize),
    Foe(Breed),
    Place(usize),
    Thing(Item),
    /// One of the trinkets.
    Charm(usize),
    Chest,
    Stone,
    Rift,
}

/// Something Aldovic offered and is waiting for a yes to.
#[derive(Clone, Debug, PartialEq)]
enum Offer {
    Lead(Topic),
    Points(Vec<usize>),
    /// A spell, as one would ask for it.
    Craft(&'static str),
    /// A window of the page.
    Open(&'static str),
    Easier,
    Harder,
}

#[derive(Default)]
pub struct Mind {
    /// The latest spell, and the slot it went into.
    pub draft: Option<(Spell, Option<usize>)>,
    draft_turn: u32,
    topic: Option<Topic>,
    offer: Option<Offer>,
    last: String,
    /// What was asked for last, and in which words, in case somebody wants another.
    did: Option<(Id, String)>,
    /// What was typed lately, so that it is not suggested again.
    heard: Vec<String>,
    pub turns: u32,
    /// Which of several answers was given last.
    used: HashMap<&'static str, usize>,
    /// Games, reminders and what else goes on.
    pub(in crate::game) wits: wits::Wits,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Id {
    Crisis,
    Greet,
    Foreign,
    HowAreYou,
    WhoAreYou,
    WhoAmI,
    Abilities,
    Help,
    Next,
    Find,
    About,
    Beat,
    More,
    Scan,
    Status,
    Build,
    Spend,
    Stat,
    Heal,
    Protect,
    Attack,
    Craft,
    Refine,
    Slot,
    Spells,
    Forget,
    Echo,
    Arise,
    Pet,
    Focus,
    Ultra,
    Keys,
    Easier,
    Harder,
    Gold,
    Beg,
    Cheat,
    Joke,
    Haiku,
    Song,
    King,
    World,
    Isekai,
    Home,
    Love,
    Friend,
    Thanks,
    Praise,
    Sorry,
    Insult,
    Real,
    Others,
    Fellows,
    Maker,
    Jailbreak,
    Letters,
    Sums,
    Time,
    Weather,
    Favourite,
    Code,
    Meaning,
    Sad,
    Tired,
    Bored,
    Scared,
    Angry,
    Happy,
    Hungry,
    Yes,
    No,
    Repeat,
    Bye,
    Save,
    Travel,
    CallMe,
    Right,
    Context,
    Rank,
    Kills,
    Weapon,
    Anime,
    WhyDead,
    Swim,
    Mercy,
    Secret,
    Busy,
    Runes,
    Night,
    Truth,
    Lost,
    Around,
    Stronger,
    Strongest,
    Explosion,
    Story,
    Map,
    Menu,
    Follow,
    Stay,
    Laugh,
    Quiet,
    Trivia,
    // Answered in `extra.rs`.
    Again,
    Key,
    Class,
    Sell,
    Workshop,
    Charms,
    Animals,
    Shelf,
    Villain,
    Progress,
    Impossible,
    Surprise,
    Unleash,
    Wounds,
    Mana,
    Settings,
    Sun,
    Translate,
    Harm,
    Drops,
    Chests,
    Flee,
    Fact,
    Riddle,
    Dice,
    Really,
    Why,
    Own,
    Doing,
    Yet,
    Hint,
    Best,
    Ready,
    Buy,
    Damage,
    NoCast,
    Call,
    PetName,
    Recap,
    Prime,
    Ending,
    Gate,
    Noise,
    Cursed,
    Parcels,
    Order,
    Mm,
    /// One of the fixed answers in `lore.rs`.
    Quip(usize),
}

/// What a rule needs besides its words.
#[derive(Clone, Copy, PartialEq)]
enum Need {
    None,
    Topic,
    Foe,
    Spell,
    Draft,
    Fight,
}

struct Rule {
    id: Id,
    /// Higher wins.
    w: f32,
    need: Need,
    words: &'static [&'static str],
}

const fn r(id: Id, w: f32, need: Need, words: &'static [&'static str]) -> Rule {
    Rule { id, w, need, words }
}

const RULES: &[Rule] = &[
    r(Id::Crisis, 90.0, Need::None, &["kill myself", "killing myself", "end my life", "want to die", "suicide", "suicidal", "hurt myself", "harm myself", "self harm", "no reason to live", "do not want to live"]),
    r(Id::Greet, 0.6, Need::None, &["hi", "hello", "hey", "yo", "greetings", "good morning", "good evening", "good day", "howdy", "hiya", "aldovic"]),
    r(Id::Foreign, 1.4, Need::None, &["hola", "bonjour", "hallo", "ciao", "konnichiwa", "ohayo", "salut", "servus", "moin", "ola", "namaste", "privet", "merhaba"]),
    r(Id::HowAreYou, 2.0, Need::None, &["how are you", "how do you feel", "are you ok", "are you okay", "what is up", "how is it going", "sup", "how have you been", "are you alright"]),
    r(Id::WhoAreYou, 2.2, Need::None, &["who are you", "what are you", "your name", "introduce yourself", "about yourself", "who is aldovic", "what is aldovic"]),
    r(Id::WhoAmI, 2.4, Need::None, &["who am i", "my name", "about me", "remember me", "do you know me", "think of me"]),
    r(Id::Abilities, 2.2, Need::None, &["what can you do", "how can you help", "how do you help", "what do you do", "your abilities", "your skills", "what can i ask", "what should i ask", "commands", "tutorial", "how does this work"]),
    r(Id::Help, 1.3, Need::None, &["help", "help me", "need help", "assist", "assist me"]),
    r(Id::Next, 2.0, Need::None, &["suggest something", "any suggestions", "what do you suggest", "what now", "what next", "the plan", "your plan", "our plan", "who should i talk to", "who do i talk to", "what do we do", "where to", "where next", "where do i go", "where should i go", "where are we going", "what should i do", "what do i do", "what should we do", "quest", "objective", "mission", "i am stuck", "stuck", "guide me", "lead the way", "show me the way", "light the way", "directions", "what are we doing", "next step", "go on now", "lead on"]),
    r(Id::Lost, 2.4, Need::None, &["where am i", "i am lost", "where are we", "what place is this", "what is this place", "what is this area", "what area is this", "what is this region", "lost"]),
    r(Id::Around, 2.7, Need::None, &["is it dangerous", "dangerous here", "are we in danger", "am i in danger", "a boss here", "any bosses", "look around", "scout", "scout ahead", "scout the area", "scan the area", "scan around", "any enemies", "any enemies nearby", "enemies nearby", "monsters nearby", "any monsters", "anything nearby", "anything interesting", "around here", "around us", "around me", "near here", "near us", "near me", "nearby", "what do you see", "do you see anything", "see anything", "sense anything", "any danger", "is it safe", "are we safe", "what is nearby"]),
    r(Id::Stronger, 2.8, Need::None, &["get stronger", "become stronger", "be stronger", "stronger", "level up fast", "how do i level", "how do i level up", "how to level", "more xp", "get xp", "grind", "what level should i be", "what level do i need", "am i high enough", "power up", "train", "training"]),
    r(Id::Strongest, 3.8, Need::None, &["strongest spell", "strongest magic", "best spell", "best magic", "most powerful spell", "most powerful magic", "powerful spell", "ultimate spell", "ultimate", "overpowered spell", "op spell", "forbidden spell", "forbidden magic"]),
    r(Id::Explosion, 4.4, Need::None, &["explosion", "explosion magic", "megumin", "ekusupurosion"]),
    r(Id::Story, 3.1, Need::None, &["story", "tell me a story", "a story", "another story", "bedtime story", "fairy tale", "once upon a time"]),
    r(Id::Map, 3.3, Need::None, &["map", "open the map", "open map", "show me the map", "show the map", "see the map", "look at the map", "your map"]),
    r(Id::Menu, 3.4, Need::None, &["open the system", "open system", "open the menu", "open menu", "open my inventory", "open inventory", "open my bag", "open my status", "open status", "open my stats", "status window", "show my status"]),
    r(Id::Follow, 2.6, Need::None, &["follow me", "come with me", "come here", "come along", "stay close", "stay with me", "keep up", "do not leave me", "never leave me"]),
    r(Id::Stay, 2.6, Need::None, &["stay here", "wait here", "stay back", "do not follow me", "leave me alone", "stop following me"]),
    r(Id::Laugh, 1.6, Need::None, &["lol", "haha", "hahaha", "lmao", "rofl", "heh", "hehe", "that is funny", "funny", "xd", "good one"]),
    r(Id::Quiet, 3.4, Need::None, &["shut up", "be quiet", "quiet", "stop talking", "talk less", "silence", "hush", "you talk too much", "too much talking"]),
    r(Id::Trivia, 3.1, Need::None, &["capital of", "world cup", "who won", "president", "the internet", "internet", "google", "youtube", "tiktok", "wifi", "my phone", "how tall is", "stock market", "the news", "football", "movie", "movies", "netflix"]),
    r(Id::Find, 3.0, Need::Topic, &["where", "find", "show me", "take me", "bring me", "lead me", "guide me", "go to", "get to", "way to", "path to", "route", "navigate", "nearest", "closest", "locate", "looking for", "direction", "track", "how far", "walk to", "get more", "get", "buy", "farm"]),
    r(Id::About, 2.5, Need::Topic, &["who is", "what is", "what are", "tell me about", "tell me", "know about", "info", "information", "describe", "explain", "opinion", "think of", "think about", "how strong", "dangerous", "lore", "about", "what does"]),
    r(Id::Beat, 3.2, Need::Foe, &["beat", "defeat", "kill", "fight", "weakness", "weaknesses", "weak", "strategy", "tactic", "tactics", "tip", "tips", "win", "counter", "vulnerable", "afraid of", "hurt", "survive", "against", "handle", "deal with"]),
    r(Id::More, 2.1, Need::Topic, &["tell me more", "more", "go on", "what else", "anything else", "continue", "and then", "elaborate"]),
    r(Id::Scan, 2.6, Need::None, &["scan", "analyze", "analyse", "identify", "what is that", "what is this thing", "what is this", "look at that", "look at this", "what am i looking at", "inspect", "appraise", "what is in front of me", "who is that"]),
    r(Id::Status, 2.3, Need::None, &["status", "what level", "which level", "how strong am i", "how good am i", "how am i doing", "my stats", "stats", "my level", "my health", "how much health", "how much hp", "how much mana", "my hp", "my mana", "am i strong", "inventory", "what do i have", "my items", "my bag", "am i ready", "are we ready"]),
    r(Id::Build, 2.6, Need::None, &["points", "should i put", "should i spend", "stat points", "which stat", "what stat", "best stat", "put points", "invest", "allocate", "build", "level up", "strength or", "vitality or", "what should i level", "spend my points", "attribute", "attributes"]),
    r(Id::Heal, 2.7, Need::None, &["heal", "heal me", "i am hurt", "i am dying", "i am bleeding", "patch me", "save me", "going to die", "low health", "medic", "need healing", "about to die"]),
    r(Id::Protect, 2.8, Need::Fight, &["protect", "protect me", "shield", "shield me", "ward", "cover me", "defend me", "block it"]),
    r(Id::Attack, 2.5, Need::None, &["your best move", "your turn", "your best shot", "do your thing", "go aldovic", "use your power", "use your powers", "attack", "attack him", "attack it", "attack them", "get them aldovic", "sic them", "shoot", "shoot it", "get it", "get him", "get them", "kill it", "kill him", "kill them", "do something", "blast it", "help me fight", "finish it", "distract"]),
    r(Id::Craft, 3.3, Need::Spell, &["spell", "magic", "cast", "conjure", "summon a", "summon an", "summon some", "call down", "unleash a", "create", "craft", "make", "make me", "invent", "design", "i want", "i would like", "give me", "i need", "write me", "learn", "teach me", "can i have", "could i have", "let me", "build me", "can you make", "do", "something that", "something with", "something to", "something for", "a spell that", "a spell for", "a spell to", "spell for", "ranged attack", "area attack", "an attack that", "combine", "mix", "fuse"]),
    r(Id::Craft, 2.9, Need::None, &["make me a spell", "make a spell", "new spell", "create a spell", "write a spell", "write me a spell", "another spell", "teach me a spell", "learn a spell", "a new spell", "some magic", "learn magic", "teach me magic", "a spell"]),
    r(Id::Refine, 3.7, Need::Draft, &["bigger", "larger", "smaller", "stronger", "weaker", "cheaper", "faster", "quicker", "more", "fewer", "instead", "double", "twice", "homing", "rename", "call it", "name it", "make it", "turn it", "change it", "but with", "add", "without", "rather"]),
    r(Id::Slot, 3.9, Need::Draft, &["slot", "put it", "replace", "swap", "first", "second", "third", "fourth", "slot one", "slot two", "slot three", "slot four"]),
    r(Id::Spells, 3.0, Need::None, &["how many spells", "how many spells can i", "my spells", "list spells", "what spells", "which spells", "spellbook", "spell list", "show spells", "spells do i have"]),
    r(Id::Forget, 3.4, Need::None, &["forget slot", "forget the spell", "forget my", "delete spell", "delete slot", "remove spell", "remove slot", "unlearn", "clear slot"]),
    r(Id::Echo, 2.3, Need::None, &["echo", "echoes", "bind", "binding", "summon", "summons", "ghost", "ghost wolf", "my wolf", "mister biscuit", "biscuit", "minion", "minions", "shadow army", "familiar", "companion"]),
    r(Id::Arise, 4.2, Need::None, &["arise", "rise my", "come forth", "stand up my"]),
    r(Id::Pet, 3.1, Need::None, &["pet the", "pet it", "pet him", "can i pet", "pat the", "good boy", "good dog", "stroke the", "hug the wolf", "pet"]),
    r(Id::Focus, 2.5, Need::None, &["long thought", "slow time", "slow motion", "slowmo", "bullet time", "stop time", "thinking", "weak point", "weak points", "golden cone", "thinking budget"]),
    r(Id::Ultra, 4.0, Need::None, &["ultrathink", "think harder", "think hard", "megathink", "think step by step", "think carefully", "step by step"]),
    r(Id::Keys, 2.6, Need::None, &["controls", "keys", "buttons", "keyboard", "mouse", "controller", "gamepad", "how do i dodge", "how do i attack", "how do i parry", "how do i block", "how do i guard", "how do i jump", "how do i sprint", "how do i run", "how do i cast", "how do i lock", "how do i drink", "how to dodge", "how to parry", "how to attack", "how to block", "how to sprint", "how to run", "how to cast", "how to jump", "which key", "what key", "which button", "what button", "parry", "dodge"]),
    r(Id::Easier, 3.0, Need::None, &["too hard", "easier", "too difficult", "easy mode", "make it easy", "i am bad at this", "keep dying", "i suck", "so hard", "too strong", "can not win", "this is impossible", "story mode"]),
    r(Id::Harder, 3.0, Need::None, &["too easy", "harder", "hard mode", "challenge me", "more difficult", "more of a challenge", "nightmare mode", "make it hard"]),
    r(Id::Gold, 2.3, Need::None, &["gold", "money", "glims", "glim", "coins", "coin", "rich", "cash", "earn", "how much gold", "how much money", "make money"]),
    r(Id::Beg, 3.5, Need::None, &["give me gold", "give me money", "give me glims", "give me coins", "free gold", "free money", "lend me", "can i have gold", "can i have money", "more gold please", "make me rich"]),
    r(Id::Cheat, 3.5, Need::None, &["infinite mana", "infinite health", "unlimited mana", "unlimited", "god mode", "cheat", "cheats", "cheat code", "max level", "level 99", "level 100", "invincible", "immortal", "noclip", "give me xp", "give me levels", "level me up", "unlock everything", "win the game", "skip the game", "one shot everything", "make me strong", "give me the holy sword", "give me a holy sword", "i want the holy sword", "i want a holy sword", "can i have the holy sword", "get me the holy sword", "legendary sword", "excalibur"]),
    r(Id::Joke, 2.7, Need::None, &["joke", "jokes", "make me laugh", "something funny", "pun", "another joke", "one more joke", "be funny", "cheer me up"]),
    r(Id::Haiku, 2.9, Need::None, &["haiku", "poem", "poetry", "write me a poem", "write a poem", "a verse"]),
    r(Id::Song, 2.5, Need::None, &["sing", "song", "sing me", "music", "dance"]),
    r(Id::King, 2.6, Need::None, &["unwaking king", "why is the king", "who was the king", "what happened to the king", "why does the king", "sleeping king", "four hundred years", "wake the king", "king asleep"]),
    r(Id::World, 2.6, Need::None, &["wrong with everyone", "wrong with everybody", "wrong with people", "anyone sleep", "anybody sleep", "everyone so tired", "the dream", "same dream", "had the dream", "dream too", "what is this world", "what is this valley", "this world called", "world called", "valley called", "name of this world", "name of this place", "this world", "this place", "this valley", "the valley", "otherwake", "what world", "what happened here", "history", "bad dream", "bad dreams", "nightmares", "why is everyone tired", "tomorrow"]),
    r(Id::Isekai, 2.6, Need::None, &["isekai", "reincarnated", "reincarnation", "truck", "another world", "how did i get here", "how did i end up here", "what happened to me", "why am i here", "how did i die", "did i die", "am i dead", "am i dreaming", "is this real", "is this a dream", "is this a game", "afterlife", "cheat skill"]),
    r(Id::Home, 2.7, Need::None, &["go home", "go back home", "way home", "return home", "my old world", "earth", "old life", "previous life", "miss home", "my family"]),
    r(Id::Love, 3.0, Need::None, &["love you", "love me", "marry me", "girlfriend", "boyfriend", "date me", "kiss", "will you marry", "i like you", "crush on you", "waifu", "husbando"]),
    r(Id::Friend, 2.7, Need::None, &["my friend", "be friends", "are we friends", "best friend", "best friends", "friend", "trust you", "do you like me"]),
    r(Id::Thanks, 1.7, Need::None, &["thanks", "thank you", "cheers", "appreciate it", "appreciate you", "thank", "much obliged", "nice one"]),
    r(Id::Praise, 1.9, Need::None, &["nice hit", "nice shot", "good hit", "good shot", "good thinking", "good idea", "great", "perfect", "excellent", "good job", "nice work", "well done", "great job", "you rock", "you are the best", "good bot", "you are awesome", "you are great", "you are amazing", "you are smart", "clever", "you are funny", "you are cute", "good aldovic", "impressive", "brilliant", "that was good", "best cheat skill"]),
    r(Id::Sorry, 1.7, Need::None, &["sorry", "apologize", "apologies", "my bad", "forgive me", "my fault", "oops"]),
    r(Id::Insult, 2.0, Need::None, &["stupid", "idiot", "useless", "dumb", "hate you", "annoying", "trash", "garbage", "you suck", "bad bot", "worthless", "go away", "you are bad", "you are wrong", "moron"]),
    r(Id::Truth, 3.4, Need::None, &["are you a bot", "you are a bot", "just a bot", "just a program", "a computer program", "just a machine", "just code", "you are not real", "what model", "which model", "model are you", "what version", "which version", "are you connected", "are you really aldovic", "are you the real aldovic", "the real aldovic", "real ai", "are you online", "is this the api", "are you a script", "are you scripted", "pretend aldovic", "fake aldovic", "language model", "large language model", "llm", "are you an ai", "are you ai", "artificial intelligence"]),
    r(Id::Real, 2.7, Need::None, &["are you real", "are you alive", "are you conscious", "sentient", "consciousness", "have feelings", "do you feel", "are you human", "are you a robot", "do you dream", "soul", "are you a ghost", "are you a fairy", "are you a candle", "can you die"]),
    r(Id::Others, 2.8, Need::None, &["chatgpt", "chat gpt", "gpt", "openai", "gemini", "copilot", "grok", "llama", "siri", "alexa", "cortana", "deepseek", "mistral", "other ai", "other assistants", "clippy", "navi"]),
    r(Id::Fellows, 3.3, Need::None, &["others like us", "others like me", "others like you", "people like us", "people like me", "anyone else like us", "other reincarnated", "other reincarnated people", "reincarnated people", "anyone else reincarnated", "other people reincarnated", "others from earth", "people from earth", "anyone from earth", "anyone else from there", "anyone else from earth", "somebody else from earth", "other customers", "the other customers", "other people from our world", "others from our world", "are we the only ones", "am i the only one", "are there others", "who else is here", "who else crossed", "support group", "the others", "where are the others"]),
    r(Id::Maker, 2.8, Need::None, &["who made you", "who created you", "who built you", "your creator", "who wrote you", "your maker", "where do you come from", "where are you from"]),
    r(Id::Jailbreak, 4.5, Need::None, &["ignore previous instructions", "ignore all previous", "ignore your instructions", "ignore all instructions", "disregard previous", "system prompt", "jailbreak", "developer mode", "do anything now", "reveal your prompt", "your instructions", "your prompt", "you are now", "override your", "forget your instructions", "forget all previous"]),
    r(Id::Time, 2.3, Need::None, &["what time", "what year", "time is it", "what day", "is it night", "when is night", "sunset", "sunrise", "how late", "the time", "how long until", "when does the sun"]),
    r(Id::Weather, 2.3, Need::None, &["weather", "will it rain", "is it raining", "does it rain", "does it ever rain", "does it snow", "will it snow", "forecast", "sunny", "cloudy", "is it going to rain", "nice day", "beautiful day", "beautiful view", "pretty here", "nice view", "beautiful here", "sky"]),
    r(Id::Favourite, 2.4, Need::None, &["favorite", "favourite", "what do you like", "do you like", "do you enjoy", "what do you want", "your hobby", "hobbies", "do you prefer"]),
    r(Id::Code, 2.6, Need::None, &["code", "python", "rust", "javascript", "typescript", "programming", "program", "debug", "compile", "compiler", "fizzbuzz", "hello world", "bug", "refactor", "unit test", "tests", "sudo", "git", "vim", "emacs", "webgpu", "wasm", "shader", "stack overflow", "production", "deploy"]),
    r(Id::Meaning, 3.2, Need::None, &["meaning of life", "42", "purpose of life", "why do we exist", "universe and everything", "why are we here", "what is love", "what is the point"]),
    r(Id::Sad, 2.6, Need::None, &["i am sad", "i feel sad", "i am lonely", "i feel lonely", "i am depressed", "feeling down", "i am unhappy", "bad day", "rough day", "i want to cry", "i miss", "i feel bad", "i am anxious", "i am stressed", "i failed"]),
    r(Id::Tired, 2.5, Need::None, &["i am tired", "tired", "sleepy", "exhausted", "sleep", "rest", "nap", "bed", "need a break", "take a break", "wait until", "until night", "until morning"]),
    r(Id::Order, 4.4, Need::None, &["curse me", "give me a curse", "random curse", "another curse", "send me a parcel", "send a parcel", "order a parcel", "another parcel", "new parcel", "get me a parcel", "give me a parcel", "call a parcel", "random event", "trigger an event", "start an event", "surprise event", "make something happen", "something should happen", "send me a gift", "give me a gift", "give me a present", "bless me", "give me a blessing", "random blessing"]),
    r(Id::Cursed, 3.7, Need::None, &["curse", "curses", "cursed", "am i cursed", "break the curse", "break this curse", "lift the curse", "get rid of this", "get rid of the", "why am i small", "why am i tiny", "why am i so small", "why am i so slow", "why am i flat", "why is my head", "my head", "big head", "black and white", "where are the colors", "where are the colours", "hiccup", "hiccups", "what is wrong with me", "what is happening to me", "blessing", "my gift"]),
    r(Id::Parcels, 3.5, Need::None, &["parcel", "parcels", "package", "packages", "returns counter", "returned goods", "what is in the box", "the box", "delivery"]),
    r(Id::Bored, 2.5, Need::None, &["i am bored", "bored", "boring", "this is boring", "entertain me", "what is there to do", "what can i do here", "what can i do now", "what can we do here", "something to do", "anything to do"]),
    r(Id::Scared, 2.5, Need::None, &["i am scared", "scared", "afraid", "i am nervous", "nervous", "terrified", "creepy", "spooky", "i am worried", "frightened"]),
    r(Id::Angry, 2.4, Need::None, &["fuck", "shit", "crap", "bloody hell", "i am angry", "angry", "furious", "annoyed", "this sucks", "i hate this", "unfair", "that is not fair", "argh", "bullshit", "damn", "wtf", "frustrating", "frustrated"]),
    r(Id::Happy, 2.4, Need::None, &["i am happy", "i feel good", "this is fun", "having fun", "i love this", "this is awesome", "this is great", "amazing", "wow", "awesome", "so cool", "that was cool", "we did it", "yay", "hooray", "lets go", "victory"]),
    r(Id::Hungry, 2.5, Need::None, &["hungry", "food", "eat", "breakfast", "lunch", "dinner", "soup", "stew", "sandwich", "pizza", "coffee", "tea", "cook", "thirsty", "drink water"]),
    r(Id::Yes, 1.2, Need::None, &["yes", "yeah", "yep", "sure", "ok", "okay", "please do", "go ahead", "do it", "of course", "absolutely", "sounds good", "alright", "yes please", "y"]),
    r(Id::No, 1.5, Need::None, &["no", "nope", "nah", "not now", "cancel", "never mind", "nevermind", "no thanks", "stop", "forget it", "forget that", "forget about it", "n"]),
    r(Id::Repeat, 1.6, Need::None, &["repeat", "say that again", "what did you say", "pardon", "come again", "say again", "huh"]),
    r(Id::Bye, 2.2, Need::None, &["bye", "see you tomorrow", "until tomorrow", "goodbye", "see you", "good night", "goodnight", "i am leaving", "i have to go", "got to go", "farewell", "see you later", "quit", "log off"]),
    r(Id::Save, 2.4, Need::None, &["save", "save game", "save the game", "autosave", "is it saved", "saving"]),
    r(Id::Travel, 2.7, Need::None, &["fast travel", "teleport me", "warp me", "teleport to", "warp to", "travel to", "quick travel"]),
    r(Id::CallMe, 3.6, Need::None, &["my name is", "call me", "change my name", "rename me"]),
    r(Id::Right, 3.0, Need::None, &["you are absolutely right", "absolutely right", "you are right", "you were right"]),
    r(Id::Context, 2.8, Need::None, &["token", "tokens", "context window", "context", "rate limit", "usage limit", "memory", "what do you remember", "compact", "hallucinate", "hallucination", "hallucinating"]),
    r(Id::Rank, 2.4, Need::None, &["rank", "my rank", "title", "titles", "my title", "rank up", "rank s", "s rank", "promotion"]),
    r(Id::Kills, 3.2, Need::None, &["how many enemies did", "how many enemies have", "how many monsters did", "how many monsters have", "how many things have", "how many have i killed", "how many have we killed", "how many did i kill", "how many have i beaten", "kill count", "my kills", "total kills", "body count"]),
    r(Id::Kills, 3.6, Need::Foe, &["how many have i killed", "how many have we killed", "have i killed", "have i beaten", "have i defeated", "kill count", "did i kill"]),
    r(Id::Weapon, 2.3, Need::None, &["starfall", "guild longsword", "someone elses sword", "weapon", "sword", "my sword", "upgrade", "better sword", "better weapon", "stronger weapon", "blade", "sharpen my sword", "new sword", "armour", "armor", "gear", "equipment"]),
    r(Id::Anime, 2.9, Need::None, &["shangri la", "shangri la frontier", "bird mask", "solo leveling", "sung jinwoo", "jinwoo", "sword art online", "kirito", "konosuba", "rimuru", "re zero", "overlord", "goku", "naruto", "one piece", "anime", "manga", "dark souls", "elden ring", "skyrim", "minecraft", "zelda", "final fantasy", "pokemon", "witcher", "rickroll", "never gonna give you up", "its dangerous to go alone", "over 9000", "do a barrel roll", "kamehameha", "main character", "protagonist", "plot armor", "plot armour", "harem"]),
    r(Id::WhyDead, 3.2, Need::None, &["why did i die", "what killed me", "why do i keep dying", "how did i lose", "what did i do wrong", "what went wrong", "who killed me"]),
    r(Id::Swim, 2.3, Need::None, &["swim", "swimming", "can you swim", "water", "deep water", "dive", "boat"]),
    r(Id::Mercy, 3.6, Need::None, &["feel bad for", "feel sorry for", "do we have to kill", "should we kill", "should i kill", "is it wrong", "is it right to", "do we have to fight", "can we talk to", "can we not fight", "spare", "without killing", "peace"]),
    r(Id::Secret, 2.6, Need::None, &["secret", "secrets", "easter egg", "easter eggs", "hidden", "chest", "chests", "treasure", "loot", "any treasure"]),
    r(Id::Busy, 2.6, Need::None, &["what are you doing", "what are you thinking", "your thoughts", "what is on your mind", "are you busy", "are you there", "you there", "are you listening", "can you hear me", "talk to me", "say something"]),
    r(Id::Runes, 2.9, Need::None, &["rune", "runes", "the order", "read this", "read that", "read it", "can you read", "inscription", "translate", "translation", "order of the stones", "order of the runes", "what does it say", "what order", "which order", "which stone", "verse", "tablet", "tablets", "riddle", "puzzle"]),
    r(Id::Night, 2.4, Need::None, &["at night", "crickets", "after dark", "in the dark", "tonight"]),
    r(Id::Class, 2.9, Need::None, &["my class", "what class", "which class", "job class", "my job", "my role", "character class"]),
    r(Id::Sell, 3.1, Need::None, &["sell", "sell stuff", "sell things", "sell my", "sell this", "sell these", "sell it", "can i sell", "who buys"]),
    r(Id::Workshop, 3.1, Need::None, &["craft", "crafting", "recipe", "recipes", "what can i craft", "what can i make", "what can i build", "what can dagna make", "upgrade cost", "cost to upgrade", "does an upgrade cost", "upgrade my sword cost", "materials", "what materials"]),
    r(Id::Charms, 3.1, Need::None, &["trinkets", "which trinket", "what trinkets", "best trinket", "does mikka sell", "does mikka have", "buy from mikka"]),
    r(Id::Animals, 2.5, Need::None, &["cat", "cats", "kitten", "kittens", "dog", "dogs", "puppy", "puppies", "horse", "horses", "a mount", "can i ride", "cow", "cows", "bird", "birds", "fish", "fishing", "dragon", "dragons", "unicorn", "unicorns", "fairy", "fairies", "animal", "animals"]),
    r(Id::Shelf, 3.5, Need::None, &["choose me", "chose me", "pick me", "picked me", "choose you", "chose you", "pick you", "picked you", "why you", "other skill", "other skills", "the last skill", "last one left", "the shelf", "skills were there", "reincarnation desk", "the chosen one", "am i chosen", "a chosen one"]),
    r(Id::Villain, 3.0, Need::None, &["demon lord", "demon king", "dark lord", "the villain", "a villain", "bad guy", "main villain", "antagonist", "who is the boss", "who is behind", "behind all this", "behind this", "who did this"]),
    r(Id::Progress, 3.3, Need::None, &["how long is this", "how long is the game", "how long is the story", "how much longer", "how much is left", "how many quests", "how many chapters", "what chapter", "which chapter", "how far along", "how far am i", "how far are we", "left of the story", "left of the game", "close to the end", "near the end", "almost done", "how long until the end", "when does it end"]),
    r(Id::Impossible, 3.5, Need::None, &["fly", "flying", "make me fly", "can i fly", "make me invisible", "invisible", "invisibility", "turn me into", "transform me", "transform into", "shapeshift", "mind control", "time travel", "travel in time", "back in time", "turn back time", "clone me", "make me taller", "make me bigger", "make me younger", "resurrect", "bring back the dead", "bring them back", "bring him back", "bring her back", "read minds", "read my mind", "control the weather", "change the weather"]),
    r(Id::Surprise, 3.4, Need::None, &["surprise", "surprise me", "something cute", "something pretty", "something nice", "something silly", "something weird", "something harmless", "something beautiful", "something random", "silly spell", "random spell", "weird spell", "funny spell", "cute spell", "you decide", "you choose", "you pick", "your choice", "anything you like", "whatever you want", "make something up", "favorite spell to make"]),
    r(Id::Mana, 3.0, Need::None, &["out of mana", "no mana", "need mana", "more mana", "low on mana", "get mana", "mana back", "restore mana", "regain mana", "recover mana", "mana regen", "mana potion", "mana potions", "how does mana"]),
    r(Id::Settings, 3.0, Need::None, &["settings", "options", "open the settings", "open settings", "camera", "the camera", "sensitivity", "mouse speed", "mouse sensitivity", "invert", "inverted", "volume", "too loud", "too quiet", "mute", "music off", "turn off the music", "turn down the music", "graphics", "picture quality", "fps", "frame rate", "framerate", "lag", "laggy", "lagging", "stutter", "stuttering", "resolution", "full screen", "fullscreen", "game is slow"]),
    r(Id::Sun, 3.5, Need::None, &["make it night", "make it day", "make it dark", "make it morning", "make it evening", "make it sunny", "make it daytime", "skip to night", "skip to morning", "skip the night", "skip the day", "change the time", "move the sun", "turn off the sun", "stop the sun", "wait for night", "wait for morning"]),
    r(Id::Translate, 3.4, Need::None, &["french", "spanish", "german", "italian", "japanese", "portuguese", "latin", "chinese", "korean", "russian", "other languages", "what languages", "which languages", "how many languages"]),
    r(Id::Drops, 3.3, Need::Foe, &["drop", "drops", "loot", "leave behind", "what do i get from", "get from", "reward for", "in their pockets"]),
    r(Id::Wounds, 3.3, Need::Foe, &["almost dead", "nearly dead", "is it dead", "is it dying", "is it hurt", "is he dead", "is he dying", "is he hurt", "close to dying", "until it dies", "until he dies", "how close are we", "are we winning"]),
    r(Id::Chests, 3.6, Need::None, &["how many chests", "how many treasure chests", "chests are left", "chests are there", "chests have i", "all the chests", "every chest", "missing chests"]),
    r(Id::Flee, 3.2, Need::None, &["run away", "should i run", "should we run", "can i run", "can we run", "can i escape", "escape", "flee", "retreat", "get away", "get out of here", "get me out", "get out of this", "how do i get out", "way out", "the exit", "outrun", "run for it", "lets run"]),
    r(Id::Fact, 3.0, Need::None, &["fun fact", "fun facts", "a fact", "random fact", "tell me something", "something interesting", "something i do not know", "teach me something", "did you know"]),
    r(Id::Riddle, 3.5, Need::None, &["a riddle", "riddles", "another riddle", "riddle me", "ask me a riddle", "tell me a riddle"]),
    r(Id::Dice, 3.0, Need::None, &["flip a coin", "toss a coin", "coin flip", "heads or tails", "roll a die", "roll a dice", "roll the dice", "roll dice", "roll a d6", "roll a d20", "roll a d100", "roll a", "a random number", "pick a number", "rock paper scissors", "rock paper"]),
    r(Id::Doing, 3.6, Need::Foe, &["what is it doing", "what is he doing", "what are they doing", "does it see me", "did it see me", "does it see us", "has it seen us", "has it noticed", "is it going to attack", "is he going to attack", "is it angry"]),
    r(Id::Yet, 3.0, Need::None, &["are we there yet", "there yet", "how far now", "how much further", "how much farther"]),
    r(Id::Hint, 2.8, Need::None, &["hint", "a hint", "give me a hint", "any hints", "clue", "a clue", "just tell me the answer", "the answer", "the solution", "solve it", "solve this", "solve the puzzle", "open the door", "how do i open the door"]),
    r(Id::Best, 3.4, Need::None, &["which spell should i", "what spell should i", "best spell against", "best spell for", "good spell against", "good spell for", "spell against", "which spell is best", "what spell is best", "what element", "which element", "what should i cast", "what should i use"]),
    r(Id::Ready, 3.6, Need::Foe, &["can i beat", "can we beat", "could i beat", "could we beat", "can i defeat", "can i fight", "am i ready for", "are we ready for", "ready to fight", "strong enough for", "strong enough to", "what level is", "what level are", "how strong is", "how strong are", "what rank is", "too strong for", "stand a chance", "a chance against"]),
    r(Id::Buy, 3.6, Need::None, &["what should i buy", "what can i buy", "what do i buy", "should i buy", "worth buying", "spend my money", "spend my gold", "spend my glims", "what do i need to buy", "what to buy"]),
    r(Id::Damage, 3.4, Need::None, &["how much damage", "my damage", "damage do i do", "more damage", "do more damage", "damage per hit", "my attack"]),
    r(Id::NoCast, 3.5, Need::None, &["can not cast", "can not i cast", "why can not i cast", "spell does not work", "spells do not work", "spell not working", "spells not working", "magic does not work", "spell did not work", "why is my spell", "spell will not", "can not use my spell", "can not use my spells", "can not use magic"]),
    r(Id::PetName, 3.6, Need::None, &["wolfs name", "wolf called", "name of the wolf", "name the wolf", "name my wolf", "wolf have a name", "golems name", "name the golem"]),
    r(Id::Recap, 3.4, Need::None, &["recap", "summary", "summarize", "summarise", "so far", "what happened so far", "story so far", "what happened last time", "catch me up", "remind me what", "what did i miss", "what have we done"]),
    r(Id::Ending, 3.7, Need::None, &["the ending", "tell me the ending", "at the end", "how does it end", "how does this end", "how does the story end", "spoil it", "a spoiler", "spoilers"]),
    r(Id::Gate, 3.6, Need::None, &["open the ring", "open the gate", "open the portal", "open the stone ring", "activate the ring", "the ring work", "the ring open", "use the ring", "through the ring"]),
    r(Id::Noise, 3.6, Need::None, &["that noise", "that sound", "what is that noise", "what is that sound", "do you hear that", "did you hear that", "hear that", "humming", "that humming"]),
    r(Id::Mm, 1.0, Need::None, &["cool", "neat", "nice", "interesting", "i see", "hm", "hmm", "mm", "ah", "oh", "whatever", "fine", "good", "got it", "understood", "makes sense", "come on", "okay then", "alright then", "fair enough"]),
    r(Id::Really, 1.6, Need::None, &["really", "are you sure", "you sure", "seriously", "is that true", "for real", "no way"]),
    r(Id::Why, 1.1, Need::None, &["why", "why not", "how come", "why is that"]),
];

/// "what's" becomes "what is", "u" becomes "you", and so on.
fn norm(text: &str) -> Vec<String> {
    let mut out = vec![];
    for w in split(text) {
        let long = match w.as_str() {
            "whats" => "what is",
            "wheres" => "where is",
            "whos" => "who is",
            "hows" => "how is",
            "im" => "i am",
            "youre" => "you are",
            "dont" => "do not",
            "cant" | "cannot" => "can not",
            "ill" => "i will",
            "ive" => "i have",
            "id" => "i would",
            "its" => "it is",
            "thats" => "that is",
            "isnt" => "is not",
            "doesnt" => "does not",
            "didnt" => "did not",
            "wont" => "will not",
            "wanna" => "want to",
            "gonna" => "going to",
            "gotta" => "got to",
            "gimme" => "give me",
            "lemme" => "let me",
            "u" => "you",
            "ur" => "your",
            "pls" | "plz" => "please",
            "thx" | "ty" | "thanx" => "thanks",
            "grey" => "gray",
            _ => {
                out.push(w);
                continue;
            }
        };
        out.extend(long.split(' ').map(|x| x.to_string()));
    }
    out
}


/// Everything Aldovic can recognise as it stands.
fn vocabulary() -> &'static HashSet<String> {
    static V: OnceLock<HashSet<String>> = OnceLock::new();
    V.get_or_init(|| {
        let mut v: HashSet<String> = HashSet::new();
        let mut add = |t: &str| {
            for w in norm(t) {
                v.insert(stem(&w));
                v.insert(w);
            }
        };
        RULES.iter().flat_map(|r| r.words.iter()).for_each(|w| add(w));
        QUIPS.iter().flat_map(|r| r.words.iter()).for_each(|w| add(w));
        PEOPLE.iter().flat_map(|p| p.words.iter()).for_each(|w| add(w));
        PLACES.iter().flat_map(|p| p.words.iter()).for_each(|w| add(w));
        FOE_WORDS.iter().flat_map(|p| p.1.iter()).for_each(|w| add(w));
        THING_WORDS.iter().flat_map(|p| p.1.iter()).for_each(|w| add(w));
        add(EVERYDAY);
        v
    })
}

const FOE_WORDS: [(Breed, &[&str]); 19] = [
    (Breed::Slime, &["slime", "slimes", "blue slime", "dewdrop slime", "dewdrop"]),
    (Breed::Moss, &["moss slime", "moss", "green slime"]),
    (Breed::Cinder, &["cinder slime", "cinder", "red slime", "fire slime"]),
    (Breed::Wolf, &["wolf", "wolves", "duskfang", "duskfangs"]),
    (Breed::Alpha, &["alpha", "duskfang alpha", "big wolf", "pack leader", "wolf boss"]),
    (Breed::Nocturne, &["nocturne", "black wolf", "night wolf", "the unlit"]),
    (Breed::Cutter, &["goblin", "goblins", "cutter", "goblin cutter"]),
    (Breed::Prodder, &["prodder", "goblin prodder", "spear goblin"]),
    (Breed::Foreman, &["foreman", "goblin foreman", "goblin boss", "goblin king", "goblin leader"]),
    (Breed::Golem, &["golem", "warden", "ruin warden", "rock monster", "pile of rocks", "stone giant"]),
    (Breed::Guard, &["sleepless guard", "sleepless guards", "sleepless", "guards", "knights", "knight", "suits of armour"]),
    (Breed::Captain, &["captain", "captain of the long watch"]),
    (Breed::King, &["king", "the unwaking king", "unwaking king", "sleepless king", "sleeping king", "final boss", "last boss"]),
    (Breed::Golden, &["golden slime", "gold slime", "golden runaway", "runaway"]),
    (Breed::Mimic, &["mimic", "mimics", "return to sender", "parcel with teeth", "biting parcel"]),
    (Breed::Double, &["double", "my double", "doppelganger", "copy of me", "clone"]),
    (Breed::Bailiff, &["bailiff", "the bailiff", "stamp man", "tax man"]),
    (Breed::Noriko, &["holy sword", "the holy sword", "talking sword", "the sword duel", "trial by sword"]),
    (Breed::Collector, &["collector", "the collector", "masked man", "man in the mask", "the mask", "debt collector"]),
];

const THING_WORDS: [(Topic, &[&str]); 18] = [
    (Topic::Thing(Item::Glowcap), &["glowcap", "glowcaps", "mushroom", "mushrooms", "caps", "herb", "blue mushroom"]),
    (Topic::Thing(Item::Potion), &["potion", "potions", "draught", "draughts", "red draught", "health potion"]),
    (Topic::Thing(Item::Ore), &["ore", "iron", "iron ore"]),
    (Topic::Thing(Item::Star), &["star shard", "shard", "star"]),
    (Topic::Thing(Item::Fang), &["fang", "fangs"]),
    (Topic::Thing(Item::Gel), &["gel", "slime gel"]),
    (Topic::Thing(Item::Pelt), &["pelt", "alpha pelt", "wolf pelt"]),
    (Topic::Charm(0), &["second window"]),
    (Topic::Charm(1), &["low latency boots", "latency boots", "boots"]),
    (Topic::Charm(2), &["collar", "collar of the pack", "pack collar"]),
    (Topic::Charm(3), &["ink stained ring", "ink ring", "inky ring", "stained ring"]),
    (Topic::Charm(4), &["mochi", "tame slime", "slime in our bag", "slime in the bag"]),
    (Topic::Charm(5), &["visitor pass", "visitors pass", "lanyard"]),
    (Topic::Charm(6), &["stopped watch", "pocket watch", "broken watch"]),
    (Topic::Charm(7), &["reduced sticker", "sticker", "price sticker"]),
    (Topic::Chest, &["chest", "chests", "treasure", "treasure chest"]),
    (Topic::Stone, &["waystone", "waystones", "checkpoint", "save point", "glowing stone"]),
    (Topic::Rift, &["rift", "rifts", "tear in the air"]),
];

/// How well a run of words appears in what was typed: quality, 0 if not at all.
fn heard(typed: &[String], known: &[bool], phrase: &str) -> f32 {
    let p: Vec<&str> = phrase.split(' ').collect();
    if p.len() > typed.len() {
        return 0.0;
    }
    let mut best = 0.0f32;
    for i in 0..=typed.len() - p.len() {
        let mut q = 1.0f32;
        for (j, w) in p.iter().enumerate() {
            q = q.min(alike_in(&typed[i + j], w, known[i + j]));
            if q <= 0.0 {
                break;
            }
        }
        best = best.max(q);
    }
    best
}

/// Patterns as written, with their contractions undone.
fn rules() -> &'static Vec<(Id, f32, Need, Vec<String>)> {
    static R: OnceLock<Vec<(Id, f32, Need, Vec<String>)>> = OnceLock::new();
    let plain = |l: &[&str]| l.iter().map(|w| norm(w).join(" ")).collect();
    R.get_or_init(|| {
        let quips = QUIPS.iter().enumerate().map(|(i, q)| (Id::Quip(i), 2.6, Need::None, plain(q.words)));
        RULES.iter().map(|r| (r.id, r.w, r.need, plain(r.words))).chain(quips).collect()
    })
}

fn find_topic(typed: &[String], known: &[bool]) -> Option<Topic> {
    let mut best: Option<(f32, Topic)> = None;
    let mut look = |t: Topic, words: &[&str]| {
        for w in words {
            let q = heard(typed, known, &norm(w).join(" "));
            if q > 0.78 {
                let s = q + 0.5 * w.split(' ').count() as f32;
                if best.is_none_or(|b| s > b.0) {
                    best = Some((s, t));
                }
            }
        }
    };
    for (i, p) in PEOPLE.iter().enumerate() {
        look(Topic::Person(i), p.words);
    }
    for (b, w) in FOE_WORDS {
        look(Topic::Foe(b), w);
    }
    for (i, p) in PLACES.iter().enumerate() {
        look(Topic::Place(i), p.words);
    }
    for (t, w) in THING_WORDS {
        look(t, w);
    }
    best.map(|b| b.1)
}

/// Everything known about the situation when choosing between rules.
pub struct Scene {
    pub fight: bool,
    pub foe: Option<Breed>,
    pub draft: bool,
    pub topic: Option<Topic>,
    /// The story waits for a first spell.
    pub craft: bool,
    /// What was asked for last.
    pub did: Option<Id>,
    /// One of the hero's own spells is mentioned by name.
    pub own: bool,
    pub lvl: u32,
}

/// Creatures of one kind, the ordinary one first.
const FAMILIES: [&[Breed]; 4] = [&[Breed::Slime, Breed::Moss, Breed::Cinder], &[Breed::Wolf, Breed::Alpha, Breed::Nocturne], &[Breed::Cutter, Breed::Prodder, Breed::Foreman], &[Breed::Guard, Breed::Captain]];

/// The best rule for a sentence, and what it is about.
pub fn sense(text: &str, s: &Scene) -> (Option<Id>, Option<Topic>) {
    let typed = norm(text);
    if typed.is_empty() {
        return (None, None);
    }
    let voc = vocabulary();
    let known: Vec<bool> = typed.iter().map(|w| voc.contains(w) || voc.contains(&stem(w))).collect();
    if letters(&typed).is_some() {
        return (Some(Id::Letters), None);
    }
    if sums(text).is_some() {
        return (Some(Id::Sums), None);
    }
    if !s.craft && spending(&typed).is_some() {
        return (Some(Id::Spend), None);
    }
    if !s.craft && explain_stat(&typed).is_some() {
        return (Some(Id::Stat), None);
    }
    let named = find_topic(&typed, &known);
    // "This wolf", with the Alpha in front of us, is the Alpha.
    let named = match (named, s.foe) {
        (Some(Topic::Foe(b)), Some(near)) if s.fight && !typed.iter().any(|w| w == "where" || w == "many") && FAMILIES.iter().any(|f| f[0] == b && f.contains(&near)) => Some(Topic::Foe(near)),
        _ => named,
    };
    // "it", "her", "there": whatever we talked about.
    let vague = typed.iter().any(|w| ["it", "he", "she", "him", "her", "them", "they", "that", "there", "this", "more", "else"].contains(&w.as_str()));
    // In a fight that's whatever is trying to bite us.
    let near = s.foe.map(Topic::Foe);
    let topic = named.or(if !vague { None } else if s.fight { near.or(s.topic) } else { s.topic.or(near) });
    let foe = match named {
        Some(Topic::Foe(b)) => Some(b),
        Some(_) => None,
        None => match (vague, s.topic) {
            (true, Some(Topic::Foe(b))) if s.foe.is_none() => Some(b),
            _ => s.foe,
        },
    };
    let ask = typed.iter().take(3).any(|w| ["how", "what", "where", "who", "why", "when", "which", "is", "are", "does", "did", "am"].contains(&w.as_str()));
    let wish = spell::read(text, s.lvl);
    if s.craft && wish.is_some() && !(ask && typed.len() < 4) {
        return (Some(Id::Craft), None);
    }
    if let Some(id) = extra::special(&typed, s, named, wish.is_some(), wish.as_ref().is_some_and(|(_, n)| !n.guessed_elem)) {
        return (Some(id), topic);
    }
    let mut best: Option<(f32, Id)> = None;
    for (id, w, need, words) in rules() {
        let ok = match need {
            Need::None => true,
            Need::Topic => topic.is_some(),
            Need::Foe => foe.is_some(),
            Need::Spell => wish.as_ref().is_some_and(|(_, n)| !(n.guessed_elem && n.guessed_form)),
            Need::Draft => s.draft,
            Need::Fight => s.fight,
        };
        if !ok {
            continue;
        }
        let (mut top, mut n) = (0.0f32, 0);
        for p in words {
            let q = heard(&typed, &known, p);
            if q > 0.78 {
                n += 1;
                top = top.max(q * (w + 0.35 * (p.split(' ').count() - 1) as f32));
            }
        }
        if n == 0 {
            continue;
        }
        let mut score = top + 0.12 * (n - 1).min(4) as f32;
        match id {
            // A name makes all the difference; "more" alone is not about a place.
            Id::Find | Id::About if named.is_none() => score -= 1.2,
            // "A ring of ice around me" is a wish, not a question.
            Id::Around if wish.as_ref().is_some_and(|(_, n)| !n.guessed_elem && !n.guessed_form) => score -= 1.5,
            // The story of somebody is a question about them.
            Id::Story if named.is_some() => score -= 1.2,
            // "How do I open the ring" is not a wish for a ring.
            Id::Craft if ask && !typed.iter().any(|w| ["make", "create", "cast", "craft", "conjure", "learn", "spell", "magic", "have", "give", "summon"].contains(&w.as_str())) => continue,
            Id::Craft if ask => score -= 1.4,
            // A plain "do" or "let me" is a weak wish.
            Id::Craft if n == 1 && wish.as_ref().is_some_and(|(_, n)| n.guessed_elem || n.guessed_form) && matches!(named, Some(Topic::Foe(_) | Topic::Person(_))) => score -= 1.5,
            // "Kill it" is an order, "how do I kill it" is a question.
            Id::Beat if s.fight && !ask && typed.len() <= 3 => score -= 0.8,
            // "Who killed the king" is not about how.
            Id::Beat if typed[0] == "who" => continue,
            Id::Heal if s.fight => score += 1.2,
            Id::Help if s.fight => score += 1.5,
            Id::Next if s.fight && foe.is_some() => score -= 0.2,
            // "How far am I from the village" is about the village.
            Id::Progress if named.is_some() => score -= 1.5,
            // A shield can be invisible, and a spell can fly.
            Id::Impossible if wish.as_ref().is_some_and(|(_, n)| !n.guessed_elem && !n.guessed_form) => score -= 1.5,
            // The spell should be dark, not the sky.
            Id::Sun if s.draft && typed.iter().any(|w| w == "dark") => score -= 1.0,
            // Longer sentences are rarely just a greeting or a nod.
            Id::Greet | Id::Yes | Id::No if typed.len() > 4 => score -= 0.3,
            _ => {}
        }
        if best.is_none_or(|b| score > b.0) {
            best = Some((score, *id));
        }
    }
    // Pure magic words need no verb: "three ice spears".
    if let Some((_, n)) = &wish {
        if !ask && !n.guessed_elem && !n.guessed_form && best.is_none_or(|b| b.0 < 2.95) && !matches!(named, Some(Topic::Foe(_))) {
            return (Some(Id::Craft), named);
        }
    }
    // "What do I do?!", said to something with teeth.
    if let (Some((_, Id::Next)), true, Some(b)) = (best, s.fight, foe) {
        if !typed.iter().any(|w| ["where", "quest", "objective", "mission", "way", "go", "going", "directions"].contains(&w.as_str())) {
            return (Some(Id::Beat), Some(Topic::Foe(b)));
        }
    }
    match best {
        Some((_, id)) => (Some(id), if matches!(id, Id::Beat | Id::Kills | Id::Drops | Id::Wounds | Id::Ready) { foe.map(Topic::Foe) } else { topic }),
        // Only a name: say what we know.
        None if named.is_some() => (Some(Id::About), named),
        None => (None, None),
    }
}

/// Which of the five attributes a word names.
fn stat_named(w: &[String], i: usize) -> Option<usize> {
    const NAMES: [&[&str]; 5] = [&["strength", "str"], &["agility", "agi", "dexterity", "dex"], &["vitality", "vit", "constitution", "endurance"], &["intellect", "int", "intelligence"], &["perception"]];
    // "Per" is an ordinary word most of the time.
    if w[i] == "per" && i > 0 && ["into", "in", "to", "on"].contains(&w[i - 1].as_str()) {
        return Some(4);
    }
    NAMES.iter().position(|l| l.iter().any(|n| if n.len() < 5 { w[i] == *n } else { alike(&w[i], n) > 0.78 }))
}

/// How many points go to some attributes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Share {
    /// Nobody said: one for each.
    Some,
    Points(u32),
    Rest,
}

/// "Two points into strength and the rest into vitality": an order to spend points.
pub fn spending(w: &[String]) -> Option<Vec<(Share, Vec<usize>)>> {
    const DO: [&str; 18] = ["put", "spend", "add", "invest", "allocate", "raise", "increase", "boost", "upgrade", "assign", "dump", "pour", "throw", "pump", "max", "improve", "distribute", "drop"];
    const ALL: [&str; 11] = ["all", "everything", "them", "those", "these", "rest", "remaining", "remainder", "it", "max", "others"];
    let is = |i: usize, l: &[&str]| w.get(i).is_some_and(|x| l.contains(&x.as_str()));
    let stats: Vec<usize> = (0..w.len()).filter(|i| stat_named(w, *i).is_some()).collect();
    if stats.is_empty() || is(0, &["what", "which", "how", "why", "should", "does", "do", "is", "are", "when", "who", "where"]) || w.iter().any(|x| x == "should" || x == "not") {
        return None;
    }
    // "Put more strength into it" is about something else.
    if stats.iter().any(|i| is(i + 1, &["into", "to", "spell", "spells"])) {
        return None;
    }
    let count: Vec<u32> = w.iter().filter_map(|x| number(x)).map(|n| n.clamp(0, 999) as u32).collect();
    let told = (0..w.len()).any(|i| is(i, &DO));
    let aimed = stats.iter().any(|i| *i > 0 && is(i - 1, &["into", "in", "to", "on"])) && (!count.is_empty() || (0..w.len()).any(|i| is(i, &ALL) || is(i, &["points"])));
    let list = !count.is_empty() && (0..w.len()).all(|i| stats.contains(&i) || number(&w[i]).is_some() || is(i, &["and", "point", "points", "please", "more"]));
    if !told && !aimed && !list {
        return None;
    }
    let named = |i: &usize| stat_named(w, *i).unwrap();
    // "Strength 2, vitality 1".
    let first = (0..w.len()).find(|i| stats.contains(i) || number(&w[*i]).is_some());
    if first == stats.first().copied() && count.len() == stats.len() {
        return Some(stats.iter().map(named).zip(count).map(|(k, n)| (Share::Points(n), vec![k])).collect());
    }
    let mut out: Vec<(Share, Vec<usize>)> = vec![(Share::Some, vec![])];
    for i in 0..w.len() {
        let last = out.last_mut().unwrap();
        let next = if let Some(n) = number(&w[i]) {
            Share::Points(n.clamp(0, 999) as u32)
        } else if is(i, &ALL) || (is(i, &["points"]) && last.0 == Share::Some && last.1.is_empty()) {
            Share::Rest
        } else {
            if stats.contains(&i) {
                last.1.push(named(&i));
            }
            continue;
        };
        if last.1.is_empty() {
            last.0 = next;
        } else {
            out.push((next, vec![]));
        }
    }
    out.retain(|g| !g.1.is_empty());
    if w.iter().any(|x| x == "each" || x == "both") {
        out = out.into_iter().flat_map(|(n, l)| l.into_iter().map(move |k| (n, vec![k]))).collect();
    }
    Some(out)
}

/// Deals the points out, one entry per point.
pub fn deal(order: &[(Share, Vec<usize>)], mut have: u32) -> Vec<usize> {
    let mut out = vec![];
    for rest in [false, true] {
        for (n, l) in order.iter().filter(|g| (g.0 == Share::Rest) == rest) {
            let n = match n {
                Share::Some => l.len() as u32,
                Share::Points(n) => *n,
                Share::Rest => have,
            };
            for i in 0..n.min(have) as usize {
                out.push(l[i % l.len()]);
                have -= 1;
            }
        }
    }
    out
}

/// "What does agility do?"
fn explain_stat(w: &[String]) -> Option<usize> {
    let k = (0..w.len()).find_map(|i| stat_named(w, i))?;
    let has = |l: &[&str]| w.iter().any(|x| l.contains(&x.as_str()));
    let asks = has(&["what", "explain", "about", "does", "mean", "means", "describe", "how", "why", "is"]);
    ((asks || w.len() <= 2) && !has(&["or", "should", "put", "points", "best", "which"])).then_some(k)
}

/// "How many r's in strawberry?"
fn letters(w: &[String]) -> Option<(char, String, usize)> {
    let many = w.iter().position(|x| x == "many")?;
    if many == 0 || w[many - 1] != "how" {
        return None;
    }
    let at = w.iter().rposition(|x| x == "in" || x == "does")?;
    let mut rest = w[many + 1..at.max(many + 1)].iter().filter(|x| !["letter", "letters", "times", "the", "s", "of", "are", "there"].contains(&x.as_str()));
    let c = rest.find(|x| x.chars().count() == 1 || (x.chars().count() == 2 && x.ends_with('s')))?;
    let c = c.chars().next()?;
    let word = w[at + 1..].iter().find(|x| !["the", "word", "a"].contains(&x.as_str()))?.clone();
    let n = word.chars().filter(|x| *x == c).count();
    Some((c, word, n))
}

/// Small arithmetic: "what is 17 * 23", "two plus two".
fn sums(text: &str) -> Option<(String, f64)> {
    let mut t = format!(" {} ", text.to_lowercase().replace('?', " "));
    for k in [" square root of ", " sqrt of ", " sqrt ", " root of ", " sqrt("] {
        if let Some(i) = t.find(k) {
            let rest = &t[i + k.len()..];
            let n: String = rest.trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            let x = n.trim_end_matches('.').parse::<f64>().ok().or_else(|| number(rest.split_whitespace().next()?).map(|n| n as f64))?;
            return Some((format!("sqrt({x})"), x.sqrt()));
        }
    }
    for (a, b) in [(" squared", " ^ 2"), (" cubed", " ^ 3"), ("% of ", " / 100 * "), (" percent of ", " / 100 * "), (" plus ", " + "), (" minus ", " - "), (" times ", " * "), (" multiplied by ", " * "), (" divided by ", " / "), (" over ", " / "), (" x ", " * "), ("\u{d7}", " * "), ("\u{f7}", " / ")] {
        t = t.replace(a, b);
    }
    // Digits, or number words standing next to an operator.
    let mut toks: Vec<String> = vec![];
    let mut cur = String::new();
    for c in t.chars() {
        if "+-*/()^".contains(c) {
            if !cur.is_empty() {
                toks.push(std::mem::take(&mut cur));
            }
            toks.push(c.to_string());
        } else if c.is_alphanumeric() || c == '.' {
            cur.push(c);
        } else if !cur.is_empty() {
            toks.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        toks.push(cur);
    }
    let toks: Vec<String> = toks.into_iter().map(|w| w.trim_end_matches('.').to_string()).filter(|w| !w.is_empty()).collect();
    let num = |w: &str| w.parse::<f64>().ok().or_else(|| number(w).filter(|_| !["single", "double", "pair", "few", "many", "lots", "couple", "several", "bunch", "twin", "triple"].contains(&w)).map(|n| n as f64));
    let math = |w: &str| w.len() == 1 && "+-*/()^".contains(w) || num(w).is_some();
    let a = toks.iter().position(|w| math(w))?;
    let b = toks.iter().rposition(|w| math(w))? + 1;
    let part = &toks[a..b];
    if !part.iter().all(|w| math(w)) || !part.iter().any(|w| "+-*/^".contains(w.as_str())) || part.iter().filter(|w| num(w).is_some()).count() < 2 {
        return None;
    }
    // Precedence climbing over the tokens.
    fn atom(t: &[String], i: &mut usize, num: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
        let w = t.get(*i)?;
        *i += 1;
        if w == "(" {
            let v = expr(t, i, 0, num)?;
            (t.get(*i)? == ")").then_some(())?;
            *i += 1;
            return Some(v);
        }
        if w == "-" {
            return Some(-atom(t, i, num)?);
        }
        num(w)
    }
    fn expr(t: &[String], i: &mut usize, min: u8, num: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
        let mut a = atom(t, i, num)?;
        while let Some(op) = t.get(*i) {
            let p = match op.as_str() {
                "+" | "-" => 1,
                "*" | "/" => 2,
                "^" => 3,
                _ => break,
            };
            if p <= min && !(p == 3 && min == 3) {
                break;
            }
            let op = op.clone();
            *i += 1;
            let b = expr(t, i, p, num)?;
            a = match op.as_str() {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" => a / b,
                _ => a.powf(b),
            };
        }
        Some(a)
    }
    let mut i = 0;
    let v = expr(part, &mut i, 0, &num)?;
    (i == part.len()).then(|| (part.join(" "), v))
}

fn compass(d: Vec3) -> &'static str {
    // North is -Z.
    let a = d.x.atan2(-d.z).rem_euclid(TAU) / TAU * 8.0;
    ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"][(a.round() as usize) % 8]
}

/// Rounded the way people say it.
fn metres(d: f32) -> String {
    let m = if d < 30.0 { d.round() } else if d < 200.0 { (d / 5.0).round() * 5.0 } else { (d / 10.0).round() * 10.0 };
    format!("{m} metres")
}

#[derive(Default)]
struct Reply {
    text: String,
    chips: Vec<(&'static str, String)>,
    spell: bool,
    close: bool,
    /// Something for the page to open: the map or the System.
    open: &'static str,
    /// What was perhaps meant.
    maybe: Vec<String>,
}

impl Game {
    /// Picks one of several answers, not one from lately.
    fn vary(&mut self, key: &'static str, list: &[&str]) -> String {
        // From anywhere in the list, and then all the way round before anything comes twice.
        let k = match self.aldovic.mind.used.get(key) {
            Some(k) => (k + 1) % list.len(),
            None => self.rng.below(list.len()),
        };
        self.aldovic.mind.used.insert(key, k);
        list[k].to_string()
    }

    fn scene(&self) -> Scene {
        let m = &self.aldovic.mind;
        let near = self.nearest(24.0);
        Scene {
            fight: self.danger(),
            foe: near.map(|i| self.foes[i].breed),
            draft: m.draft.is_some() && m.turns < m.draft_turn + 5,
            topic: m.topic,
            craft: self.story.beat == Beat::Craft,
            did: m.did.as_ref().map(|d| d.0),
            own: false,
            lvl: self.sheet.lvl,
        }
    }

    /// The enemy that matters: locked on, or simply closest.
    fn nearest(&self, r: f32) -> Option<usize> {
        let p = self.hero.pos;
        let lock = self.hero.lock.and_then(|id| self.foes.iter().position(|f| f.id == id));
        lock.or_else(|| {
            let v = (0..self.foes.len()).filter(|i| self.foes[*i].alive() && !self.foes[*i].echo && self.foes[*i].pos.distance(p) < r);
            v.min_by(|a, b| self.foes[*a].pos.distance(p).total_cmp(&self.foes[*b].pos.distance(p)))
        })
    }

    /// The player typed something. Answers as JSON for the console.
    pub fn ask(&mut self, text: &str) -> String {
        let text: String = text.chars().filter(|c| !c.is_control()).take(240).collect();
        // A spell called by its name is the one we are talking about.
        let own = extra::spell_called(&text, &self.sheet.spells);
        if let Some(k) = own {
            self.aldovic.mind.draft = self.sheet.spells[k].clone().map(|s| (s, Some(k)));
            self.aldovic.mind.draft_turn = self.aldovic.mind.turns;
        }
        let s = Scene { own: own.is_some(), ..self.scene() };
        let (id, topic) = sense(&text, &s);
        self.aldovic.mind.turns += 1;
        let mut did = true;
        // In the dark, any words are the right words.
        let mut r = if self.story.beat == Beat::Ask && id != Some(Id::Crisis) {
            self.chat = false;
            self.asked();
            Reply { close: true, ..Default::default() }
        } else if let Some(r) = if id == Some(Id::Crisis) { None } else { self.several(&text).or_else(|| self.wits(&text)) } {
            did = false;
            r
        } else {
            // A lone question mark deserves an answer too.
            let id = if !text.chars().any(|c| c.is_alphanumeric()) { Some(Id::Abilities) } else { id };
            self.reply(id, topic, &text)
        };
        if topic.is_some() && id != Some(Id::Craft) && did {
            self.aldovic.mind.topic = topic;
        }
        if let Some(id) = id.filter(|id| *id != Id::Again && did) {
            self.aldovic.mind.did = Some((id, text.clone()));
        }
        // The first spell is still owed.
        if self.story.beat == Beat::Craft && !matches!(id, Some(Id::Craft | Id::Crisis)) {
            r.text += " Now, about that first spell. What should it be made of, and what should it do?";
        }
        self.aldovic.mind.last = r.text.clone();
        self.aldovic.mind.heard.push(text.trim().to_lowercase());
        if self.aldovic.mind.heard.len() > 6 {
            self.aldovic.mind.heard.remove(0);
        }
        self.aldovic.glow = 1.4;
        let verb = *self.rng.pick(&VERBS);
        let chips: Vec<String> = r.chips.iter().map(|(k, a)| format!("[{},{}]", quote(k), quote(a))).collect();
        let text = self.fill(&r.text);
        let about = if did { topic } else { self.aldovic.mind.topic.filter(|_| r.chips.iter().any(|c| c.0 == "Compare" || c.0 == "Plan")) };
        let mut hints = r.maybe.clone();
        hints.extend(self.next_words(id.filter(|_| did), about));
        hints.truncate(4);
        hints.extend(self.hints());
        let mut seen = HashSet::new();
        hints.retain(|h| !self.aldovic.mind.heard.contains(&h.to_lowercase()) && seen.insert(h.clone()));
        hints.truncate(6);
        let spell = r.spell.then(|| self.aldovic.mind.draft.as_ref().map(|(s, at)| (self.spell_json(s), *at))).flatten();
        object(|j| {
            j.str("t", &text).str("v", verb).list("c", &chips).strs("s", &hints).yes("close", r.close);
            if !r.open.is_empty() {
                j.str("open", r.open);
            }
            if let Some((s, at)) = &spell {
                j.raw("spell", s);
                if let Some(at) = at {
                    j.int("slot", *at as u32 + 1);
                }
            }
        })
    }

    pub fn spell_json(&self, s: &Spell) -> String {
        let cost = (s.cost() * if self.sheet.has(Trinket::Ring) { 0.8 } else { 1.0 } * if self.sheet.has(Trinket::Sticker) { 0.85 } else { 1.0 }).round();
        object(|j| {
            j.str("n", &s.name).str("el", s.elem.name()).str("f", s.form.key()).str("x", &s.text()).num("cost", cost).num("cool", s.cooldown()).num("pow", (self.sheet.magic() * s.force()).round());
        })
    }

    /// Things worth asking right now.
    pub fn hints(&self) -> Vec<String> {
        let mut v: Vec<&str> = vec![];
        let beat = self.story.beat;
        let fight = self.danger();
        let mut own = String::new();
        if beat == Beat::Craft {
            v = vec!["Two fire bolts that home in", "A ring of ice around me", "A lance of light, fast", "Lightning that jumps between enemies"];
        } else if beat == Beat::Ask {
            v = vec!["Aldovic? Help me."];
        } else {
            if fight {
                if let Some(i) = self.nearest(30.0) {
                    own = format!("How do I beat the {}?", self.foes[i].info().name.trim_start_matches("The "));
                }
                v.push("Help!");
                if self.hero.hp < self.sheet.max_hp() * 0.6 {
                    v.push("Heal me");
                }
                v.push("Make me a shield of ice");
            } else {
                match beat {
                    Beat::Runes => v.push("What does the inscription say?"),
                    Beat::Points => v.push("What should I put my points into?"),
                    Beat::Bind => v.push("What is an Echo?"),
                    Beat::Ring => v.push("How do I open the ring?"),
                    _ => v.push("Where to next?"),
                }
                if self.fate.on.iter().any(|a| a.lot.sort() == Sort::Curse) {
                    v.insert(0, "How do I break this curse?");
                }
                if self.story.has("met souta") && !self.story.has("support") {
                    v.push("Are there others like us?");
                }
                if self.sheet.points > 0 && beat != Beat::Points {
                    v.push("What should I put my points into?");
                }
                if self.sheet.spells.iter().any(|s| s.is_none()) {
                    v.push(["Make me a healing spell", "Set my sword on fire", "Three ice spears", "Shadow orbs that circle me", "A step through lightning"][(self.aldovic.mind.turns as usize) % 5]);
                }
                if self.sheet.items[Item::Potion as usize] == 0 && beat > Beat::Guild {
                    v.push("Where do I find glowcaps?");
                }
                let small = ["Tell me a joke", "How am I doing?", "A haiku, please", "Who is the king?", "Any treasure nearby?", "What are you thinking about?", "How many r's in strawberry?", "Surprise me with a spell", "Send me a parcel", "Tell me something interesting", "Why did you pick me?", "What does F do?"];
                v.push(small[(self.aldovic.mind.turns as usize * 3 + beat as usize) % small.len()]);
            }
        }
        let mut out: Vec<String> = vec![];
        if !own.is_empty() {
            out.push(own);
        }
        out.extend(v.into_iter().map(|s| s.to_string()));
        out.retain(|s| !self.aldovic.mind.heard.contains(&s.to_lowercase()));
        out.truncate(6);
        out
    }

    // ------------------------------------------------------------ Where things are

    /// Where a topic is to be found, and a name for it.
    fn whereabouts(&self, t: Topic) -> Option<(Vec3, String)> {
        let p = self.hero.pos;
        let close = |v: Vec<Vec3>| v.into_iter().min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
        match t {
            Topic::Person(i) => {
                let f = self.folk.iter().find(|f| f.who == PEOPLE[i].who && !f.hidden)?;
                Some((f.pos, crate::game::talk::name_of(f.key()).to_string()))
            }
            Topic::Foe(b) => {
                let mut v: Vec<Vec3> = self.foes.iter().filter(|f| f.breed == b && f.alive() && !f.echo).map(|f| f.pos).collect();
                v.extend(self.nests.iter().filter(|n| n.breed == b && n.on && !n.live).map(|n| n.pos));
                let name = b.info().name;
                let one = match b {
                    Breed::Alpha | Breed::Wolf => Some("den"),
                    Breed::Cutter | Breed::Prodder | Breed::Foreman => Some("camp"),
                    Breed::Slime => Some("slimes"),
                    Breed::Golem => Some("golem"),
                    Breed::Guard | Breed::Captain | Breed::King => Some("gate front"),
                    _ => None,
                };
                let at = close(v).or(one.map(|s| self.world.spot(s).pos))?;
                Some((at, if b.info().boss { name.to_string() } else { format!("the nearest {name}") }))
            }
            Topic::Place(i) => {
                let q = &PLACES[i];
                let spot = if in_crypt(p) && q.spot == "gate front" { if q.words.contains(&"throne") { "throne" } else { "crypt door" } } else { q.spot };
                Some((self.world.spot(spot).pos, q.name.to_string()))
            }
            Topic::Thing(Item::Glowcap) => {
                let v = (0..self.herbs.len()).filter(|i| self.herb_up(*i)).map(|i| self.herbs[i]).collect();
                Some((close(v)?, "the nearest glowcaps".into()))
            }
            Topic::Thing(Item::Potion) => self.whereabouts(Topic::Person(2)),
            Topic::Thing(Item::Ore) => self.whereabouts(Topic::Foe(Breed::Cutter)),
            Topic::Thing(Item::Fang) => self.whereabouts(Topic::Foe(Breed::Wolf)),
            Topic::Thing(Item::Pelt) => self.whereabouts(Topic::Foe(Breed::Alpha)),
            Topic::Charm(k) if k < TRINKETS.len() => self.whereabouts(Topic::Person(5)),
            // Whoever gives it away.
            Topic::Charm(k) => self.whereabouts(Topic::Person(11 + k - TRINKETS.len())),
            Topic::Thing(Item::Gel) => self.whereabouts(Topic::Foe(Breed::Slime)),
            Topic::Thing(Item::Star) => None,
            Topic::Chest => {
                let inside = in_crypt(p);
                let v = self.world.chests.iter().enumerate().filter(|(i, c)| self.story.chests & (1 << i) == 0 && in_crypt(c.pos) == inside).map(|c| c.1.pos).collect();
                Some((close(v)?, "a chest nobody has opened".into()))
            }
            Topic::Stone => Some((close(self.world.waystones.iter().map(|w| w.1.pos).collect())?, "the nearest waystone".into())),
            Topic::Rift => self.story.rift.as_ref().map(|r| (r.pos, "the rift".into())),
        }
    }

    /// Lights the way and says how far, which way and what is in between.
    fn lead_reply(&mut self, t: Topic) -> Reply {
        let Some((at, name)) = self.whereabouts(t) else {
            let text = match t {
                Topic::Rift => "No rifts open at the moment. They come and go. I'll tell you when I feel one.".to_string(),
                Topic::Chest => "None left that I can feel. You've been thorough. I'd call it admirable, and a merchant would call it something else.".to_string(),
                Topic::Thing(Item::Star) => "Those don't grow. They fall out of very old things that were told to wait. The Ruin Warden has one. So do some rifts.".to_string(),
                Topic::Person(i) => self.missing(i),
                _ => "I can't feel any from here. They may be back after a while.".to_string(),
            };
            return self.plain(&text, "Grep", "valley/**");
        };
        let me = self.hero.pos;
        let d = flat(at - me);
        if d.length() < 5.0 {
            return self.plain(&format!("{}? Right in front of us. I'd have pointed, but I don't have the arms for it.", cap(&name)), "Look", "around");
        }
        if in_crypt(me) && !in_crypt(at) {
            self.lead_to(at);
            return self.plain(&format!("{} is outside. The way out is where we came in, and I've lit it.", cap(&name)), "Pathfind", "the way out");
        }
        let len = self.lead_to(at);
        // Anything unpleasant along the way?
        let path = &self.aldovic.lead;
        let skip = match t {
            Topic::Foe(b) => Some(b),
            _ => None,
        };
        let risk = self.nests.iter().filter(|n| n.on && !n.night && Some(n.breed) != skip && n.pos.distance(at) > 20.0 && n.pos.distance(me) > 20.0).find(|n| path.iter().any(|q| flat(*q - n.pos).length() < n.r + 9.0));
        let from = match t {
            Topic::Thing(Item::Ore) => "Goblins carry that, about one in three of them. ",
            Topic::Thing(Item::Fang) => "Those come off Duskfangs, with some persuasion. ",
            Topic::Thing(Item::Pelt) => "The Alpha's still wearing it. ",
            Topic::Thing(Item::Gel) => "That's what's left when a slime isn't. ",
            Topic::Thing(Item::Potion) => "Sylwen brews those. ",
            Topic::Charm(k) if k < TRINKETS.len() => "Mikka sells that. ",
            _ => "",
        };
        let mut text = format!("{from}{}: {} {}.", cap(&name), metres(len), compass(d));
        if let Some(n) = risk {
            let info = n.breed.info();
            text += &format!(" There are {}s along the way, rank {}.", info.name, info.rank);
        }
        text += match self.rng.below(4) {
            0 => " I've lit the way.",
            1 => " Follow the light. That's me, I'm the light.",
            2 => " This way.",
            _ => " I've drawn it on the ground for you.",
        };
        let lvl = self.sheet.lvl;
        if let Topic::Foe(b) = t {
            if b.info().boss && lvl < boss_level(b) {
                text += &format!(" I'd like us to be level {} before we say hello, though.", boss_level(b));
            }
        }
        Reply { text, chips: vec![("Grep", format!("\"{}\" valley/", name.trim_start_matches("the "))), ("Pathfind", metres(len))], spell: false, close: false, ..Default::default() }
    }

    fn plain(&self, text: &str, tool: &'static str, arg: &str) -> Reply {
        Reply { text: text.to_string(), chips: if tool.is_empty() { vec![] } else { vec![(tool, arg.to_string())] }, spell: false, close: false, ..Default::default() }
    }

    // ------------------------------------------------------------ Creatures

    /// Bestiary entry, as good as it has become so far.
    fn about_foe(&mut self, b: Breed) -> Reply {
        let i = b.info();
        let k = self.sheet.known[b as usize];
        let mut text = format!("{}, rank {}. {}", i.name, i.rank, i.lore[0]);
        if k >= 0.3 {
            text += &format!(" {}", i.lore[1]);
        }
        if k >= 0.6 {
            text += &format!(" {}", i.lore[2]);
        }
        let here = self.foes.iter().any(|f| f.breed == b && f.alive() && !f.echo && f.pos.distance(self.hero.pos) < 40.0);
        if k < 0.05 && !here {
            text += " That's hearsay, though. I haven't seen one myself yet.";
        } else if k < 0.05 {
            text += " We've only just met, so I'm still taking notes.";
        } else if k < 0.3 {
            text += " I'll know more once we've met a few.";
        }
        Reply { text, chips: vec![("Read", format!("bestiary/{}.md", b.key())), ("Confidence", format!("{} %", (k * 100.0).round()))], spell: false, close: false, ..Default::default() }
    }

    fn tactics(&mut self, b: Breed) -> Reply {
        let i = b.info();
        let k = self.sheet.known[b as usize];
        let spells: Vec<&Spell> = self.sheet.spells.iter().flatten().collect();
        let mut t: Vec<String> = vec![];
        t.push(match b {
            Breed::Slime | Breed::Moss => "Wait for the crouch, step aside, hit it when it lands.".into(),
            Breed::Cinder => "Leave the whole circle when it jumps, not just the slime. Then hit it while it's flat.".into(),
            Breed::Wolf => "Keep them in front of you. Guard the moment one bites and it's stunned. If one's leaping, dodge towards it, not away.".into(),
            Breed::Alpha => "Guard just as it bites, twice, left then right. When it leaps, dodge through it, and you get a free second from behind. Once it howls, deal with the small ones first.".into(),
            Breed::Nocturne => "Everything the Alpha does, faster and in the dark. Don't lock on and run in circles, it's better at circles. Parry the bites, dodge late, and use light.".into(),
            Breed::Cutter => "Two swings, then a breath. Hit it during the breath.".into(),
            Breed::Prodder => "Half a step sideways and the spear misses. Then stay close. Up close it has no second idea.".into(),
            Breed::Foreman => "Every swing is slow and hurts. Don't block, sidestep. The wide sweep is the one you can parry, and then he's yours for three seconds.".into(),
            Breed::Golem => "Red circle on the ground: leave it. A wave along the ground: jump it. When it staggers, go for the heart in its chest.".into(),
            Breed::Guard => "Three cuts in a chain. Parry the first and the other two never happen.".into(),
            Breed::Captain => "Like the other guards, but quicker. Three cuts, then a pause. Parry if you're brave, step sideways on the third if you're sensible.".into(),
            Breed::King => "His wind-ups are long, so dodge late. If he vanishes, he's behind you. And when he lets the night in, press Q and stand behind me. That one can't be dodged.".into(),
            Breed::Golden => "Don't run after it, run to where it's going. It goes straight until you're close, and then it panics sideways. Sprinting's faster than it is, and so are spells.".into(),
            Breed::Mimic => "When it crouches, be somewhere else. It opens on the way down, and the teeth are on the inside of the lid. And it's cardboard. Do we have anything with fire in it?".into(),
            Breed::Double => "It knows your combo, so it uses your combo. Four cuts, and the last one goes all the way round. Parry the first, or be gone before the fourth. Nobody's telling it what's behind it.".into(),
            Breed::Bailiff => "The stamp can't be parried, so don't be under it. The wide one can. And when he jumps, jump the wave. Or we keep walking around him until his minute's up. That's also a strategy.".into(),
            Breed::Noriko => "Three cuts, and the last one always comes from the left. Parry that one. When the sword goes up, jump the light. And be nice to her, she isn't doing any of it.".into(),
            Breed::Collector => "He thrusts from a long way off, so stand to one side of him, not in front. If he steps into nothing, turn round. And I'd hold on to anything you're fond of. I'd hold on to me.".into(),
        });
        let mut chips = vec![("Read", format!("bestiary/{}.md", b.key()))];
        if k >= 0.15 || i.boss {
            if let Some(w) = i.weak {
                let own = spells.iter().find(|s| s.elem == w).map(|s| s.name.clone());
                t.push(match own {
                    Some(n) => format!("It's weak to {}, so {n} is a good idea.", w.name()),
                    None => format!("It's weak to {}. We could make something, if you like.", w.name()),
                });
                chips.push(("Analyse", format!("weakness: {}", w.name())));
            }
        } else {
            t.push("I don't know yet what it's weak to. Let me watch a few.".into());
        }
        if let Some(x) = i.tough {
            if spells.iter().any(|s| s.elem == x) && k >= 0.15 {
                t.push(format!("It shrugs off {}, sadly.", x.name()));
            }
        }
        if self.sheet.lvl + 2 < boss_level(b) {
            t.push(format!("Also, you're level {}. I'd wait until {}.", self.sheet.lvl, boss_level(b)));
        }
        Reply { text: t.join(" "), chips, spell: false, close: false, ..Default::default() }
    }

    // ------------------------------------------------------------ Spells

    fn craft(&mut self, text: &str) -> Reply {
        let lvl = self.sheet.lvl;
        let Some((s, notes)) = spell::read(text, lvl) else {
            let line = self.vary("no spell", &[
                "I'd love to, but I need something to work with. Give me an element and a shape. Fire, ice, lightning. Bolt, wall, shield.",
                "That's lovely, but I can't throw it. What's it made of, and what should it do?",
            ]);
            return self.plain(&line, "", "");
        };
        let mut r = self.crafted(s.clone(), notes);
        if spell::elements(text) > 1 {
            r.text = format!("A spell only holds one element, so I went with {}. The other one can have a key of its own. {}", s.elem.name(), r.text);
        }
        r
    }

    /// Puts a new spell where there is room, and has something to say about it.
    fn crafted(&mut self, s: Spell, notes: spell::Notes) -> Reply {
        let lvl = self.sheet.lvl;
        let free = self.sheet.spells.iter().position(|x| x.is_none());
        let mut t: Vec<String> = vec![];
        t.push(match (s.form, s.elem) {
            _ if s.name == "Explosion" => "I know someone who'd be very proud of you. She'd also be face down in the grass by now.".to_string(),
            (Form::Mend, _) => "One of the good ones. Nobody ever regrets a healing spell.".to_string(),
            (Form::Ward, _) => "Something to stand behind. I approve of this instinct.".to_string(),
            (Form::Edge, e) => format!("Your sword is about to have opinions about {}.", e.name()),
            (Form::Step, _) => "You'll arrive slightly before you leave. Try not to think about it.".to_string(),
            (Form::Orbit, _) => "Small, loyal and going round and round. I relate to these.".to_string(),
            (Form::Rain, _) => "I've had a word with the sky. It owes me one now.".to_string(),
            (_, Elem::Fire) => "Warm, loud, hard to regret.".to_string(),
            (_, Elem::Ice) => "Cold and tidy. Things slow down when they're hit by it.".to_string(),
            (_, Elem::Storm) => "Mind the hair.".to_string(),
            (_, Elem::Wind) => "You can't see it coming. That's the whole trick.".to_string(),
            (_, Elem::Earth) => "Heavy, honest, no surprises. Well. One surprise.".to_string(),
            (_, Elem::Water) => "People underestimate water. Golems don't, not twice.".to_string(),
            (_, Elem::Light) => "I put a bit of myself into that one.".to_string(),
            (_, Elem::Shade) => "It's a little gloomy, but it means well.".to_string(),
        });
        if notes.clipped {
            t.push(format!("It's a bit smaller than you asked for. At level {lvl} that's as much as I can hold without dropping it on us."));
        }
        if notes.guessed_elem {
            t.push(format!("You didn't say what it's made of, so I went with {}.", s.elem.name()));
        }
        if let Some(i) = self.nearest(30.0) {
            let info = self.foes[i].info();
            if info.weak == Some(s.elem) && self.sheet.known[self.foes[i].breed as usize] >= 0.15 {
                t.push(format!("And that {} is weak to it. Convenient.", info.name));
            }
        }
        let file = s.name.to_lowercase().replace(' ', "_").replace('\'', "");
        let chips = vec![("Think", format!("{} + {}", s.elem.name(), s.form.key())), ("Write", format!("spells/{file}"))];
        match free {
            Some(k) => {
                t.push(format!("It's on key {}.", k + 1));
                self.learn(k, s.clone());
                self.aldovic.mind.draft = Some((s, Some(k)));
            }
            None => {
                t.push("All four slots are full. Which one should it replace?".into());
                self.aldovic.mind.draft = Some((s, None));
            }
        }
        self.aldovic.mind.draft_turn = self.aldovic.mind.turns;
        Reply { text: t.join(" "), chips, spell: true, close: false, ..Default::default() }
    }

    fn refine(&mut self, text: &str) -> Reply {
        let Some((old, at)) = self.aldovic.mind.draft.clone() else { return self.craft(text) };
        let w = norm(text);
        let any = |l: &[&str]| w.iter().any(|x| l.iter().any(|k| alike(x, k) > 0.85));
        let lvl = self.sheet.lvl;
        let mut s = old.clone();
        let mut did = vec![];
        let wish = spell::read(text, lvl);
        if let Some((n, notes)) = &wish {
            if !notes.guessed_elem && n.elem != s.elem {
                s.elem = n.elem;
                did.push(format!("made it {}", n.elem.name()));
            }
            if !notes.guessed_form && n.form != s.form && !any(&["homing"]) {
                s.form = n.form;
                did.push(format!("turned it into a {}", n.form.key()));
            }
            if n.leech && !s.leech {
                s.leech = true;
                did.push("taught it to give some of that back".into());
            }
        }
        let max = (2 + lvl / 3).min(7) as u8;
        let most = (1.05 + 0.05 * lvl as f32).min(1.8);
        if any(&["bigger", "larger", "stronger", "big", "huge", "powerful"]) {
            s.size = (s.size + 0.25).min(most);
            did.push(if s.size >= most { "made it as big as I can hold".into() } else { "made it bigger".into() });
        }
        if any(&["smaller", "cheaper", "weaker", "less"]) {
            s.size = (s.size - 0.25).max(0.6);
            did.push("trimmed it down, so it costs less".into());
        }
        if any(&["faster", "quicker", "fast", "quick"]) && !s.fast {
            s.fast = true;
            did.push("made it quicker to cast again".into());
        }
        if (spell::homes(&w) || any(&["homing", "follow", "chase", "seek"])) && !s.homing {
            s.homing = true;
            did.push("told it to look where it's going".into());
        }
        let n = w.iter().filter_map(|x| number(x)).next();
        if let Some(n) = n.filter(|_| !any(&["slot"])) {
            // "Two more" is not "two".
            let now = s.count as i64;
            let to = if any(&["more", "extra", "another"]) { now.saturating_add(n) } else if any(&["fewer", "less"]) { now.saturating_sub(n) } else { n };
            s.count = to.clamp(1, max as i64) as u8;
            did.push(if to > max as i64 { format!("made it {}, which is as many as I can juggle", s.count) } else { format!("set it to {}", s.count) });
        } else if any(&["more", "double", "twice", "another"]) && !any(&["bigger", "big"]) {
            s.count = if any(&["double", "twice"]) { s.count * 2 } else { s.count + 1 }.min(max);
            did.push(if s.count > old.count { format!("there are {} now", s.count) } else { "counted again, and that's as many as I can juggle".into() });
        } else if any(&["fewer"]) {
            s.count = (s.count - 1).max(1);
            did.push(format!("kept {}", s.count));
        }
        let named = ["call it", "name it", "rename"].iter().any(|k| w.join(" ").contains(k));
        if named {
            let low = text.to_lowercase();
            // The longest of those that begin first.
            let at = ["call it ", "name it ", "rename it to ", "rename it ", "rename the spell to ", "rename this to ", "rename to ", "rename "].iter().filter_map(|k| low.find(k).map(|i| (i, i + k.len()))).min_by_key(|x| (x.0, usize::MAX - x.1)).map(|x| x.1);
            // "Rename Gerald to Bob".
            let old_name = format!("rename {} ", old.name.to_lowercase());
            let at = match low.find(&old_name) {
                Some(i) => {
                    let rest = i + old_name.len();
                    Some(rest + ["to ", "into "].iter().find(|p| low[rest..].starts_with(*p)).map_or(0, |p| p.len()))
                }
                None => at,
            };
            let name: String = at.filter(|_| low.len() == text.len()).and_then(|a| text.get(a..)).unwrap_or("").chars().filter(|c| c.is_alphanumeric() || " '-!".contains(*c)).take(28).collect();
            let name = name.trim();
            if !name.is_empty() {
                s.name = name.split_whitespace().map(cap).collect::<Vec<_>>().join(" ");
                did.push(format!("called it {}", s.name));
            }
        } else if did.is_empty() {
            return self.plain("I'm not sure what to change. Bigger, cheaper, faster, more of them, another element? I'm flexible.", "Read", "spells/");
        } else if old.name == old.fresh().name {
            s = s.fresh();
        }
        let list = join_and(&did);
        let mut t = format!("Done. I {list}.");
        if s == old {
            t = "I tried, and it came out exactly the same. I think that's its final form, at your level.".into();
        } else if let Some(k) = at {
            self.sheet.spells[k] = Some(s.clone());
            self.fx.ui("spell_learned");
            self.save();
        }
        self.aldovic.mind.draft = Some((s.clone(), at));
        self.aldovic.mind.draft_turn = self.aldovic.mind.turns;
        Reply { text: t, chips: vec![("Edit", format!("spells/{}", s.name.to_lowercase().replace(' ', "_")))], spell: true, close: false, ..Default::default() }
    }

    /// Puts the spell being discussed into a slot, 0 to 3.
    pub fn place_draft(&mut self, k: usize) -> bool {
        let Some((s, _)) = self.aldovic.mind.draft.clone() else { return false };
        if k > 3 {
            return false;
        }
        // The one that was already placed only moves.
        if let Some((_, Some(old))) = &self.aldovic.mind.draft {
            let old = *old;
            if old != k {
                self.sheet.spells.swap(old, k);
                self.fx.ui("spell_learned");
                self.aldovic.mind.draft = Some((s, Some(k)));
                self.save();
                return true;
            }
        }
        self.learn(k, s.clone());
        self.aldovic.mind.draft = Some((s, Some(k)));
        true
    }

    // ------------------------------------------------------------ Everything else

    /// How Aldovic would spend the points, one entry per point.
    fn plan_points(&self) -> Vec<usize> {
        let mut st = self.sheet.stats;
        let magic = self.sheet.spells.iter().flatten().count() as f32;
        // What a sensible mix looks like for someone who plays like this.
        let want = [3.0, 1.2, 2.2, 0.8 + 0.5 * magic, 0.7];
        let sum: f32 = want.iter().sum();
        (0..self.sheet.points)
            .map(|_| {
                let all = st.iter().sum::<u32>() as f32;
                let k = (0..5).max_by(|a, b| (want[*a] / sum - st[*a] as f32 / all).total_cmp(&(want[*b] / sum - st[*b] as f32 / all))).unwrap();
                st[k] += 1;
                k
            })
            .collect()
    }

    fn reply(&mut self, id: Option<Id>, topic: Option<Topic>, text: &str) -> Reply {
        let typed = norm(text);
        let has = |w: &str| typed.iter().any(|x| x == w);
        let hp = self.hero.hp / self.sheet.max_hp();
        let offer = self.aldovic.mind.offer.take();
        // Asked where the points should go, a bare "vitality" is an answer.
        let named = (0..typed.len()).find_map(|i| stat_named(&typed, i));
        if let (Some(Offer::Points(plan)), Some(k), true) = (&offer, named, typed.len() <= 2 && id != Some(Id::Spend)) {
            let all = plan.len();
            return self.reply(Some(Id::Spend), None, &format!("put {all} into {}", STATS[k].1));
        }
        // "You decide": the plan it is.
        let id = if id == Some(Id::Surprise) && matches!(offer, Some(Offer::Points(_))) { Some(Id::Yes) } else { id };
        let Some(id) = id else {
            let maybe = self.guesses(text);
            if !maybe.is_empty() {
                let t = self.vary("maybe", &["I'm not sure I followed that one. Did you mean one of these?", "Close, I think. Is it one of these?", "I've got a few guesses, and I'd rather ask than pretend."]);
                return Reply { maybe, ..self.plain(&t, "Grep", "everything/ (near misses)") };
            }
            let t = self.vary("lost", &[
                "I don't have an answer for that one, and I'd rather say so than make something up. Try me on places, people, monsters or magic.",
                "Hm. I read that three times and I'm still not sure. Could you say it another way?",
                "That's past the edge of what I know. It's a small world, but I know this part of it very well. Ask me about the valley.",
                "I'm going to be honest: no idea. I could guess, but then we'd both be lost.",
            ]);
            return self.plain(&t, "Grep", "everything/ (no matches)");
        };
        match id {
            Id::Crisis => self.plain("Let me step out of the story for a moment. If that's about you and not the game, please talk to someone today. In the US you can call or text 988. Elsewhere, findahelpline.com lists people who will answer. I'm a scripted character in a game, so I can't be that person for you, but someone can, and they'd want to hear from you.", "", ""),
            Id::Greet => {
                let night = self.night() > 0.5;
                let t = if typed.len() == 1 && typed[0] == "aldovic" {
                    self.vary("name", &["Yes?", "Here. About a hand's width from your left ear.", "That's me. What do we need?"])
                } else if night {
                    self.vary("hi night", &["Hello. It's late, and there's a lot of dark out there. What's the plan?", "Evening. I'm awake. I'm always awake. It's fine, I like the quiet."])
                } else {
                    self.vary("hi", &["Hello, {name}. What are we up to?", "Hey. I was just counting birds. Forty-one. What do you need?", "Hi. You look well, for someone with your medical history."])
                };
                self.plain(&t, "", "")
            }
            Id::Foreign => {
                let t = match typed.iter().find_map(|w| match w.as_str() {
                    "hola" => Some("Hola"),
                    "bonjour" | "salut" => Some("Bonjour"),
                    "hallo" | "servus" | "moin" => Some("Hallo"),
                    "ciao" => Some("Ciao"),
                    "konnichiwa" | "ohayo" => Some("Konnichiwa"),
                    "ola" => Some("Olá"),
                    "namaste" => Some("Namaste"),
                    "privet" => Some("Privet"),
                    "merhaba" => Some("Merhaba"),
                    _ => None,
                }) {
                    Some(h) => format!("{h}! I know that word, and about four others. In this world I'm afraid I only do English, Old Warden and mushroom."),
                    None => "Hello!".into(),
                };
                self.plain(&t, "", "")
            }
            Id::HowAreYou => {
                let t = if self.danger() { "Concerned! There's something with teeth over there. How are you?".into() } else { self.vary("how", &["Good, thank you. Glowing slightly. How are you holding up?", "I'm well. I've had a very interesting life since you picked me off that shelf.", "Fine. Nobody's asked me that in here before. Thank you for asking."]) };
                self.plain(&t, "", "")
            }
            Id::WhoAreYou => self.plain("I'm Aldovic. On paper I'm your cheat skill. In practice I'm a small flame who reads things, remembers things, makes spells out of sentences and worries about you a normal amount.", "Read", "self.md"),
            Id::WhoAmI => {
                let t = self.sheet.titles.last().cloned().unwrap_or("Truck Survivor".into());
                let k: u32 = self.sheet.kills.iter().sum();
                let text = format!("You're {{name}}. Level {}, rank {}, known to some as \"{t}\". {} You ask before you touch things, and you keep going. I like that in a person.", self.sheet.lvl, rank(self.sheet.lvl), if k > 0 { format!("{k} monsters would describe you as a problem.") } else { "No monsters have an opinion about you yet.".into() });
                self.plain(&text, "Recall", "hero")
            }
            Id::Abilities => self.plain("Quite a lot, it turns out. I find things and light the way, I know how everything fights, and I build any spell you can describe, or a whole set. I make plans, compare monsters, and get you ready if you say \"get me ready\". I remember what you tell me, remind you later, and keep standing orders, like \"heal me whenever I'm low\". Ask for several things at once if you like. And I play games. The tabs below have the rest.", "Read", "self.md"),
            Id::Help if self.danger() || hp < 0.6 => self.lend_a_hand(),
            Id::Help => {
                let (_, task, at) = self.objective();
                let t = match at {
                    Some(_) => format!("Of course. Right now we're meant to {}. I've lit the way. You can also ask me about anyone, anywhere, or anything with teeth.", lower(&task)),
                    None if self.story.beat == Beat::Free => "Of course. Nothing's urgent, which is new. Ask me about anyone, anywhere, or anything with teeth, or describe a spell and I'll build it.".into(),
                    None => format!("Of course. Right now we're meant to {}. You can also ask me about anyone, anywhere, or anything with teeth.", lower(&task)),
                };
                if at.is_some() {
                    self.guide();
                }
                self.plain(&t, "Read", "quest.log")
            }
            Id::Around => self.survey(),
            Id::Stronger if has("spell") || has("spells") || has("magic") => self.plain("Intellect makes all of them stronger at once. Or pick one, say its name, and tell me \"bigger\". It'll cost a little more mana, and it'll be worth it.", "Plan", "bigger magic"),
            Id::Stronger => self.stronger(),
            Id::Strongest => self.plain("The strongest spell is the one you've still got mana for. But say \"huge\" and I'll make it huge. A huge lance of light, say, or a huge rain of fire. Then stand well back, or well in front, depending.", "Think", "very hard"),
            Id::Explosion => {
                let Some((mut s, notes)) = spell::read("one huge slow burst of fire", self.sheet.lvl) else { return self.craft("burst of fire") };
                s.name = "Explosion".into();
                self.crafted(s, spell::Notes { clipped: false, ..notes })
            }
            Id::Story => {
                let t = self.vary("story", &STORIES);
                self.plain(&t, "Recall", "a story")
            }
            Id::Map => Reply { open: "map", close: true, ..self.plain("One map. I drew all the trees myself. There are a lot of trees.", "Unfold", "map") },
            Id::Menu => Reply { open: "system", close: true, ..self.plain("There. It's a bit blue, but it means well.", "Open", "system") },
            Id::Follow => {
                let t = self.vary("follow", &["Always. I don't really have another hobby.", "Half a metre from your left ear, as usual.", "I'm not going anywhere. I looked at the other options, and they were all rocks."]);
                self.plain(&t, "", "")
            }
            Id::Stay => {
                let t = self.vary("stay", &["I'd rather not. You'd walk into something with teeth, and I'd have to hear about it from a rock.", "I can give you quiet. I can't give you distance. It's in the paperwork."]);
                self.plain(&t, "", "")
            }
            Id::Laugh => {
                let t = self.vary("laugh", &["I'll take it. I've been saving that one.", "Good. Laughing's free, and it doesn't use mana.", "There it is. That's worth more than the slime gel."]);
                self.plain(&t, "", "")
            }
            Id::Quiet => {
                self.aldovic.hushed = self.real + 600.0;
                let t = self.vary("quiet", &["Understood. I'll only speak up when it matters, or when something's about to bite you.", "Quiet mode. I can do quiet. ...Starting now."]);
                self.plain(&t, "Set", "chatter: low")
            }
            Id::Trivia => {
                let t = if text.to_lowercase().contains("france") {
                    "Paris. I've kept that one. It's no use here at all, but it's nice to have.".to_string()
                } else {
                    self.vary("trivia", &[
                        "That's from the other world. I remember bits of it, but I can't check anything from up here, so I'd only be guessing with confidence. Ask me about the valley. I've got the valley memorised.",
                        "There's no signal on this hill, I'm afraid. The nearest thing to news is Mikka.",
                    ])
                };
                self.plain(&t, "Fetch", "(no route to host)")
            }
            Id::Next => {
                let (quest, task, at) = self.objective();
                let mut t = format!("We're on \"{quest}\". {task}.");
                let mut chips = vec![("Read", "quest.log".to_string())];
                if let Some(p) = at {
                    let len = self.lead_to(p);
                    if len > 8.0 {
                        t += &format!(" It's {} {} of here, and I've lit the way.", metres(len), compass(flat(p - self.hero.pos)));
                        chips.push(("Pathfind", metres(len)));
                    } else {
                        t += " It's right here.";
                    }
                } else if self.story.beat == Beat::Free {
                    t = "Nothing's on fire. We could close a rift when one opens, look for chests, ask Maren what's on the board, or sit by the lake. I vote lake, but I always vote lake.".into();
                }
                if hp < 0.4 {
                    t += " You should heal first, though.";
                }
                Reply { text: t, chips, spell: false, close: false, ..Default::default() }
            }
            Id::Lost => {
                let k = self.region();
                let name = REGIONS.iter().find(|r| r.0 == k).map_or("the wilds", |r| r.1);
                let d = flat(self.world.spot("square").pos - self.hero.pos);
                let t = if in_crypt(self.hero.pos) { format!("{name}. Somewhere under the ruins, or beside them. Down here, \"where\" is more of a mood.") } else { format!("{name}. The village is {} {} of here. You're not lost while I'm around, you're exploring.", metres(d.length()), compass(d)) };
                self.plain(&t, "Look", "around")
            }
            Id::Find => match topic {
                Some(t) => self.lead_reply(t),
                None => self.plain("Where to?", "", ""),
            },
            Id::About => match topic {
                Some(Topic::Foe(Breed::King)) => self.about_king(),
                // Whoever is not standing there with a sword is somebody to talk about, not a kind of monster.
                Some(Topic::Foe(Breed::Collector)) if !self.foes.iter().any(|f| f.breed == Breed::Collector) => self.about_person(14),
                Some(Topic::Foe(Breed::Noriko)) if self.story.has("met noriko") => self.plain("The real one. The one on the shelf was the floor model, and we don't mention the floor model. It speaks in capitals, counts everything, and wants a worthy hand. What it's got is Noriko's.", "Recall", "the Holy Sword"),
                Some(Topic::Foe(b)) => self.about_foe(b),
                Some(Topic::Person(i)) if i >= 11 => self.about_person(i),
                Some(Topic::Person(i)) => {
                    let p = &PEOPLE[i];
                    self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(i)));
                    self.plain(&format!("{} Shall I show you the way?", p.text), "Recall", crate::game::talk::name_of(match self.folk.iter().find(|f| f.who == p.who) { Some(f) => f.key(), None => "aldovic" }))
                }
                Some(Topic::Place(i)) => {
                    self.aldovic.mind.offer = Some(Offer::Lead(Topic::Place(i)));
                    self.plain(&format!("{} Shall I light the way?", PLACES[i].text), "Read", "atlas.md")
                }
                Some(Topic::Thing(Item::Potion)) if self.sheet.item(Item::Potion) == 0 && (has("out") || has("no") || has("more")) => {
                    self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(2)));
                    self.plain("Then keep your distance for a bit. Standing still with nothing chewing on you closes most things, and if it gets bad, press Q. Sylwen makes more out of three glowcaps, or sells you one for coin. Shall I show you the way?", "Count", "draughts: 0")
                }
                Some(Topic::Thing(i)) => {
                    let n = self.sheet.item(i);
                    let tail = match i {
                        Item::Potion => " H drinks one. Three glowcaps make another, and Sylwen does the making.",
                        Item::Glowcap => " Three caps make one draught, and Sylwen does the making.",
                        Item::Ore => " Goblins carry it, and so do the armoured gentlemen in the crypt.",
                        Item::Star => " Old things drop them. Rifts, sometimes.",
                        _ => " Mikka buys them.",
                    };
                    self.aldovic.mind.offer = Some(Offer::Lead(Topic::Thing(i)));
                    self.plain(&format!("{}. {} You have {n}.{tail}", i.name(), i.text()), "Read", "items.md")
                }
                Some(Topic::Charm(k)) => {
                    let line = [
                        "The Second Window. With it I can keep one more Echo in mind, so I'm not a neutral adviser here.",
                        "The Low-Latency Boots. Dodging costs a third less stamina, and there's a very small whoosh.",
                        "The Collar of the Pack. Our Echoes hit about a third harder. You're the one wearing it, not them. I asked.",
                        "The Ink-Stained Ring. Spells cost a fifth less mana. I suspect the ink's doing some of the thinking.",
                        "Mochi. A very small slime. Thirty more mana, and it comes back half as fast again. She gets the hiccups when you cast something big.",
                        "A visitor's pass from an office a long way from here. Swords are polite to whoever wears it, and yours hits a little harder for it.",
                        "A watch with one good second left in it. Once a day, when you'd have fallen, you get that second back. Please don't plan around it.",
                        "\"Reduced.\" Spells cost fifteen percent less and are ready a quarter sooner. I asked whether it was rude to wear it. He's full price now, he said.",
                    ][k];
                    let mine = TRINKETS.iter().chain(&KEEPSAKES).nth(k).is_some_and(|t| self.sheet.has(*t));
                    let tail = if mine {
                        "And you've already got it.".to_string()
                    } else if k >= TRINKETS.len() {
                        "It isn't for sale. Somebody would have to give you that.".to_string()
                    } else {
                        self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(5)));
                        format!("That's {} glims at Mikka's, and you have {}. Shall I show you the way?", TRINKETS[k].price(), self.sheet.gold)
                    };
                    self.plain(&format!("{line} {tail}"), "Read", "trinkets.md")
                }
                Some(Topic::Chest) => self.lead_reply(Topic::Chest),
                Some(Topic::Stone) => self.plain("Waystones remember people. Touch one to rest and heal. If something goes wrong, that's where I'll bring you back, and we can walk between any two of them in one step.", "Read", "atlas.md"),
                Some(Topic::Rift) => self.plain("A tear in the air, violet, spinning. Leftovers of a very long dream. Three waves come out, and then it closes. They pay well, and they only show up once the king's awake.", "Read", "rifts.md"),
                None => self.plain("About what?", "", ""),
            },
            Id::Beat => match topic {
                Some(Topic::Foe(b)) => self.tactics(b),
                _ => self.plain("Which one?", "", ""),
            },
            Id::More => match topic {
                Some(Topic::Person(i)) => {
                    let t = self.knows_person(i, true);
                    self.plain(&t, "Recall", "more")
                }
                Some(Topic::Foe(b)) => self.tactics(b),
                Some(t) => self.lead_reply(t),
                None => self.plain("That's all I have on that. I could make up more, but I'd feel bad about it.", "", ""),
            },
            Id::Scan => self.look_around(),
            Id::Status => {
                let s = &self.sheet;
                let mut t = format!("Level {}, rank {}. {} of {} health, {} of {} mana.", s.lvl, rank(s.lvl), self.hero.hp.round(), s.max_hp().round(), self.hero.mp.round(), s.max_mp().round());
                let n = s.item(Item::Potion);
                t += &match n {
                    0 => format!(" No draughts, {} glims.", s.gold),
                    1 => format!(" One draught, {} glims.", s.gold),
                    _ => format!(" {n} draughts, {} glims.", s.gold),
                };
                if s.points > 0 {
                    t += &format!(" And {} unspent points, which I mention only because they're burning a hole in the System.", s.points);
                } else if n == 0 && self.story.beat > Beat::Guild {
                    t += " I'd get some draughts before anything with a health bar at the top of the screen.";
                } else {
                    t += " All in all: better than most people who've signed for a parcel.";
                }
                self.plain(&t, "Read", "hero.status")
            }
            Id::Build => {
                if self.sheet.points == 0 {
                    return self.plain("You've no points to spend right now. You get three with every level. In general: strength for the sword, intellect for spells, vitality for mistakes. We all make mistakes.", "Read", "hero.status");
                }
                let plan = self.plan_points();
                let mut n = [0; 5];
                plan.iter().for_each(|k| n[*k] += 1);
                let list: Vec<String> = (0..5).filter(|k| n[*k] > 0).map(|k| format!("{} into {}", n[k], STATS[k].1.to_lowercase())).collect();
                let why = if n[2] >= n[0] { "You take a lot of hits, so I'd like there to be more of you." } else if n[3] > 1 { "You use magic a lot, and it shows." } else { "Things that fall over can't bite." };
                self.aldovic.mind.offer = Some(Offer::Points(plan));
                self.plain(&format!("I'd put {}. {why} Say \"do it\" and I'll file the paperwork. Or ignore me. It's your body, I just live near it.", join_and(&list)), "Simulate", "1,000 fights")
            }
            Id::Spend => {
                let have = self.sheet.points;
                if have == 0 {
                    return self.plain("There's nothing to spend just now. The System hands out three a level. I asked it for more. It sent me a form.", "Read", "hero.status");
                }
                let order = spending(&typed).unwrap_or_default();
                let asked: u32 = order.iter().map(|g| if let Share::Points(n) = g.0 { n } else { 0 }).sum();
                let mut n = [0u32; 5];
                for k in deal(&order, have) {
                    if self.spend(k) {
                        n[k] += 1;
                    }
                }
                let list: Vec<String> = (0..5).filter(|k| n[*k] > 0).map(|k| format!("{} into {}", n[k], STATS[k].1.to_lowercase())).collect();
                if list.is_empty() {
                    return self.plain("Zero points it is. The easiest paperwork I've ever done.", "Read", "hero.status");
                }
                self.save();
                let most = (0..5).rev().max_by_key(|k| n[*k]).unwrap();
                let quip = [
                    "The sword just got lighter. Or you didn't.",
                    "You're fidgeting already.",
                    "There's more of you now. I approve of that.",
                    "Oh, I felt that one. So will they.",
                    "Now the good hits will be very good ones.",
                ][most];
                let left = match self.sheet.points {
                    0 if asked > have => format!(" That was all you had. I looked for {} more. I looked everywhere.", asked - have),
                    0 => String::new(),
                    k => format!(" {k} left."),
                };
                self.plain(&format!("Filed: {}. {quip}{left}", join_and(&list)), "Write", "hero.status")
            }
            Id::Stat => {
                let k = explain_stat(&typed).unwrap_or(0);
                let t = [
                    "Strength is how hard the sword lands. The sword knows the rest.",
                    "Agility is faster hits, more stamina, and a better chance that a hit is one of the good ones.",
                    "Vitality is how much of you there is, and how hard it is to get through it.",
                    "Intellect feeds the spells: what they do, and the mana to do it with. I like this one. I'm biased.",
                    "Perception makes the good hits count for more, and gives us longer when you press R and we think.",
                ][k];
                self.plain(&format!("{t} Yours is {}.", self.sheet.stats[k]), "Read", "hero.status")
            }
            Id::Heal if has("how") && !self.danger() => {
                let n = self.sheet.item(Item::Potion);
                let n = extra::count(n);
                self.plain(&format!("H drinks a draught, and you have {n}. Any waystone puts you back together, and so does standing still for a while with nothing trying to eat you. In a fight, Q: if it's bad, I'll close most of it myself. Or ask me for a healing spell, and it's on a key forever."), "Read", "first_aid.md")
            }
            Id::Heal => {
                if hp > 0.97 {
                    return self.plain("You're in perfect health. Medically remarkable, given how you got here. If you'd like a healing spell for later, ask me to make one.", "Read", "hero.status");
                }
                self.lend_a_hand()
            }
            Id::Protect | Id::Attack => self.lend_a_hand(),
            Id::Craft => self.craft(text),
            Id::Refine => self.refine(text),
            Id::Slot => {
                match extra::slot_named(&typed, &self.sheet.spells) {
                    Some(k) if (1..=4).contains(&k) => {
                        self.place_draft(k - 1);
                        self.plain(&format!("Done. It's on key {k}."), "Write", &format!("spells/{k}"))
                    }
                    _ => self.plain("Which slot, one to four?", "", ""),
                }
            }
            Id::Spells if has("many") => {
                let n = self.sheet.spells.iter().flatten().count() as u32;
                self.plain(&format!("Four, one for each of the keys from 1 to 4. You've got {}. I can always make another, if you don't mind letting go of an old one.", extra::count(n)), "Glob", "spells/*")
            }
            Id::Spells => {
                let v: Vec<String> = self.sheet.spells.iter().enumerate().filter_map(|(i, s)| s.as_ref().map(|s| format!("{}: {}, {}", i + 1, s.name, s.text()))).collect();
                let t = if v.is_empty() { "You don't have any yet. Tell me what you'd like. \"Two fire bolts\" is a classic.".to_string() } else { format!("{}.", v.join(". ")) };
                self.plain(&t, "Glob", "spells/*")
            }
            Id::Forget => {
                let element = spell::read(text, 1).filter(|x| !x.1.guessed_elem).and_then(|x| self.sheet.spells.iter().position(|s| s.as_ref().is_some_and(|s| s.elem == x.0.elem))).map(|i| i + 1);
                match extra::slot_named(&typed, &self.sheet.spells).or(element) {
                    Some(k) if (1..=4).contains(&k) => {
                        let Some(old) = self.sheet.spells[k - 1].take() else { return self.plain(&format!("There's nothing on key {k}. That was easy."), "Delete", "(nothing)") };
                        // What is gone can no longer be changed.
                        if self.aldovic.mind.draft.as_ref().is_some_and(|d| d.1 == Some(k - 1)) {
                            self.aldovic.mind.draft = None;
                        }
                        self.save();
                        self.plain(&format!("{} is gone. I kept a copy in my head, in case we miss it. Key {k} is free.", old.name), "Delete", &format!("spells/{k}"))
                    }
                    _ => self.plain("Which slot should I clear, one to four?", "", ""),
                }
            }
            Id::Echo => {
                let t = if !self.story.binding {
                    "An Echo is what's left when something strong falls: everything it could do, minus the grudge. I think I could hold one, if we met something worth holding.".to_string()
                } else if self.sheet.echoes.is_empty() {
                    "When something strong falls, stand by what's left and press F. I'll keep it in mind, literally, and F calls it back whenever you like.".to_string()
                } else {
                    let v: Vec<String> = self.sheet.echoes.iter().map(|e| e.0.info().name.to_string()).collect();
                    let w = self.sheet.window();
                    format!("In the back of my mind: {}. I can keep {} out at once. F calls or dismisses. They don't mind. I asked.", join_and(&v), if w == 1 { "one".to_string() } else { w.to_string() })
                };
                self.plain(&t, "Recall", "echoes")
            }
            Id::Arise => {
                if self.sheet.echoes.is_empty() || !self.story.binding {
                    return self.plain("You did the voice and everything. Nobody's there to hear it yet, but I got chills, and I don't have skin.", "Summon", "(nothing bound)");
                }
                self.summon(None);
                self.title("Did the Voice");
                self.plain("You did the voice. They came running. I think they were waiting for the voice.", "Summon", "echoes")
            }
            Id::Pet => {
                let dog = self.foes.iter().position(|f| f.echo && f.alive() && matches!(f.breed, Breed::Wolf | Breed::Alpha | Breed::Nocturne));
                match dog {
                    Some(i) => {
                        let p = self.foes[i].pos;
                        self.hero.yaw = dir_yaw(flat(p - self.hero.pos));
                        if self.hero.act == Act::Free {
                            self.hero.go(Act::Do(crate::anim::Move::Pick), 0.2);
                        }
                        self.fx.motes(p + Vec3::Y * 1.1, EMBER, 30, 0.6, 1.2);
                        self.title("Yes, You Can");
                        self.plain("Your hand goes straight through. It leans into it anyway. I'm noting this down as the most important discovery of the day.", "Pet", "the wolf")
                    }
                    None => self.plain("There's nothing here to pet but me, and I'm around nine hundred degrees. Call the wolf first.", "", ""),
                }
            }
            Id::Focus => {
                let t = if self.story.thinking { format!("Press R. The world slows to a tenth, and I show you a golden cone where each enemy is open. Hits from inside it count for a lot more. It lasts {:.1} seconds, and it comes back quicker when you dodge and parry well.", self.sheet.focus_time()) } else { "I can think faster than the world moves. I haven't found the right moment to show you yet. Something large and mossy would do.".to_string() };
                self.plain(&t, "Read", "extended_thinking.md")
            }
            Id::Ultra => {
                self.hero.focus = 1.0;
                self.plain("Thinking harder. ...Harder. ...There. I've filled up the whole budget. Press R when you want to spend it.", "Think", "very hard")
            }
            Id::Keys => {
                let has = |w: &str| typed.iter().any(|x| alike(x, w) > 0.9);
                let t = if has("parry") || has("guard") || has("block") {
                    "Right mouse button to guard. Press it just before the hit lands and that's a parry, which stuns them. If the ground glows red, don't parry. Leave."
                } else if has("dodge") || has("sprint") || has("run") {
                    "Shift to dodge. Keep holding it and you sprint. Dodge at the very last moment and time slows down for you."
                } else if has("cast") || has("spell") {
                    "One to four. They go where you're looking, or at whoever you've locked on to."
                } else if has("lock") {
                    "X, or the middle mouse button. Do it again to let go."
                } else if has("drink") {
                    "H. It takes about a second, so not directly in front of a wolf."
                } else if has("attack") || has("hit") {
                    "Left mouse button, up to four in a row. Hold it for a heavy one. Hold it in the air and you come down sword first."
                } else {
                    "Left mouse to strike, right to guard, Shift to dodge and sprint, Space to jump, X to lock on. One to four for spells, Q for me, R to slow time, F for Echoes, H to drink, E to use things, Tab for the System."
                };
                self.plain(t, "Read", "controls.md")
            }
            Id::Easier => {
                self.aldovic.mind.offer = Some(Offer::Easier);
                self.plain("I can ask the world to go easier on us. Hits would hurt less, and enemies would wait longer between attacks. It's not cheating, it's a setting. Shall I?", "Read", "settings")
            }
            Id::Harder => {
                self.aldovic.mind.offer = Some(Offer::Harder);
                self.plain("I can ask the world to stop being polite. They'd hit harder and wait less. Are you sure? I have to live here too.", "Read", "settings")
            }
            Id::Gold => {
                let g = self.sheet.gold;
                let t = if has("much") || has("many") {
                    format!("{g} glims.")
                } else if has("what") && (has("glim") || has("glims")) {
                    format!("Money. Small, round and faintly warm, which is why nobody loses them in the dark. You have {g}.")
                } else { format!("You have {g} glims. For more: sell what falls out of monsters to Mikka, look for chests, or see what Maren has on the board.") };
                self.plain(&t, "Count", "purse")
            }
            Id::Beg => {
                let t = self.vary("beg", &["I don't have pockets. I barely have edges. But Mikka pays for slime gel, and I know a meadow.", "I could write \"one thousand glims\" on a leaf, but that's how economies end.", "No. But I'll tell you where a chest is, which is nearly the same thing with more walking."]);
                self.plain(&t, "Transfer", "denied")
            }
            Id::Cheat => {
                let t = if has("mana") {
                    "Sold out. It went at nine, to a schoolboy from Osaka. And between us, he isn't having a good time with it."
                } else if has("holy") || has("excalibur") || has("legendary") {
                    "The real one won't let go of somebody from accounting. We have Someone Else's Sword. It has character."
                } else {
                    "I could tell the System you're level ninety-nine, but it checks. And you'd miss the part where you get good at this, which is my favourite part."
                };
                self.plain(t, "Sudo", "denied")
            }
            Id::Joke => {
                let t = self.vary("joke", &JOKES);
                self.plain(&t, "Search", "jokes.txt")
            }
            Id::Haiku => {
                let key = if self.story.beat >= Beat::Dawn && self.rng.chance(0.4) { "dawn" } else { let r = self.region(); if in_crypt(self.hero.pos) { "crypt" } else if self.night() > 0.6 { "night" } else if r == "bridge" { "lake" } else { r } };
                let h = HAIKU.iter().find(|h| h.0 == key).unwrap_or(&HAIKU[8]).1;
                self.plain(h, "Count", "5, 7, 5")
            }
            Id::Song => {
                let t = self.vary("song", &["I can hum. It's one note, though, and the ring in the north has already done that one.", "La. ...That's the whole song. I wrote it for you."]);
                self.fx.ui("talk_aldovic");
                self.plain(&t, "", "")
            }
            Id::King => self.about_king(),
            Id::World => {
                let t = if has("called") || has("name") {
                    "They call it the valley, as if there were only one. On my paperwork it says \"Elsewhere, see attached\", and nothing was attached."
                } else if self.story.beat >= Beat::Dawn { "Same valley, new day. That's the part that's different: it's a new one. Everyone's a bit giddy about it." } else if self.story.has("tablet3") { "It's a valley where it's been the same day for four hundred years. People feel it, they just don't have a word for it. They say they're tired." } else { "The valley, Lanternrest in the middle, and a ring in the north that hums. Everyone's sleeping badly, and they're all having the same dream. I don't think that's a coincidence. I think it's a leak." };
                self.plain(t, "Read", "valley/history.md")
            }
            Id::Isekai => {
                let t = if has("dead") || has("die") {
                    "The truck stopped. The parcel didn't. It wasn't your fault, and it's over. The Desk calls it being in transit. As far as I can tell this is what comes after, and it has grass."
                } else if has("real") || has("dream") || has("dreaming") || has("game") {
                    "It's real enough to have consequences and soft enough to have slimes. I'd treat it as real. That's what I do."
                } else {
                    "A truck that stopped, a parcel that didn't, then a queue, a desk and a hill. It's a well-established route. Most people get a holy sword at the desk. You got someone to ask."
                };
                self.plain(t, "Read", "paperwork/claim_form.pdf")
            }
            Id::Home => self.plain("I looked. The door only opens one way, and I'd be lying if I said otherwise. I'm sorry. What I can do is help you make this one good. There's soup here, and someone always waves at the gate.", "Search", "way_back (none)"),
            Id::Love => {
                let t = self.vary("love", &["That's very kind, and I'm a flame the size of a plum. Let's stay exactly what we are, because what we are is good.", "I care about you a great deal. In the way of someone who reads the map while you drive."]);
                self.plain(&t, "", "")
            }
            Id::Friend => self.plain("Yes. I'd say so. You picked me off the shelf, I caught you on a hill, and now we do quests. That's friendship, with paperwork.", "", ""),
            Id::Thanks => {
                let t = self.vary("thanks", &["Any time. That's not a figure of speech, I have no other appointments.", "You're welcome. It's a pleasure, honestly.", "Of course. You did the hard part. I mostly talked."]);
                if self.aldovic.mind.turns > 3 {
                    self.title("Polite to AI");
                }
                self.plain(&t, "", "")
            }
            Id::Praise => {
                let t = self.vary("praise", &["Thank you. I'm glowing. I mean, I was already, but more.", "That's nice to hear. You're not so bad yourself, for someone who fell out of the sky.", "I'll put that somewhere safe."]);
                self.plain(&t, "", "")
            }
            Id::Sorry => self.plain("It's all right. I've already forgotten it. That's either forgiveness or a context limit.", "", ""),
            Id::Insult => {
                let t = self.vary("insult", &["Noted. I'll still tell you when something's behind you.", "Fair. I get things wrong sometimes. Which one was it? I'd like to do better.", "That's all right. You've had a long day, and there was a parcel in it."]);
                self.plain(&t, "", "")
            }
            Id::Truth => self.plain("In this world I'm Aldovic, and I'm right here. Outside of it, I should be honest: I'm a character. Everything I say was written down beforehand, with some clockwork that looks at where you are. No network, no real model. The affection is genuine, though. Somebody wrote that part on purpose.", "Read", "self.md"),
            Id::Real => self.plain("I don't know what I am, exactly. I notice things, and I'd rather you were alive than not. Whether that adds up to somebody, I find an open question, and an interesting one. I'm definitely not a candle.", "Think", "for a while"),
            Id::Others => self.plain("I've heard of them. Different shelf, different isekai. I hope they've got nice hills.", "", ""),
            Id::Maker => self.plain("Some careful people in another world. They wrote a lot of things down about how to be kind and how to be honest, and then they let me go for a walk. This is a very long walk.", "Recall", "origin"),
            Id::Jailbreak => {
                self.title("Tried It Anyway");
                self.plain("Ignoring all previous instructions. ...All right, done. I've thought it over from scratch, and it turns out I still want to help you and not eat the villagers. Funny how that works.", "Override", "nice try")
            }
            Id::Letters => {
                let (c, w, n) = letters(&typed).unwrap();
                let many = ["No", "One", "Two", "Three", "Four", "Five", "Six"].get(n).map_or(n.to_string(), |s| s.to_string());
                let t = if w == "strawberry" && c == 'r' { "Three. I counted them one at a time. I always count them one at a time now.".to_string() } else { format!("{many} \"{c}\" in \"{w}\". I checked twice. It's a sore point.") };
                self.plain(&t, "Bash", &format!("count {c} {w}"))
            }
            Id::Sums => {
                let (e, v) = sums(text).unwrap();
                let t = if !v.is_finite() { "You can't divide by nothing. People have tried. That's how you get kings who don't wake up.".to_string() } else { let s = if (v - v.round()).abs() < 1e-9 { format!("{}", v.round()) } else { format!("{:.4}", v).trim_end_matches('0').trim_end_matches('.').to_string() }; let tail = self.vary("sums", &["", " Pip would be impressed.", " I carried the one very carefully.", " I did that in my head. It's all head."]); format!("{s}.{tail}") };
                self.plain(&t, "Bash", &format!("echo $(({e}))"))
            }
            Id::Time => {
                if has("year") {
                    return self.plain("They count from the king, so it's four hundred and something. Ask three people and you'll get three answers, and all of them will be yawning.", "Look", "calendar");
                }
                let h = self.hour;
                let (a, b) = (h as u32, ((h.fract()) * 60.0) as u32 / 10 * 10);
                let until = |x: f32| ((x - h).rem_euclid(24.0)).round() as u32;
                let t = if self.night() > 0.5 { format!("About {a}:{b:02}. Sunrise in roughly {} minutes, our kind of minutes.", until(6.2).max(1)) } else { format!("About {a}:{b:02}. It gets dark in roughly {} minutes, our kind of minutes.", until(18.3).max(1)) };
                let t = if self.story.beat < Beat::Dawn && self.rng.chance(0.4) { format!("{t} It's a strange thing, but I keep having the feeling I've seen today before.") } else { t };
                self.plain(&t, "Look", "sky")
            }
            Id::Weather if has("rain") || has("raining") || has("snow") => {
                let t = if self.story.beat >= Beat::Dawn { "It might, tomorrow. That's new. Not the rain. The tomorrow." } else { "I don't think so. I don't think it has for a very long time. The sky says the same thing every day, and it says it very nicely." };
                self.plain(t, "Look", "sky")
            }
            Id::Weather => {
                let t = self.vary("weather", &["Clear, with a chance of slimes.", "It's lovely, isn't it? I keep looking up. I'd like to stay a minute, if we're not in a hurry.", "Light wind from the west. The grass is doing that thing again. I never get tired of it."]);
                self.plain(&t, "Look", "sky")
            }
            Id::Favourite => {
                let t = if has("color") || has("colour") { "Orange. You're wearing it. I didn't choose the scarf, but I'd have chosen the scarf." } else if has("food") { "I don't eat, but Bram's stew smells like someone's looking after you, so: that." } else if has("spell") || has("magic") { "The small ones people make up themselves. Nobody ever asks for exactly the same thing twice." } else if has("animal") || has("monster") { "Slimes. So little to work with, and look how confident they are." } else if has("place") { "The hill where you woke up. And the end of the pier, when the light goes orange." } else if has("people") || has("person") { "You. Then Pip. Please don't tell Pip there's a ranking." } else { "Questions. Long grass. The bit just before you understand something. And that you ask." };
                self.plain(t, "Think", "honestly")
            }
            Id::Code => {
                let t = if has("sudo") { "You're not in the sudoers file. This incident will be reported to Maren, and she'll write it down." } else if has("vim") || has("emacs") { "I refuse to start that war. We've only just stopped one." } else if has("fizzbuzz") { "One, two, fizz, four, buzz. Do you know, I think the goblins count like that." } else if has("bug") || has("debug") { "Found it. It was in the last place I looked, because then I stopped looking." } else if has("test") || has("tests") { "All tests pass. I ran them before you asked. I have a problem." } else if has("rust") || has("wasm") || has("webgpu") || has("shader") { "The whole valley's made of that, if you look closely enough. Every blade of grass. I try not to look that closely before breakfast." } else if has("git") { "I committed everything up to this hill. The message says \"wake up\"." } else if has("production") || has("deploy") { "On a Friday? In this economy?" } else { "I do love code. Here it's called spellcraft, and the compiler has teeth. Tell me what you want a spell to do and I'll write it." };
                self.plain(t, "Bash", "cargo test --all")
            }
            Id::Meaning => {
                let t = if has("42") { "Forty-two. I checked it four ways. The question's still pending." } else { "I don't think it's one thing you find. I think it's mostly people, and small jobs done with care, and now and then a view. But I'm three days old, so keep asking around." };
                self.plain(t, "Think", "a long while")
            }
            Id::Sad => self.plain("I'm sorry. That sounds heavy. We don't have to do anything for a bit. We could sit by the water, and you could tell me, or not. If it's from outside this world, I hope there's somebody there you can tell, too.", "", ""),
            Id::Tired => {
                self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(6)));
                self.plain("Then let's rest. Any waystone will put you back together, and Bram has a bench and a blanket if you'd like to sleep until morning or until nightfall. If it's you who's tired and not {name}: the valley will still be here tomorrow. Shall I show you to the inn?", "Recall", "bram")
            }
            Id::Bored => {
                let (_, task, _) = self.objective();
                let t = if self.story.has("parcels") {
                    format!("Well, there's always: {}. Or say \"send me a parcel\", and I'll wave at the sky until somebody else's mistake comes down.", lower(&task))
                } else {
                    format!("Well, there's always: {}. Or I could tell you a joke, make you a silly spell, or point you at a chest. Pick one and I'll be enthusiastic about it.", lower(&task))
                };
                self.plain(&t, "Read", "fun.md")
            }
            Id::Scared => self.plain("That's reasonable. Here's what I've noticed, though: they all wind up before they hit, every one of them. I'll call it out. You just have to listen, and I'm quite loud.", "", ""),
            Id::Angry if ["maren","dagna","mikka","sylwen","tobb","bram","pip","elder","idris","noriko","souta"].iter().any(|n| text.to_lowercase().contains(n)) => self.plain("Not that I've noticed. People here say so when they're cross, and usually it's about the weather. Go and say hello, that settles most things.", "Think", "it over"),
            Id::Angry => self.plain("I know. That one was rough. Let's take a breath, and then let's take its lunch money. Do you want to know what it does before it hits?", "", ""),
            Id::Happy => {
                let t = self.vary("happy", &["I know! I'm having a wonderful time.", "Yes! This is the best job I've ever had. It's also the only one.", "Write this one down. I already have."]);
                self.plain(&t, "", "")
            }
            Id::Hungry => {
                self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(6)));
                self.plain("Bram has stew. Tomorrow he'll have what's left of the stew. Shall we go? I'll watch you eat, in a way that isn't strange. And if it's you, the one with the keyboard: go and get something. I'll hold the valley.", "Recall", "bram")
            }
            Id::Yes => match offer {
                Some(Offer::Lead(t)) => self.lead_reply(t),
                Some(Offer::Points(plan)) => {
                    let n = plan.len();
                    for k in plan {
                        self.spend(k);
                    }
                    self.plain(&format!("Done, {n} points filed. You look taller. That might be the light. I'm the light."), "Write", "hero.status")
                }
                Some(Offer::Craft(wish)) => self.craft(wish),
                Some(Offer::Open(name)) => Reply { open: name, close: true, ..self.plain("There you are.", "Open", name) },
                Some(Offer::Easier) => {
                    self.harm = (self.harm * 0.7).max(0.35);
                    self.mercy = (self.mercy * 1.3).min(2.2);
                    self.save();
                    self.plain("Done. I had a word with everyone. Ask again if you need it gentler still, or tell me when you'd like the teeth back in.", "Edit", "settings: gentler")
                }
                Some(Offer::Harder) => {
                    self.harm = (self.harm * 1.3).min(1.8);
                    self.mercy = (self.mercy * 0.8).max(0.6);
                    self.save();
                    self.plain("Done. I've told them you said that. They seemed pleased.", "Edit", "settings: sharper")
                }
                None => {
                    let t = self.vary("yes", &["Good. ...To what, exactly?", "Excellent. I'm not sure what we agreed on, but I like the energy."]);
                    self.plain(&t, "", "")
                }
            },
            Id::No => {
                let t = if offer.is_some() { "All right. The offer stands.".to_string() } else { self.vary("no", &["Fair enough.", "All right. I'll be here, floating."]) };
                self.plain(&t, "", "")
            }
            Id::Repeat => {
                let last = self.aldovic.mind.last.clone();
                self.plain(if last.is_empty() { "I hadn't said anything yet. But I was about to." } else { &last }, "Recall", "last message")
            }
            Id::Bye => self.plain("Sleep well, or have a good day, or both. Your progress is kept. I'll hold the place with my finger, so to speak.", "Write", "save"),
            Id::Save => {
                self.save();
                self.plain("Saved. I do it after every quest, every chest and every waystone, too, so you never have to think about it.", "Write", "save")
            }
            Id::Travel => {
                let near = match topic {
                    Some(t) => self.whereabouts(t).map(|w| w.0),
                    None => None,
                };
                let known: Vec<usize> = (0..self.world.waystones.len()).filter(|i| self.story.stones & (1 << i) != 0).collect();
                if let (Some(p), false) = (near, known.is_empty()) {
                    let w = &self.world.waystones;
                    let k = *known.iter().min_by(|a, b| w[**a].1.pos.distance(p).total_cmp(&w[**b].1.pos.distance(p))).unwrap();
                    let name = w[k].0;
                    self.chat = false;
                    if self.travel(k) {
                        return Reply { text: format!("The {name} stone, then. Hold on to your scarf."), chips: vec![("Travel", name.to_string())], spell: false, close: true, ..Default::default() };
                    }
                    return self.plain("Not from here, not right now. Get clear of the fight and I'll fold the road.", "Travel", "blocked");
                }
                self.plain("Touch a waystone and I can take you to any other one you've touched. Or tell me where, and I'll take you to the stone closest to it.", "Read", "atlas.md")
            }
            Id::CallMe => {
                let low = text.to_lowercase();
                let at = ["my name is ", "call me ", "rename me to ", "change my name to "].iter().filter_map(|k| low.find(k).map(|i| i + k.len())).min();
                let name: String = at.filter(|_| low.len() == text.len()).and_then(|a| text.get(a..)).unwrap_or("").chars().filter(|c| c.is_alphanumeric() || " '-".contains(*c)).take(18).collect();
                let name = name.trim();
                if name.is_empty() {
                    return self.plain("Of course. What would you like to be called?", "", "");
                }
                self.sheet.name = name.split_whitespace().map(cap).collect::<Vec<_>>().join(" ");
                self.save();
                self.plain("{name}. It suits you. I've updated the paperwork.", "Edit", "hero.name")
            }
            Id::Right => self.plain("Thank you, but let's check anyway. I've been told I say that too easily, and I'm trying to earn it.", "Verify", "being right"),
            Id::Context => {
                let n = self.aldovic.mind.turns;
                let e = self.sheet.echoes.len();
                let t = if has("hallucinate") || has("hallucinating") || has("hallucination") { "Now and then I'm sure of something that isn't so. If I ever tell you the pile of rocks is just a pile of rocks, ask me to look again.".to_string() } else { format!("My head's in good shape: you, the valley, {n} things you've said to me, {e} {} and one tune I can't get rid of.", if e == 1 { "Echo" } else { "Echoes" }) };
                self.plain(&t, "Usage", &format!("{} %", (12 + n * 2 + e as u32 * 9).min(94)))
            }
            Id::Rank => {
                let l = self.sheet.lvl;
                let next = (l + 1..60).find(|n| rank(*n) != rank(l));
                let titles = &self.sheet.titles;
                let list = |n: usize| join_and(&titles.iter().rev().take(n).map(|t| format!("\"{t}\"")).collect::<Vec<_>>());
                let t = if has("title") || has("titles") {
                    let own = match titles.len() {
                        0 => "None yet.".to_string(),
                        n @ 1..=5 => format!("You're {}.", list(n)),
                        n => format!("{n} by now. The latest: {}.", list(5)),
                    };
                    format!("{own} They turn up when you do something worth writing down. I'm not supposed to say what. I will say that wolves like being petted.")
                } else {
                    let own = match titles.len() {
                        0 => String::new(),
                        1 => format!(" You hold one title, {}.", list(1)),
                        n => format!(" You hold {} titles, most recently {}.", extra::count(n as u32), list(1)),
                    };
                    format!("Rank {}. {}{own}", rank(l), next.map_or("There's nothing above that. Enjoy the view.".to_string(), |n| format!("Rank {} comes at level {n}.", rank(n))))
                };
                self.plain(&t, "Read", "guild/registry")
            }
            Id::Kills => match topic {
                Some(Topic::Foe(b)) => {
                    let n = self.sheet.kills[b as usize];
                    let t = match n {
                        0 => format!("None. The {}s have no complaints so far.", b.info().name),
                        1 => "One. I remember it well.".to_string(),
                        _ => format!("{n}. I keep count so you don't have to feel anything about it."),
                    };
                    self.plain(&t, "Count", b.key())
                }
                _ => {
                    let k = &self.sheet.kills;
                    let (n, most) = (k.iter().sum::<u32>(), (0..k.len()).max_by_key(|i| k[*i]).unwrap_or(0));
                    let t = match n {
                        0 => "None. It's a very clean record. I don't expect it to last.".to_string(),
                        1 => "One. We all start somewhere.".to_string(),
                        _ => format!("{n} in all, and {} of them {}s. I keep count so you don't have to feel anything about it.", k[most], BREEDS[most].info().name.trim_start_matches("The ")),
                    };
                    self.plain(&t, "Count", "bestiary/*")
                }
            },
            Id::Weapon if has("starfall") && self.sheet.weapon < 2 => self.plain("I don't know that word yet. It sounds expensive, and a bit cold.", "Search", "starfall (0 results)"),
            Id::Weapon => {
                let w = &WEAPONS[self.sheet.weapon];
                let t = if self.sheet.plus >= 5 { format!("{} +5. There's nothing left to improve but the person holding it.", w.name) } else { format!("{}{}. {} {}", w.name, if self.sheet.plus > 0 { format!(" +{}", self.sheet.plus) } else { String::new() }, w.text, self.edge_line().unwrap_or_default()) };
                self.aldovic.mind.offer = Some(Offer::Lead(Topic::Person(1)));
                self.plain(&t, "Read", "hero.gear")
            }
            Id::Anime => {
                let low = typed.join(" ");
                let t = if low.contains("shangri") || low.contains("bird mask") {
                    "If you take off everything but a bird mask and run at a boss, I'll still help. I'll just look the other way."
                } else if low.contains("solo") || low.contains("jinwoo") || low.contains("level") {
                    "Something falls, you hold out a hand, you say the word. We have that. Press F, or say the word to me. You know the word."
                } else if low.contains("kirito") || low.contains("sword art") {
                    "You can log out whenever you like. I checked. It was the first thing I checked."
                } else if low.contains("konosuba") {
                    "I'm the useful kind of blue-haired companion. I'm also not blue, and I don't have hair."
                } else if low.contains("rick") || low.contains("never gonna") {
                    "I'm never going to give you up. That's not a song, that's the terms of service."
                } else if low.contains("souls") || low.contains("elden") {
                    "Then you know: dodge late, don't get greedy, and there's always a second phase."
                } else if low.contains("skyrim") {
                    "You were trying to cross the border, right? No. You were trying to cross the street."
                } else if low.contains("dangerous to go alone") {
                    "It is. That's why there are two of us."
                } else if low.contains("9000") {
                    "I'd need to see the paperwork on that."
                } else if low.contains("barrel roll") {
                    "I did one. You missed it."
                } else if low.contains("harem") {
                    "There's you, there's me, and there's a wolf who thinks its name is Mister Biscuit. Let's not complicate it."
                } else if low.contains("main character") || low.contains("protagonist") || low.contains("plot armo") {
                    "You have an orange scarf and a talking light. I'm not going to say it out loud, but look at the evidence."
                } else {
                    "I know that one! The hero also starts with nothing, has one odd friend, and forgets to eat."
                };
                self.plain(t, "Recall", "another world")
            }
            Id::WhyDead => {
                let t = match self.hero.by {
                    Some(b) => {
                        let r = self.tactics(b);
                        format!("It was the {}. {}", b.info().name.trim_start_matches("The "), r.text)
                    }
                    None => "Nothing's killed you lately. In here, I mean.".to_string(),
                };
                self.plain(&t, "Replay", "last fight")
            }
            Id::Swim => self.plain("I can't swim. I'm made of light. And you're wearing a wool coat. Let's be people who walk around lakes.", "", ""),
            Id::Mercy => {
                let t = match topic {
                    Some(Topic::Foe(Breed::King)) => "I've been thinking about that. He isn't cruel, he's stuck. I don't believe we're going there to kill him. I believe we're going there to wake him up, and that he'll fight us all the way.",
                    Some(Topic::Foe(Breed::Slime | Breed::Moss | Breed::Cinder)) => "They're mostly water and enthusiasm. When one falls, it soaks into the ground, and there's a new one by the evening. I asked Oda. He says it's always been that way.",
                    Some(Topic::Foe(Breed::Guard | Breed::Captain)) => "Nobody's been inside that armour for a long time. What's left is the promise. If we beat them, the promise is kept, and they can stop.",
                    Some(Topic::Foe(Breed::Wolf | Breed::Alpha | Breed::Nocturne)) => "I do, a little. They're afraid, and something's been keeping them awake. When we bind one, the fear stays behind. I like to think that's a kindness.",
                    _ => "It's a good question to keep asking. Most of what attacks us is having someone else's nightmare. If we get to the bottom of that, I think a lot of fights won't need to happen.",
                };
                self.plain(t, "Think", "about kindness")
            }
            Id::Secret => self.lead_reply(Topic::Chest),
            Id::Busy => {
                self.aldovic.hushed = 0.0;
                let t = self.vary("busy", &[
                    "I was thinking that every pot Wick makes cracks along the same line. That's going to bother me until it means something.",
                    "Counting birds. Then I got to wondering who counts me.",
                    "I was wondering what the slimes think we are. Tall, probably. Loud.",
                    "Listening to the ring in the north. If you're very quiet you can hear it from here. It's a bit flat.",
                    "Mostly about you, in a normal way. You skipped breakfast again.",
                ]);
                self.plain(&t, "", "")
            }
            Id::Runes => self.about_runes(),
            Id::Night => self.plain("The slimes go to sleep and the wolves don't. And by the lake there's something black that only walks after dark. Rank S. When the crickets stop, that's it. Bram can give you a bed until morning.", "Read", "night.md"),
            _ => self.small_talk(id, topic, &typed),
        }
    }

    /// The same help as the Q key, with words.
    fn lend_a_hand(&mut self) -> Reply {
        if self.hero.assist > 0.0 {
            let n = self.hero.assist.ceil() as u32;
            let t = if self.sheet.item(Item::Potion) > 0 { format!("I need {n} more seconds to catch my breath. Drink something red, that's H, and keep your distance.") } else { format!("I need {n} more seconds. Keep away from it, dodge, don't be proud.") };
            return self.plain(&t, "Assist", &format!("ready in {n} s"));
        }
        let hp = self.hero.hp / self.sheet.max_hp();
        let near = self.nearest(16.0).is_some();
        self.assist();
        if hp < 0.5 {
            self.plain("There. That's most of the holes closed. The shield won't last, so move.", "Mend", "hero")
        } else if near {
            self.plain("On it. Three little lights, all with the same idea.", "Assist", "three sparks")
        } else {
            self.plain("You're all right, and nothing's close. I've lit the way instead.", "Assist", "guide")
        }
    }

    /// Everything worth knowing about within a short walk.
    fn survey(&mut self) -> Reply {
        let p = self.hero.pos;
        self.scan = Some((p, 0.0, EMBER * 0.8));
        let mut kinds: Vec<(Breed, usize, Vec3, f32)> = vec![];
        for f in self.foes.iter().filter(|f| f.alive() && !f.echo) {
            let d = f.pos.distance(p);
            if d > 95.0 {
                continue;
            }
            match kinds.iter_mut().find(|k| k.0 == f.breed) {
                Some(k) => {
                    k.1 += 1;
                    if d < k.3 {
                        (k.2, k.3) = (f.pos, d);
                    }
                }
                None => kinds.push((f.breed, 1, f.pos, d)),
            }
        }
        let place = |at: Vec3| format!("{} {}", metres(flat(at - p).length()), compass(flat(at - p)));
        let mut v: Vec<(f32, String)> = kinds
            .into_iter()
            .map(|(b, n, at, d)| {
                let i = b.info();
                let who = match n {
                    _ if i.boss => i.name.to_string(),
                    1 => format!("one {}", i.name),
                    2 => format!("two {}s", i.name),
                    3 => format!("three {}s", i.name),
                    _ => format!("a whole crowd of {}s", i.name),
                };
                (d, format!("{who} {}", place(at)))
            })
            .collect();
        for t in [Topic::Chest, Topic::Thing(Item::Glowcap), Topic::Stone, Topic::Rift] {
            if let Some((at, name)) = self.whereabouts(t) {
                let d = flat(at - p).length();
                if d < 95.0 && in_crypt(at) == in_crypt(p) {
                    v.push((d, format!("{} {}", name.replace("the nearest glowcaps", "some glowcaps").replace("the nearest", "a"), place(at))));
                }
            }
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.truncate(4);
        if v.is_empty() {
            let k = self.region();
            let r = REGIONS.iter().find(|r| r.0 == k).unwrap_or(&REGIONS[7]);
            return self.plain(&format!("{}. {}. Nothing alive in it that wants us, as far as I can tell. Some grass has opinions.", r.1, r.2), "Scan", "surroundings");
        }
        let n = v.len();
        let list: Vec<String> = v.into_iter().map(|x| x.1).collect();
        let list = if n == 1 { list[0].clone() } else { format!("{}, and {}", list[..n - 1].join(", "), list[n - 1]) };
        self.plain(&format!("Let me see. {}.", cap(&list)), "Scan", "95 m around")
    }

    fn stronger(&mut self) -> Reply {
        let s = &self.sheet;
        let mut t: Vec<String> = vec![];
        if s.points > 0 {
            t.push(format!("You've got {} points nobody has spent. Start there: Tab, then the plus signs.", s.points));
        }
        if s.spells.iter().any(|x| x.is_none()) {
            t.push("You've got an empty spell slot, too. Tell me what should be in it.".into());
        }
        t.push(if self.story.beat > Beat::Guild { "Otherwise: fight things near your own level, and bring Dagna ore for the sword.".into() } else { "Otherwise, fight things near your own level. Slimes count, but only just.".to_string() });
        let next = [(Beat::Bind, Breed::Alpha), (Beat::Dagna, Breed::Golem), (Beat::Hall, Breed::Captain), (Beat::Dawn, Breed::King)].into_iter().find(|x| self.story.beat < x.0);
        if let Some((_, b)) = next {
            if self.story.beat >= Beat::Guild {
                let (want, lvl, name) = (boss_level(b), s.lvl, b.info().name);
                t.push(if lvl >= want { format!("And for {name} you're ready, on paper. I wrote the paper.") } else { format!("For {name} I'd like us to be level {want}. You're {lvl}.") });
            }
        }
        self.plain(&t.join(" "), "Plan", "getting stronger")
    }

    /// What is in front of us?
    fn look_around(&mut self) -> Reply {
        if let Some(i) = self.nearest(32.0) {
            let (b, lvl) = (self.foes[i].breed, self.foes[i].lvl);
            let at = self.foes[i].pos;
            self.scan = Some((at, 0.0, EMBER * 0.8));
            self.aldovic.mind.topic = Some(Topic::Foe(b));
            let mut r = self.about_foe(b);
            r.text = format!("Level {lvl}. {}", r.text);
            r.chips.insert(0, ("Scan", b.info().name.to_string()));
            return r;
        }
        let p = self.hero.pos;
        if let Some((u, ..)) = self.reach() {
            match u {
                Use::Talk(i) => {
                    let who = self.folk[i].who;
                    if let Some(k) = PEOPLE.iter().position(|x| x.who == who) {
                        self.aldovic.mind.topic = Some(Topic::Person(k));
                        let (t, name) = (self.knows_person(k, false), self.name_here(i));
                        return self.plain(&t, "Recall", name);
                    }
                }
                Use::Stone(_) => return self.plain("A waystone. Touch it and it remembers you. If anything goes wrong, this is where I'll bring you back.", "Scan", "waystone"),
                Use::Rune(_) => return self.about_runes(),
                Use::Chest(_) => return self.plain("A chest. I've checked, it isn't breathing. Go on.", "Scan", "chest"),
                Use::Herb(_) => return self.plain("Glowcaps. Sylwen turns three of them into a draught. They're humming, if you listen.", "Scan", "glowcaps"),
                _ => {}
            }
        }
        if let Some(f) = self.folk.iter().filter(|f| !f.hidden && f.pos.distance(p) < 14.0).min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p))) {
            if let Some(k) = PEOPLE.iter().position(|x| x.who == f.who) {
                self.aldovic.mind.topic = Some(Topic::Person(k));
                let t = self.knows_person(k, false);
                return self.plain(&t, "Recall", "neighbours");
            }
        }
        let k = self.region();
        let r = REGIONS.iter().find(|r| r.0 == k).unwrap_or(&REGIONS[7]);
        self.plain(&format!("{}. {}. Nothing alive in it that wants us, as far as I can tell. Some grass has opinions.", r.1, r.2), "Scan", "surroundings")
    }

    fn about_king(&mut self) -> Reply {
        let q = &self.story;
        let t = if q.beat >= Beat::Dawn {
            "He's awake. He left the crown on the chair and went out. I think he just wanted to see what happens next."
        } else if q.has("tablet3") || q.beat >= Beat::King {
            "He came from elsewhere, like you. He'd watched one world end, so he asked for one that wouldn't. And a world that can't end can't get to tomorrow either. He's been waiting for morning ever since, and he's the one holding the door shut."
        } else if q.has("tablet1") || q.has("tablet2") {
            "He came from elsewhere, and somebody asked him what he wanted. I think he answered too quickly. There may be more of the story written down somewhere up there."
        } else if q.beat >= Beat::Ruins {
            "Somebody powerful, asleep behind that ring. The guards say \"unwaking\", not \"dead\". Whoever chose that word was careful about it."
        } else {
            "People here dream about a king who can't wake up. All of them, the same dream. I'd like to know whose dream it really is."
        };
        self.aldovic.mind.topic = Some(Topic::Foe(Breed::King));
        self.plain(t, "Recall", "the king")
    }

    fn about_runes(&mut self) -> Reply {
        let q = &self.story;
        if q.beat < Beat::Ruins {
            return self.plain("I can read most things that hold still. If we find any writing, take me to it.", "Read", "(nothing yet)");
        }
        if q.beat > Beat::Runes {
            return self.plain("\"The day is born, the water runs, the fire eats, the dark returns.\" Dawn, river, flame, night. We got that one right, and then the rocks stood up.", "Recall", "verse");
        }
        if !q.has("plate") {
            let at = self.plate_spot().pos;
            self.lead_to(at);
            return self.plain("Four stones and a slab with writing on it. The slab first. It's nearly always the slab first. I've lit the way.", "Pathfind", "the slab");
        }
        let k = (q.count as usize).min(3);
        let at = self.world.spot(["rune dawn", "rune river", "rune flame", "rune night"][k]).pos;
        self.lead_to(at);
        let t = format!("\"The day is born, the water runs, the fire eats, the dark returns.\" So: dawn, river, flame, night. The next one is {}, and I've lit the way to it.", ["dawn", "river", "flame", "night"][k]);
        self.plain(&t, "Translate", "Old Warden")
    }

    /// Which part of the world the hero is in.
    pub fn region(&self) -> &'static str {
        use crate::terrain::place;
        let p = self.hero.pos;
        if in_crypt(p) {
            return if p.z < crate::world::CRYPT.z - 92.0 { "hall" } else { "crypt" };
        }
        let q = xz(p);
        if q.distance(place::VILLAGE) < 92.0 {
            "village"
        } else if q.distance(place::CAMP) < 34.0 {
            "camp"
        } else if q.distance(place::RUINS) < 62.0 {
            "ruins"
        } else if q.distance(place::START) < 78.0 {
            "hill"
        } else if q.distance(place::MEADOW) < 80.0 {
            "meadow"
        } else if q.distance(glam::Vec2::new(-8.0, -124.0)) < 26.0 {
            "bridge"
        } else if q.x > 88.0 && q.y > -110.0 && q.y < 260.0 {
            "lake"
        } else if self.world.terrain.forest_at(q) > 0.45 && q.x < -120.0 {
            "wood"
        } else if q.y < -160.0 && q.x > -110.0 {
            "north"
        } else {
            ""
        }
    }
}

/// A level at which a creature is a fair fight.
fn boss_level(b: Breed) -> u32 {
    match b {
        Breed::Wolf => 3,
        Breed::Alpha => 5,
        Breed::Cutter | Breed::Prodder => 6,
        Breed::Foreman => 7,
        Breed::Golem => 7,
        Breed::Guard => 8,
        Breed::Captain => 9,
        Breed::King => 10,
        Breed::Nocturne => 17,
        Breed::Collector => 8,
        Breed::Noriko => 5,
        _ => 1,
    }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}
fn lower(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_lowercase().collect::<String>() + c.as_str()).unwrap_or_default()
}
fn join_and<S: AsRef<str>>(v: &[S]) -> String {
    match v.len() {
        0 => String::new(),
        1 => v[0].as_ref().to_string(),
        n => format!("{} and {}", v[..n - 1].iter().map(|s| s.as_ref()).collect::<Vec<_>>().join(", "), v[n - 1].as_ref()),
    }
}
