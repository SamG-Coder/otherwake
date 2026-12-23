//! What the player is pressing, independent of keyboard, mouse or gamepad.

use glam::Vec2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Btn {
    Attack,
    Guard,
    Dodge,
    Jump,
    Lock,
    Use,
    Assist,
    Focus,
    Echo,
    Spell1,
    Spell2,
    Spell3,
    Spell4,
    Potion,
    Walk,
    Resonate,
    /// Faster, without the leap that [`Btn::Dodge`] begins with: a thumb that pushes the stick on
    /// the glass past its edge.
    Run,
}

pub const BTNS: [(&str, Btn); 17] = [
    ("attack", Btn::Attack),
    ("guard", Btn::Guard),
    ("dodge", Btn::Dodge),
    ("jump", Btn::Jump),
    ("lock", Btn::Lock),
    ("use", Btn::Use),
    ("assist", Btn::Assist),
    ("focus", Btn::Focus),
    ("echo", Btn::Echo),
    ("spell1", Btn::Spell1),
    ("spell2", Btn::Spell2),
    ("spell3", Btn::Spell3),
    ("spell4", Btn::Spell4),
    ("potion", Btn::Potion),
    ("walk", Btn::Walk),
    ("resonate", Btn::Resonate),
    ("run", Btn::Run),
];

#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    /// x right, y forward, at most 1 long.
    pub mv: Vec2,
    /// Radians the view was turned since the last frame.
    pub look: Vec2,
    pub zoom: f32,
    held: u32,
    pressed: u32,
}

impl Input {
    pub fn held(&self, b: Btn) -> bool {
        self.held & (1 << b as u32) != 0
    }
    /// Went down since the last frame.
    pub fn pressed(&self, b: Btn) -> bool {
        self.pressed & (1 << b as u32) != 0
    }
    pub fn press(&mut self, b: Btn) {
        if !self.held(b) {
            self.pressed |= 1 << b as u32;
        }
        self.held |= 1 << b as u32;
    }
    pub fn release(&mut self, b: Btn) {
        self.held &= !(1 << b as u32);
    }
    pub fn take(&mut self, b: Btn) -> bool {
        let p = self.pressed(b);
        self.pressed &= !(1 << b as u32);
        p
    }
    /// Lets only these through: what may be pressed, and what may be held.
    pub fn only(&mut self, press: &[Btn], hold: &[Btn]) {
        let bits = |l: &[Btn]| l.iter().fold(0u32, |a, b| a | 1 << *b as u32);
        self.pressed &= bits(press);
        self.held &= bits(hold);
    }
    /// Forgets everything that only counts once.
    pub fn after(&mut self) {
        self.pressed = 0;
        self.look = Vec2::ZERO;
        self.zoom = 0.0;
    }
    pub fn clear(&mut self) {
        *self = Input::default();
    }
}
