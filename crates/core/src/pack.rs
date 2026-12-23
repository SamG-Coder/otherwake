//! Finished pieces of the world as plain bytes, so that they can be made on
//! other threads of the browser, which share nothing but messages.

use crate::foliage::LeafAtlas;
use crate::mesh::{Features, SkinMesh, SkinVertex};
use crate::rig::{Chain, Keep, Rig};
use crate::terrain::{Terrain, BIOME, GRID};
use bytemuck::{cast_slice, pod_read_unaligned, AnyBitPattern};
use glam::Vec3;

struct Out(Vec<u8>);
impl Out {
    fn u(&mut self, v: usize) {
        self.0.extend((v as u32).to_le_bytes());
    }
    fn f(&mut self, v: f32) {
        self.0.extend(v.to_le_bytes());
    }
    fn v(&mut self, v: Vec3) {
        v.to_array().into_iter().for_each(|x| self.f(x));
    }
}

struct In<'a>(&'a [u8]);
impl<'a> In<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }
    fn u(&mut self) -> usize {
        u32::from_le_bytes(self.take(4).try_into().unwrap()) as usize
    }
    fn f(&mut self) -> f32 {
        f32::from_le_bytes(self.take(4).try_into().unwrap())
    }
    fn v(&mut self) -> Vec3 {
        Vec3::new(self.f(), self.f(), self.f())
    }
    fn all<T: AnyBitPattern>(&mut self, n: usize) -> Vec<T> {
        self.take(n * size_of::<T>()).chunks_exact(size_of::<T>()).map(pod_read_unaligned).collect()
    }
}

pub fn pack(mesh: &SkinMesh, rig: Option<&Rig>) -> Vec<u8> {
    let mut o = Out(Vec::with_capacity(mesh.verts.len() * size_of::<SkinVertex>() + mesh.idx.len() * 4 + 4096));
    o.u(mesh.verts.len());
    o.u(mesh.idx.len());
    o.0.extend(cast_slice::<_, u8>(&mesh.verts));
    o.0.extend(cast_slice::<_, u8>(&mesh.idx));
    for s in &mesh.sketch {
        o.u(s.len());
        o.0.extend(cast_slice::<_, u8>(s));
    }
    o.u(mesh.face.is_some() as usize);
    mesh.face.iter().flatten().flatten().for_each(|x| o.f(*x));
    o.u(rig.is_some() as usize);
    if let Some(r) = rig {
        r.rest.iter().for_each(|p| o.v(*p));
        o.f(r.scale);
        o.f(r.head);
        o.f(r.bulk);
        o.u(r.chains.len());
        for c in &r.chains {
            o.u(c.parent as usize);
            o.u(c.next.map_or(0, |n| n + 1));
            let (kind, more) = match c.keep {
                Keep::Nothing => (0, 0.0),
                Keep::Legs(m) => (1, m),
                Keep::Back(m) => (2, m),
            };
            o.u(kind);
            [c.stiff, c.drag, c.gravity, c.wind, c.swing, more].into_iter().for_each(|x| o.f(x));
            o.u(c.pts.len());
            c.pts.iter().for_each(|p| o.v(*p));
        }
    }
    o.0
}

pub fn unpack(bytes: &[u8]) -> (SkinMesh, Option<Rig>) {
    let mut i = In(bytes);
    let (nv, ni) = (i.u(), i.u());
    let (verts, idx) = (i.all::<SkinVertex>(nv), i.all::<u32>(ni));
    let sketch = std::array::from_fn(|_| {
        let n = i.u();
        i.all::<u32>(n)
    });
    let face: Option<Features> = (i.u() != 0).then(|| std::array::from_fn(|_| std::array::from_fn(|_| i.f())));
    let mesh = SkinMesh { verts, idx, sketch, face };
    if i.u() == 0 {
        return (mesh, None);
    }
    let rest = std::array::from_fn(|_| i.v());
    let (scale, head, bulk) = (i.f(), i.f(), i.f());
    let chains = (0..i.u())
        .map(|_| {
            let parent = i.u() as u8;
            let next = i.u().checked_sub(1);
            let kind = i.u();
            let [stiff, drag, gravity, wind, swing, more] = std::array::from_fn(|_| i.f());
            let keep = [Keep::Nothing, Keep::Legs(more), Keep::Back(more)][kind];
            let pts = (0..i.u()).map(|_| i.v()).collect();
            Chain { parent, pts, stiff, drag, gravity, wind, keep, swing, next }
        })
        .collect();
    (mesh, Some(Rig { rest, chains, scale, head, bulk }))
}

pub fn pack_land(t: &Terrain) -> Vec<u8> {
    [cast_slice::<_, u8>(&t.h), cast_slice(&t.biome)].concat()
}
pub fn unpack_land(bytes: &[u8]) -> Terrain {
    let mut i = In(bytes);
    Terrain { h: i.all(GRID * GRID), biome: i.all(BIOME * BIOME) }
}

pub fn pack_leaves(l: &LeafAtlas) -> Vec<u8> {
    let mut o = Out(vec![]);
    o.u(l.size as usize);
    for maps in [&l.albedo, &l.normal] {
        o.u(maps.len());
        for mips in maps {
            o.u(mips.len());
            for m in mips {
                o.u(m.len());
                o.0.extend(m);
            }
        }
    }
    o.0
}
pub fn unpack_leaves(bytes: &[u8]) -> LeafAtlas {
    let mut i = In(bytes);
    let size = i.u() as u32;
    let mut maps = || {
        (0..i.u())
            .map(|_| {
                (0..i.u())
                    .map(|_| {
                        let n = i.u();
                        i.take(n).to_vec()
                    })
                    .collect()
            })
            .collect()
    };
    LeafAtlas { size, albedo: maps(), normal: maps() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doll::Stage;

    #[test]
    fn nothing_is_lost_on_the_way() {
        let all = Stage::parts();
        for k in [all[0], all[all.len() - 1]] {
            let (mesh, rig) = Stage::make(k);
            let (m, r) = unpack(&pack(&mesh, rig.as_ref()));
            assert!(m.verts == mesh.verts && m.idx == mesh.idx && m.sketch == mesh.sketch && m.face == mesh.face);
            assert_eq!(format!("{r:?}"), format!("{rig:?}"));
        }
        let l = LeafAtlas::paint(32);
        let m = unpack_leaves(&pack_leaves(&l));
        assert!(m.size == l.size && m.albedo == l.albedo && m.normal == l.normal);
        let mut t = Terrain::flat();
        t.h[7] = 1.5;
        t.biome[9] = [1, 2, 3, 4];
        let u = unpack_land(&pack_land(&t));
        assert!(u.h == t.h && u.biome == t.biome);
    }
}
