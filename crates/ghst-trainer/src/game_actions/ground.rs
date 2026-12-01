//! The ground under the player and under a spawned vehicle, with VIper's engine functions ([`crate::place`] decides,
//! this reads the game and does it): teleport to the waypoint, high above it at once and onto the ground the first
//! update a downward probe finds it (the collision under it asked for every update meanwhile); a spawned vehicle
//! found in the vehicle pool the moment it is in the world and settled on its wheels, set down onto the ground if it
//! is still in the air.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use leonida_sites::engine::{self as eng, Engine};

use super::{Game, read_u32};
use crate::log::line as log;
use crate::mem;
use crate::place::{self, Land, Landing, SpawnWatch};

/// The teleport waiting for the ground, with what it moves; the spawn waiting for its vehicle.
static LANDING: Mutex<Option<(Landing, usize)>> = Mutex::new(None);
static WATCH: Mutex<Option<SpawnWatch>> = Mutex::new(None);
/// Whether either waits: the game's thread then runs our work every update.
static BUSY: AtomicBool = AtomicBool::new(false);

#[repr(C, align(16))]
struct Float4([f32; 4]);

pub fn busy() -> bool {
    BUSY.load(Ordering::Relaxed)
}

fn landing() -> std::sync::MutexGuard<'static, Option<(Landing, usize)>> {
    LANDING.lock().unwrap_or_else(|e| e.into_inner())
}

fn watch() -> std::sync::MutexGuard<'static, Option<SpawnWatch>> {
    WATCH.lock().unwrap_or_else(|e| e.into_inner())
}

fn refresh_busy() {
    let waits = landing().is_some() || watch().is_some();
    BUSY.store(waits, Ordering::Relaxed);
}

fn plausible(p: usize) -> bool {
    (0x1_0000..0x7FFF_FFFF_0000).contains(&p) && p & 7 == 0
}

impl Game {
    /// An entity's place in the world, from its packed position.
    fn position_of(&self, ent: usize) -> Option<[f32; 3]> {
        let b: [u8; 16] = mem::read_vec(ent + eng::ENTITY_POSITION, 16)?.try_into().ok()?;
        let p = place::unpack(&b, eng::POSITION_CELL);
        p.iter().all(|c| c.is_finite() && c.abs() < 1.0e6).then_some(p)
    }

    /// The map waypoint's (x, y): VIper's reads of the waypoint manager.
    fn waypoint(&self) -> Result<(f32, f32), String> {
        let m = mem::read_u64(self.eng(Engine::WaypointMgr)?).unwrap_or(0) as usize;
        if m == 0 {
            return Err("there is no waypoint on the map (the waypoint manager is empty)".into());
        }
        let blip = mem::read_u64(m + eng::waypoint::BLIP).unwrap_or(0);
        let set = mem::read_vec(m + eng::waypoint::SET_FLAG, 1).map_or(0, |b| b[0]);
        if blip == 0 && set == 0 {
            return Err("there is no waypoint on the map".into());
        }
        let x = read_u32(m + eng::waypoint::X).map(f32::from_bits);
        let y = read_u32(m + eng::waypoint::Y).map(f32::from_bits);
        match (x, y) {
            (Some(x), Some(y)) if x.is_finite() && y.is_finite() => Ok((x, y)),
            _ => Err(format!("the waypoint's place does not read as one ({x:?}, {y:?}; blip {blip:#x}, set {set})")),
        }
    }

