//! The browser entry point: builds the world step by step, owns the canvas,
//! feeds input in and passes everything the page shows out as JSON.
#![cfg(target_arch = "wasm32")]

use otherwake_core::body::roughen;
use otherwake_core::doll::Stage;
use otherwake_core::foliage::{leaf, LeafAtlas};
use otherwake_core::game::{chart::chart, Input, BTNS};
use otherwake_core::pack;
use otherwake_core::scene::{DrawList, Library};
use otherwake_core::terrain::Terrain;
use otherwake_core::world::World;
use otherwake_render::{Gpu, Quality, Renderer};
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

/// How many pieces there are to make: the land, the leaves, then everybody.
#[wasm_bindgen]
pub fn parts() -> u32 {
    Stage::parts().len() as u32 + FIRST
}

/// The land, then the leaves in a few helpings, then everybody.
const FIRST: u32 = 1 + HELPINGS;
const HELPINGS: u32 = 4;

/// Makes one of them. Slow, and needs nothing else, so workers do it. `rough` is how much bigger
/// the triangles of people and beasts may be: 1 for a big screen, more for a small one.
#[wasm_bindgen]
pub fn bake(i: u32, rough: f32) -> Vec<u8> {
    roughen(rough);
    match i {
        0 => pack::pack_land(&Terrain::generate()),
        1..FIRST => {
            let share = |k: u32| (k as usize * leaf::COUNT).div_ceil(HELPINGS as usize);
            pack::pack_leaves(&LeafAtlas::paint_some(512, share(i - 1)..share(i)))
        }
        _ => {
            let (mesh, rig) = Stage::make(Stage::parts()[(i - FIRST) as usize]);
            pack::pack(&mesh, rig.as_ref())
        }
    }
}

/// Names of the buttons, in the order that [`Game::button`] counts them.
#[wasm_bindgen]
pub fn buttons() -> String {
    BTNS.map(|b| b.0).join(" ")
}

struct Screen {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    lost: Rc<Cell<bool>>,
}

/// Everything that is still being put together.
#[wasm_bindgen]
pub struct Loader {
    screen: Screen,
    gpu: Option<Gpu>,
    quality: Quality,
    lib: Library,
    leaves: Option<LeafAtlas>,
    world: Option<World>,
    stage: Stage,
    renderer: Option<Renderer>,
}

#[wasm_bindgen]
impl Loader {
    /// Finds the graphics card. `quality` is 0 (low) to 3 (ultra), `scale` see [`Game::scale`].
    pub async fn start(canvas: HtmlCanvasElement, w: u32, h: u32, quality: u32, scale: f32) -> Result<Loader, JsValue> {
        console_error_panic_hook::set_once();
        let err = |s: String| JsValue::from_str(&s);
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas)).map_err(|e| err(e.to_string()))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| err(e.to_string()))?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor { required_limits: Renderer::limits(), ..Default::default() })
            .await
            .map_err(|e| err(e.to_string()))?;
        let lost = Rc::new(Cell::new(false));
        let flag = Flag(lost.clone());
        device.set_device_lost_callback(move |_, _| flag.raise());
        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.iter().copied().find(|f| !f.has_srgb_suffix()).unwrap_or(caps.formats[0]);
        let mut config = surface.get_default_config(&adapter, w.max(1), h.max(1)).ok_or("this canvas cannot be drawn to")?;
        config.format = format;
        config.view_formats.clear();
        surface.configure(&device, &config);
        Ok(Loader {
            screen: Screen { surface, config, lost },
            gpu: Some(Gpu::new(device, queue)),
            quality: Quality { scale: scale.clamp(0.4, 1.0), ..[Quality::LOW, Quality::MEDIUM, Quality::HIGH, Quality::ULTRA][quality.min(3) as usize] },
            lib: Library::default(),
            leaves: None,
            world: None,
            stage: Stage::default(),
            renderer: None,
        })
    }
    /// Something that [`bake`] made. In order, please.
    pub fn part(&mut self, i: u32, bytes: &[u8]) {
        match i {
            0 => self.world = Some(World::build(pack::unpack_land(bytes), &mut self.lib)),
            1..FIRST => {
                let l = pack::unpack_leaves(bytes);
                match &mut self.leaves {
                    None => self.leaves = Some(l),
                    Some(a) => {
                        a.albedo.extend(l.albedo);
                        a.normal.extend(l.normal);
                    }
                }
            }
            _ => self.stage.add(Stage::parts()[(i - FIRST) as usize], pack::unpack(bytes), &mut self.lib),
        }
    }
    /// Hands everything to the graphics card. Needs all the parts.
    pub fn paint(&mut self) {
        let world = self.world.as_ref().expect("the land");
        let leaves = self.leaves.take().expect("the leaves");
        let size = (self.screen.config.width, self.screen.config.height);
        let gpu = self.gpu.take().expect("only once");
        self.renderer = Some(Renderer::new(gpu, self.screen.config.format, size, self.quality, &world.terrain, &leaves, &mut self.lib));
    }
    /// Does a bit of what the card has to prepare. False when all is done.
    pub fn chore(&self) -> bool {
        self.renderer.as_ref().is_some_and(|r| r.gpu.chore())
    }
    pub fn finish(self) -> Game {
        let g = otherwake_core::game::Game::new(self.world.expect("world"), self.stage);
        Game { screen: self.screen, r: self.renderer.expect("renderer"), list: DrawList { cut: true, ..Default::default() }, g, input: Input::default() }
    }
}

