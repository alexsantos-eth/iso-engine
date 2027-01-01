use std::collections::HashMap;
use std::rc::Rc;

use iso_engine_core::grid::WorldCoord;
use iso_engine_core::lighting::{
    BoxMetrics, ShadowMap, ShadowProjection, ShadowStamp, ShadowVolumes, blur, volume_stamp,
};

use super::CastFireConfig;
use super::config::eased;

/// Something near the fires that throws a shadow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FireCaster {
    /// Its volume, as [`BakedShadows::volume_of`](crate::shadows::BakedShadows::volume_of) gives it.
    pub volume: u32,
    /// The cell it is anchored on.
    pub cell: WorldCoord,
}

/// A fire that throws shadows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireSource {
    /// Where it stands along world `x`; the middle of a cell is at a half.
    pub x: f64,
    /// Where it stands along world `y`.
    pub y: f64,
    /// How bright it burns; 1 is its full light.
    pub intensity: f32,
}

/// What identifies a stamp: the volume and the rounded direction and length it was laid with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct StampKey {
    volume: u32,
    angle: i32,
    stretch: i32,
}

/// A shadow in the strip, ready to be drawn over the cells it covers.
pub(super) struct FirePatch {
    pub(super) caster: FireCaster,
    pub(super) slot: usize,
    pub(super) stamp: Rc<ShadowStamp>,
    pub(super) opacity: f32,
}

/// Coverage a cell needs somewhere to have the shadow drawn on it.
const INKED: u8 = 8;

impl FirePatch {
    /// The cells it covers, each with the corner of the square of the stamp it reads.
    pub(super) fn cells(&self) -> Vec<(WorldCoord, (u32, u32))> {
        let stamp = &*self.stamp;
        let per = stamp.pixels_per_tile;
        let mut cells = Vec::new();
        for ty in 0..stamp.area.rows().max(0) as u32 {
            for tx in 0..stamp.area.columns().max(0) as u32 {
                let (x, y) = (tx * per, ty * per);
                let inked = (y..y + per).any(|row| {
                    let start = (row * stamp.width + x) as usize;
                    stamp.alpha[start..start + per as usize]
                        .iter()
                        .any(|&alpha| alpha > INKED)
                });
                if inked {
                    let cell = WorldCoord {
                        x: self.caster.cell.x + stamp.area.min_x + tx as i32,
                        y: self.caster.cell.y + stamp.area.min_y + ty as i32,
                    };
                    cells.push((cell, (x, y)));
                }
            }
        }
        cells
    }
}

/// The stamps made so far and the strip slots they sit in.
pub(super) struct FireShadows {
    config: CastFireConfig,
    stamps: HashMap<StampKey, Rc<ShadowStamp>>,
    /// What each slot holds, so that a shadow that has not changed is not sent again.
    held: Vec<Option<(StampKey, Rc<ShadowStamp>)>>,
    /// Seconds each caster has been in reach, for its shadow to ease in.
    ages: HashMap<FireCaster, f32>,
}

/// A shadow to send to a slot of the strip.
pub(super) struct SlotWrite {
    pub(super) slot: usize,
    pub(super) stamp: Rc<ShadowStamp>,
}

impl FireShadows {
    pub(super) fn new(config: CastFireConfig, slots: usize) -> Self {
        Self {
            config,
            stamps: HashMap::new(),
            held: vec![None; slots],
            ages: HashMap::new(),
        }
    }