    /// The terrain height map's height at (x, y), if it is loaded there.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    unsafe fn terrain(&self, x: f32, y: f32) -> Option<f32> {
        let at = self.eng(Engine::HeightmapHeight).ok()?;
        // SAFETY: the game's function at a site checked by its bytes: two floats in, one out.
        let height = unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(f32, f32) -> f32>(at)(x, y) };
        place::terrain(height)
    }

    /// The ground below `from`, where its collision is loaded.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    unsafe fn ground_z(&self, from: [f32; 3]) -> Option<f32> {
        let at = self.eng(Engine::GroundZ).ok()?;
        let pos = Float4([from[0], from[1], from[2], 0.0]);
        let mut z = 0.0f32;
        let mut normal = Float4([0.0; 4]);
        // SAFETY: the game's probe at a site checked by its bytes, with VIper's arguments: an aligned position in,
        // a height and an aligned normal out.
        let found = unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(*const Float4, *mut f32, *mut Float4) -> bool>(at)(
                &pos,
                &mut z,
                &mut normal,
            )
        };
        (found && z.is_finite()).then_some(z)
    }

    /// Asks the collision streaming for the collision at `at` (one-shot: asked again every update while waiting).
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    unsafe fn request_collision(&self, at: [f32; 3]) {
        if let Ok(f) = self.eng(Engine::CollisionRequestAt) {
            let p = Float4([at[0], at[1], at[2], 0.0]);
            // SAFETY: the game's request at a site checked by its bytes, with an aligned position.
            unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(*const Float4)>(f)(&p) };
        }
    }

    /// Moves `ent` through its own position setter, when that is the entities' or the vehicles' one VIper knows.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call; `ent` a live entity.
    unsafe fn set_position(&self, ent: usize, at: [f32; 3], warp: bool) -> Result<(), String> {
        let slot = mem::read_u64(ent)
            .and_then(|vt| mem::read_u64(vt as usize + eng::VT_SET_POSITION))
            .ok_or("its position setter does not read")? as usize;
        let known = [Engine::EntitySetPosition, Engine::VehicleSetPosition].map(|e| self.eng(e).ok());
        if !known.contains(&Some(slot)) {
            return Err(format!("its position setter (+{:#x}) is not one VIper knows", slot.wrapping_sub(self.base)));
        }
        let v = Float4([at[0], at[1], at[2], 0.0]);
        // SAFETY: the entity's own setter, checked above against VIper's sites: (entity, position, update the world,
        // update the physics, warp).
        unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn(usize, *const Float4, u8, u8, u8)>(slot)(ent, &v, 1, 1, u8::from(warp));
        }
        Ok(())
    }

    /// The game's own settling of a vehicle on its wheels on the ground.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call; `veh` a live vehicle.
    unsafe fn place_on_ground(&self, veh: usize) -> Result<(), String> {
        let f = self.eng(Engine::VehiclePlaceOnGround)?;
        // SAFETY: the game's function at a site checked by its bytes; it takes the vehicle.
        unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(usize)>(f)(veh) };
        Ok(())
    }

    /// Teleport to the map waypoint: the player's vehicle if they are in one (with whoever is in it), else the
    /// player, high above the waypoint now and onto the ground once it has loaded ([`Self::keep_landing`]).
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn teleport_to_waypoint(&self, frame: u64) -> Result<String, String> {
        let (x, y) = self.waypoint()?;
        // SAFETY: forwarded from this function's contract.
        let terrain = unsafe { self.terrain(x, y) };
        let high = place::waiting_height(terrain);
        // SAFETY: as above.
        let (target, vehicle) = match unsafe { self.my_vehicle_ptr() } {
            Ok(v) => (v, true),
            Err(_) => (self.ped().ok_or("there is no player")?, false),
        };
        let what = if vehicle { "your vehicle" } else { "you" };
        // SAFETY: as above; the player or the vehicle they are in, live this update.
        unsafe { self.set_position(target, [x, y, high], true) }.map_err(|why| format!("{what} could not be moved: {why}"))?;
        *landing() = Some((Landing { x, y, high, since: frame, vehicle }, target));
        refresh_busy();
        Ok(format!(
            "teleport: {what} to the waypoint ({x:.1}, {y:.1}); terrain height {}; waiting at height {high:.1} for the ground to load",
            terrain.map_or("not loaded".to_owned(), |h| format!("{h:.1}"))
        ))
    }

    /// A waiting teleport's step this update.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn keep_landing(&self, frame: u64) {
        let Some((l, target)) = *landing() else { return };
        // SAFETY: forwarded from this function's contract.
        let now = if l.vehicle { unsafe { self.my_vehicle_ptr() }.ok() } else { self.ped() };
        if now != Some(target) {
            log(&format!("update {frame}: teleport stopped: the {} changed while waiting for the ground", if l.vehicle { "vehicle" } else { "player" }));
            *landing() = None;
            refresh_busy();
            return;
        }
        // SAFETY: forwarded; the target is the live player or their vehicle (checked above).
        unsafe {
            self.request_collision([l.x, l.y, l.high]);
            match l.step(frame, self.ground_z([l.x, l.y, l.high + place::PROBE_ABOVE])) {
                Land::Hold => {
                    let _ = self.set_position(target, [l.x, l.y, l.high], true);
                    return;
                }
                Land::At(z) => {
                    let set = self.set_position(target, [l.x, l.y, z], true);
                    if l.vehicle && set.is_ok() {
                        let _ = self.place_on_ground(target);
                    }
                    log(&format!(
                        "update {frame}: teleport: on the ground at ({:.1}, {:.1}, {z:.1}) after {} updates{}",
                        l.x,
                        l.y,
                        frame - l.since,
                        set.err().map_or(String::new(), |why| format!(" (not set: {why})"))
                    ));
                }
                Land::GiveUp => match self.terrain(l.x, l.y) {
                    Some(h) => {
                        let _ = self.set_position(target, [l.x, l.y, h + place::PED_ABOVE_GROUND], true);
                        log(&format!(
                            "update {frame}: teleport: the collision under the waypoint did not load in {} updates; set on the terrain height map at {:.1}",
                            place::LAND_WAIT,
                            h + place::PED_ABOVE_GROUND
                        ));
                    }
                    None => log(&format!(
                        "update {frame}: teleport: neither the collision nor the terrain under the waypoint loaded in {} updates; left at height {:.1}",
                        place::LAND_WAIT,
                        l.high
                    )),
                },
            }
        }
        *landing() = None;
        refresh_busy();
    }

    /// The vehicles of model `key` in the vehicle pool: address, place and whether it is in the world yet.
    fn vehicles_of(&self, key: u64) -> Result<Vec<(usize, [f32; 3], bool)>, String> {
        let pool = mem::read_u64(self.eng(Engine::VehiclePool)?).unwrap_or(0) as usize;
        if !plausible(pool) {
            return Err("the vehicle pool is not there".into());
        }
        let storage = mem::read_u64(pool + eng::pool::STORAGE).unwrap_or(0) as usize;
        let stride = read_u32(pool + eng::pool::STRIDE).unwrap_or(0) as usize;
        let cap = (read_u32(pool + eng::pool::CAPACITY).unwrap_or(0) as usize).min(1 << 14);
        let flags = mem::read_u64(pool + eng::pool::FLAGS).unwrap_or(0) as usize;
        let mask = read_u32(pool + eng::pool::LIVE_MASK).unwrap_or(0);
        if !plausible(storage) || stride == 0 || !plausible(flags) {
            return Err("the vehicle pool does not read".into());
        }
        let flags = mem::read_vec(flags, 4 * cap).ok_or("the vehicle pool's slots do not read")?;
        Ok(flags
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, f)| mask & !u32::from_le_bytes(**f) == 0)
            .map(|(i, _)| storage + stride * i)
            .filter(|&v| {
                let arch = mem::read_u64(v + eng::ENTITY_ARCHETYPE).unwrap_or(0) as usize;
                arch != 0 && mem::read_u64(arch + eng::ARCHETYPE_MODEL_HASH) == Some(key)
            })
            .filter_map(|v| {
                let in_world = read_u32(v + eng::ENTITY_WORLD_SLOT).is_some_and(|s| s & 0xFFFE != 0x7FFE);
                Some((v, self.position_of(v)?, in_world))
            })
            .collect())
    }

    /// Before the game's vehicle spawn: notes the vehicles of that model already there, so the new one is found and
    /// set on the ground ([`Self::keep_spawn`]). Why not, if it can't be.
    pub(super) fn watch_spawn(&self, key: u64, frame: u64) -> Result<(), String> {
        if let Some(site) = self.engine.first_missing(&[Engine::VehiclePool, Engine::VehiclePlaceOnGround]) {
            return Err(format!("VIper's engine site {site} was not found"));
        }
        let before = self.vehicles_of(key)?.into_iter().map(|(v, _, _)| v).collect();
        *watch() = Some(SpawnWatch { key, before, since: frame });
        refresh_busy();
        Ok(())
    }

    /// A spawn's step this update: its vehicle, once it is in the world near the player, on the ground.
    ///
    /// # Safety
    /// On the game's thread, from the deferred call.
    pub(super) unsafe fn keep_spawn(&self, frame: u64) {
        let Some(w) = watch().clone() else { return };
        let me = self.ped().and_then(|p| self.position_of(p));
        let picked = match (self.vehicles_of(w.key), me) {
            (Ok(seen), Some(me)) => w.pick(&seen, me).map(|v| (v, me)),
            (Err(why), _) => {
                log(&format!("update {frame}: spawn: not put on the ground: {why}"));
                *watch() = None;
                refresh_busy();
                return;
            }
            (_, None) => None,
        };
        let Some((veh, me)) = picked else {
            if w.expired(frame) {
                log(&format!(
                    "update {frame}: spawn: the vehicle did not show up near you in {} updates; not put on the ground",
                    place::SPAWN_WAIT
                ));
                *watch() = None;
                refresh_busy();
            }
            return;
        };
        *watch() = None;
        refresh_busy();
        let first = self.position_of(veh);
        // SAFETY: forwarded; `veh` is a live vehicle the pool holds this update.
        unsafe {
            let _ = self.place_on_ground(veh);
            let Some(at) = self.position_of(veh) else { return };
            let (ground, from) = place::ground_for_spawn(self.ground_z([at[0], at[1], at[2] + 2.0]), self.terrain(at[0], at[1]), me[2]);
            let mut line = format!(
                "update {frame}: spawn: vehicle {:#018x} put on its wheels after {} updates, at height {:.1} (was {:.1}); ground {ground:.1} from {from}",
                w.key,
                frame - w.since,
                at[2],
                first.map_or(f32::NAN, |p| p[2])
            );
            if at[2] - ground > place::STILL_IN_THE_AIR {
                let down = [at[0], at[1], ground + place::VEHICLE_ABOVE_GROUND];
                match self.set_position(veh, down, true) {
                    Ok(()) => {
                        let _ = self.place_on_ground(veh);
                        line += &format!("; it was still in the air, so it was set down at {:.1}", down[2]);
                    }
                    Err(why) => line += &format!("; still in the air, not set down: {why}"),
                }
            }
            log(&line);
        }
    }
}