/// The browser has one thread, but the callback wants to be sure.
struct Flag(Rc<Cell<bool>>);
unsafe impl Send for Flag {}
unsafe impl Sync for Flag {}
impl Flag {
    fn raise(&self) {
        self.0.set(true);
    }
}

#[wasm_bindgen]
pub struct Game {
    screen: Screen,
    r: Renderer,
    list: DrawList,
    g: otherwake_core::game::Game,
    input: Input,
}

#[wasm_bindgen]
impl Game {
    pub fn button(&mut self, i: u32, down: bool) {
        let Some(b) = BTNS.get(i as usize) else { return };
        if down {
            self.input.press(b.1);
        } else {
            self.input.release(b.1);
        }
    }
    /// Turns the view, in radians.
    pub fn look(&mut self, x: f32, y: f32) {
        self.input.look += glam::Vec2::new(x, y);
    }
    pub fn zoom(&mut self, z: f32) {
        self.input.zoom += z;
    }
    /// x right, y forward.
    pub fn walk(&mut self, x: f32, y: f32) {
        self.input.mv = glam::Vec2::new(x, y).clamp_length_max(1.0);
    }
    /// Lets go of everything.
    pub fn release(&mut self) {
        self.input.clear();
    }

    /// Lets time pass, without a picture.
    pub fn update(&mut self, dt: f32) {
        self.g.update(dt, self.input);
        self.input.after();
    }
    /// The picture of right now. False if there was nowhere to draw it.
    pub fn draw(&mut self, dt: f32) -> bool {
        use wgpu::CurrentSurfaceTexture::*;
        match self.screen.surface.get_current_texture() {
            Success(t) | Suboptimal(t) => {
                self.g.draw(&mut self.list, dt);
                self.r.render(&self.list, &t.texture.create_view(&Default::default()));
                self.r.gpu.queue.present(t);
                true
            }
            Outdated | Lost => {
                self.screen.surface.configure(&self.r.gpu.device, &self.screen.config);
                false
            }
            _ => false,
        }
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        let (w, h) = (w.max(16), h.max(16));
        if (w, h) != (self.screen.config.width, self.screen.config.height) {
            self.screen.config.width = w;
            self.screen.config.height = h;
            self.screen.surface.configure(&self.r.gpu.device, &self.screen.config);
            self.r.resize((w, h));
        }
        self.g.aspect = w as f32 / h as f32;
    }
    /// Fraction of the output resolution that the scene is rendered at.
    pub fn scale(&mut self, s: f32) {
        self.r.set_scale(s.clamp(0.4, 1.0));
    }
    /// Lets go of the graphics card. Nothing can be drawn until [`Game::renew`].
    pub fn rest(&mut self) {
        self.r.gpu.device.destroy();
    }
    /// Goes on with what a second [`Loader`] has put together, say in another
    /// quality. The story does not notice.
    pub fn renew(&mut self, l: Loader) {
        self.screen = l.screen;
        self.r = l.renderer.expect("renderer");
        self.g.cam.cut = true;
    }
    /// The graphics card went away; only a fresh start helps.
    pub fn lost(&self) -> bool {
        self.screen.lost.get()
    }

    /// What to show on top of the picture, in units of a page `w` by `h` large.
    pub fn hud(&self, w: f32, h: f32) -> String {
        self.g.hud(w, h)
    }
    /// What has happened since the last call.
    pub fn events(&mut self) -> String {
        self.g.events()
    }
    /// Anything the page asks for in words. See `command.rs`.
    pub fn command(&mut self, line: &str) -> String {
        self.g.command(line)
    }
    /// Stage directions for the film build. See `film.rs` in the core.
    #[cfg(feature = "film")]
    pub fn direct(&mut self, words: &str) {
        for w in words.split_whitespace() {
            assert!(self.g.direct(w), "unknown direction {w}");
        }
    }
    /// Who is where, for whoever writes the script.
    #[cfg(feature = "film")]
    pub fn peek(&self) -> String {
        let g = &self.g;
        let foes: Vec<_> = g.foes.iter().map(|f| format!("{} {:?} {:.2} hp {:.0}/{:.0} at {:.1}", f.breed.key(), f.state, f.t, f.hp, f.max, f.pos.distance(g.hero.pos))).collect();
        format!("{:?} hero {:?} {:.2} hp {:.0} mp {:.0} pos {:.1} yaw {:.2} hour {:.2} | {}", g.story.beat, g.hero.act, g.hero.t, g.hero.hp, g.hero.mp, g.hero.pos, g.hero.yaw, g.hour, foes.join(" | "))
    }
    /// Aldovic's drawing of the valley: `n` by `n` pixels, RGBA.
    pub fn chart(&self, n: u32) -> Vec<u8> {
        chart(&self.g.world, n as usize)
    }
}