    /// The shadows `fires` throw on this frame, those of the casters nearest to one, and what to send for them.
    pub(super) fn plan(
        &mut self,
        casters: &[FireCaster],
        fires: &[FireSource],
        volumes: &ShadowVolumes,
        metrics: BoxMetrics,
        dt_seconds: f32,
    ) -> (Vec<FirePatch>, Vec<SlotWrite>) {
        let mut wanted = self.wanted(casters, fires);
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
        wanted.truncate(self.held.len());
        let mut patches = Vec::new();
        let mut writes = Vec::new();
        let mut taken = vec![false; self.held.len()];
        let mut pending = Vec::new();
        for (_, key, caster, strength) in wanted {
            let held = self.held.iter().enumerate().find_map(|(slot, held)| {
                let (of, stamp) = held.as_ref()?;
                (!taken[slot] && *of == key).then_some((slot, stamp))
            });
            match held {
                Some((slot, stamp)) => {
                    taken[slot] = true;
                    patches.push(self.patch(slot, stamp, caster, strength));
                }
                None => pending.push((key, caster, strength)),
            }
        }
        for (key, caster, strength) in pending {
            let Some(slot) = taken.iter().position(|taken| !taken) else {
                break;
            };
            let Some(stamp) = self.stamp_for(key, volumes, metrics) else {
                continue;
            };
            if stamp.width.max(stamp.height) > self.config.slot_texels {
                continue;
            }
            taken[slot] = true;
            self.held[slot] = Some((key, Rc::clone(&stamp)));
            writes.push(SlotWrite {
                slot,
                stamp: Rc::clone(&stamp),
            });
            patches.push(self.patch(slot, &stamp, caster, strength));
        }
        let mut ages = HashMap::with_capacity(patches.len());
        for patch in &mut patches {
            let age = self.ages.get(&patch.caster).copied().unwrap_or(0.0) + dt_seconds.max(0.0);
            ages.insert(patch.caster, age);
            patch.opacity *= eased(age, self.config.fade_seconds);
        }
        self.ages = ages;
        (patches, writes)
    }

    /// What each caster in reach of a fire would throw: how far from it, which stamp and how strong.
    fn wanted(
        &self,
        casters: &[FireCaster],
        fires: &[FireSource],
    ) -> Vec<(f64, StampKey, FireCaster, f32)> {
        casters
            .iter()
            .filter_map(|caster| {
                let foot = (
                    f64::from(caster.cell.x) + 0.5,
                    f64::from(caster.cell.y) + 0.5,
                );
                let (fire, distance) = fires
                    .iter()
                    .map(|fire| (fire, (foot.0 - fire.x).hypot(foot.1 - fire.y)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))?;
                let light = self.config.reach.projection(foot, (fire.x, fire.y))?;
                let strength = self.config.reach.strength(distance) as f32 * fire.intensity;
                let key = StampKey {
                    volume: caster.volume,
                    angle: (light.dir_y.atan2(light.dir_x) * 1000.0).round() as i32,
                    stretch: (light.stretch * 100.0).round() as i32,
                };
                (strength >= self.config.faintest).then_some((distance, key, *caster, strength))
            })
            .collect()
    }

    fn patch(
        &self,
        slot: usize,
        stamp: &Rc<ShadowStamp>,
        caster: FireCaster,
        strength: f32,
    ) -> FirePatch {
        FirePatch {
            caster,
            slot,
            stamp: Rc::clone(stamp),
            opacity: (self.config.opacity * strength).clamp(0.0, 1.0),
        }
    }

    fn stamp_for(
        &mut self,
        key: StampKey,
        volumes: &ShadowVolumes,
        metrics: BoxMetrics,
    ) -> Option<Rc<ShadowStamp>> {
        if let Some(stamp) = self.stamps.get(&key) {
            return Some(Rc::clone(stamp));
        }
        let volume = volumes.get(key.volume)?;
        let angle = f64::from(key.angle) / 1000.0;
        let light = ShadowProjection {
            dir_x: angle.cos(),
            dir_y: angle.sin(),
            stretch: f64::from(key.stretch) / 100.0,
            alpha: 1.0,
        };
        let stamp = volume_stamp(volume, &light, metrics, self.config.pixels_per_tile);
        let mut map = ShadowMap {
            area: stamp.area,
            pixels_per_tile: stamp.pixels_per_tile,
            width: stamp.width,
            height: stamp.height,
            alpha: stamp.alpha,
        };
        blur(&mut map, self.config.soften_texels);
        let stamp = Rc::new(ShadowStamp {
            area: map.area,
            pixels_per_tile: map.pixels_per_tile,
            width: map.width,
            height: map.height,
            alpha: map.alpha,
        });
        if self.stamps.len() > self.config.kept {
            self.stamps.clear();
        }
        self.stamps.insert(key, Rc::clone(&stamp));
        Some(stamp)
    }
}

#[cfg(test)]
#[path = "fire.test.rs"]
mod tests;
