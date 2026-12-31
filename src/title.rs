//! What the mod reads from and asks of the title, build 1.0.2.1: the player's car, its exhaust pop and the hook that
//! picks which of the exhaust's sounds is played; the hook that takes its fuel away for `fuel`; and the one that spools up its
//! turbo or supercharger for `turbo`. Method from Kerosene's Drivetrain & Sound (MIT, ACDevkit;
//! Daniel210191's #211).

use crate::fit::Pipe;
use std::mem::transmute;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use pengvin_mod::Host;
use pengvin_mod::detours::{DetourDesc, HOOK_OK};

use crate::fuel::{BOUNCE, Beats, Want};
use crate::pops::{Input, Kind};
use crate::quick::Act;

pub const BUILD: u32 = 1_794_606_036;

const VOICE: usize = 0x500_61f0;
const EVENT: usize = 0x84_07b0;
const REQUEST: usize = 0x52b_3070;
const REQUEST_END: usize = 0x4de_1380;
const PARAMETER: usize = 0x3e_1f30;
const SOUND_HASH: usize = 0x4e6_6270;
const ENTITY: usize = 0x506_c3d0;
const AUDIO: usize = 0x7a_0c50;
const VEHICLE: usize = 0xd3_5050;
const TOWED: usize = 0x57_5280;
const GEARBOX: usize = 0x505_6860;
const ENGINES: usize = 0x505_72a0;
const VISUAL: usize = 0x4ec_8c40;
const PLATE_DATA: usize = 0x37_d880;
const PLATE_TEXT: usize = 0x129_41f0;
const MOD_PARTS: usize = 0x4e6_81d0;
const CLOCK: usize = 0xabb_ef40;
/// Where another gearbox mod would change the title's code, and what the title has there.
const GEARBOX_CODE: usize = 0x519_8b80;
const GEARBOX_BYTES: [u8; 5] = [0xe8, 0x6b, 0x0d, 0, 0];
const SOUND_POOL: usize = 0xab7_3aa0;
/// What an engine gets and gives in one physics step: the engine, the step's own values (accelerator, revs, .. torque), its
/// length in seconds. At redline the title sets the accelerator among those values to 0, and that is its rev limiter.
const FUEL: usize = 0x519_c830;
const FUEL_BYTES: [u8; 10] = [0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xb0, 0, 0, 0];

/// Once a frame for each turbo or supercharger near the player: works out how loud and high it whines.
const WHINE: usize = 0xa9_f3f0;
const WHINE_BYTES: [u8; 12] = [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x28, 0x04, 0, 0];
/// Finds a part of a car by its kind; what its settings' curves say.
const PART: usize = 0x4dd_9c70;
const CURVE: usize = 0x4d9_ff70;
/// What tells the two kinds apart.
const TURBO_TABLE: usize = 0x662_ef90;
const CHARGER_TABLE: usize = 0x663_0570;
const CODE_END: usize = 0x5f4_1000;
/// In a turbo or supercharger: how much it whines now and the same as the title goes on with.
const PART_LEVEL: usize = 0x68;
const PART_SMOOTH: usize = 0x88;
/// No sound at all, as a sound's name.
const SILENCE: u32 = 0xe38f_cf16;

/// The title's sounds are in six places like this, `PLACE` bytes apart, a sound `SOUND` bytes long.
const PLACE: usize = 0x8ad0;
const SOUND: usize = 0x260;
const PLACE_COUNT: usize = 0x8aa8;
const PLACE_FREE: usize = 0x8aac;
const PLACE_START: usize = 0x8ab8;
/// A sound's start delay in milliseconds, 16 bits.
const SOUND_WAIT: usize = 0x8c;

const VOICE_BYTES: [u8; 9] = [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x28];
const ECS: [u8; 13] = [0x89, 0xc8, 0x25, 0, 0, 0x3e, 0, 0x3d, 0, 0, 4, 0, 0x75];

/// The first bytes of everything called here, and of the two places that take a request's loudness and pitch.
const SIGNATURES: [(usize, &[u8]); 32] = [
    (VOICE, &VOICE_BYTES),
    (EVENT, b"\x41\x57\x41\x56\x41\x54\x56\x57"),
    (REQUEST, b"\x56\x57\x48\x83\xec\x28\xc5\xfa"),
    (REQUEST_END, b"\xe9\x0b\x00\x00\x00"),
    (PARAMETER, b"\x8b\x41\x44\x48\x85\xc0\x74\x17"),
    (SOUND_HASH, b"\x48\x83\xec\x38\x48\x8d\x54\x24"),
    (ENTITY, b"\xe9\x4b\x6d\xd6\xff"),
    (AUDIO, b"\x48\x83\xec\x28\x48\x85\xc9\x75"),
    (VEHICLE, b"\x56\x48\x83\xec\x20\xe8\x76\x22\x70\xff\x48\x85\xc0"),
    (VEHICLE + 0x15, b"\xba\xa9\xaa\x20\xf8\x48\x89\xf1\xff\x50\x08"),
    (TOWED, &ECS),
    (GEARBOX, &ECS),
    (ENGINES, &ECS),
    (VISUAL, b"\x89\xc8\x25\x00\x00\x3e\x00\x3d\x00\x00\x04\x00"),
    (PLATE_DATA, b"\x48\x83\xe1\xf0\x48\x8b\x41\x28\x48\x85\xc0\x74"),
    (PLATE_TEXT, b"\x48\x8b\x81\x88\x00\x00\x00\x48\x8d\x91\x80\x00"),
    (MOD_PARTS, b"\xb8\x11\x05\x00\x00\x48\x8d\x15"),
    (FUEL, &FUEL_BYTES),
    (FUEL + 0x82, b"\xc5\xfa\x10\x4e\x04\xc5\xf8\x2e\xca\x0f\x83\x83\x01\x00\x00"),
    (FUEL + 0x214, b"\xc7\x06\x00\x00\x00\x00\xe9\x7f\xfe\xff\xff"),
    (0x519_b861, b"\x48\x89\xd9\x4c\x89\xf2\xc5\x78\x29\xfa\xe8\xc0\x0f\x00\x00"),
    (0x4a_7b45, b"\xc5\xfa\x10\x8e\x4c\x01\x00\x00\xe8\xee\xb4\x9b\x04\xc5\xfa\x10\x8e\x48\x01\x00\x00"),
    (0x4a_7bba, b"\x0f\xbf\x96\x70\x02\x00\x00\x48\x89\xf9\xe8\x27\xb0\xc1\x04"),
    (0x4e6_3040, b"\xc5\xf9\x7e\xc8\x25\xff\xff\xff\x7f\x3d\xff\xff\x7f\x7f\x7f\x37"),
    (0x50c_2bf0, b"\x8b\x05\x36\xbc\x58\x02\x48\x8d\x04\x80\x48\xc1\xe0\x05\x66\x89\x94\x01\xc0\x03\x00\x00\xc3"),
    (WHINE, &WHINE_BYTES),
    (PART, b"\x48\x83\xec\x28\xe8\x17\x00\x00\x00\x48\x85\xc0"),
    (CURVE, b"\x48\x8b\x41\x20\x48\x85\xc0\x0f\x84\x85\x00\x00\x00\x80\x79\x30\x04"),
    // Where the title does what is done here: finds the part, its settings and the engine, keeps the level and the time.
    (0x83_d711, b"\x48\x8b\x01\xff\x90\x60\x01\x00\x00\x48\x89\xc1\xba\x3e\x9f\xcb\x63"),
    (0xa9_f42c, b"\x48\x8b\x49\x40\x48\x8b\x46\x48\x4c\x8b\x70\x10"),
    (0xa9_f457, b"\x48\x8b\x40\x68\x83\x78\x18\x03"),
    (0xa9_f4bc, b"\x48\x8d\x8e\x80\x00\x00\x00"),
];

/// A family of engines: its backfire (what the title picks) and the exhaust-only pop in it, with their name hashes. The
/// sound after `pop` is its sharp layer, the one after that its bass layer.
struct Family {
    backfire: (u32, u32),
    pop: (u32, [u32; 3]),
}
const fn family(source: u32, hash: u32, pop: u32, both: u32, sharp: u32, bass: u32) -> Family {
    Family { backfire: (source, hash), pop: (pop, [both, sharp, bass]) }
}
const FAMILIES: [Family; 19] = [
    family(0x121919, 0xfe5582d6, 0x121a8c, 0x7d5b44e2, 0xabbf33f7, 0x057934ba),
    family(0x121ad4, 0xbbe37ee2, 0x121b36, 0xf7d2afd7, 0x4920becd, 0xa936b5a9),
    family(0x121c8a, 0xa32e9b86, 0x121de8, 0x35ab3fdb, 0x7fb4649f, 0xcc9a96f9),
    family(0x121e3d, 0xf6fa67e2, 0x121ed2, 0xf3d91fe3, 0x82f04ae8, 0x633cf1e6),
    family(0x121ff6, 0xc2c1405b, 0x12204a, 0x2976d871, 0x68d0c161, 0x7bcc4822),
    family(0x1221a9, 0x2ca716db, 0x122305, 0x8ed68f1b, 0x9183e604, 0x7dcba5e4),
    family(0x12235f, 0x848f594e, 0x1223ae, 0x3c937914, 0x264a9120, 0x75219c4e),
    family(0x122511, 0x23c22d70, 0x122669, 0xc78f64c8, 0x1853f19e, 0x2dbe88b0),
    family(0x1226c2, 0xb29738b0, 0x12281c, 0x96e3486a, 0x36820de8, 0x1bcbbbd5),
    family(0x122875, 0x578f90b1, 0x1229cd, 0xe6e15b34, 0xcd910814, 0xf1cafab9),
    family(0x122a26, 0x62a6c64a, 0x122b92, 0xea6f5fe5, 0x31c038c6, 0xb29079e8),
    family(0x122bd9, 0x45b8319d, 0x122d86, 0x7cf59229, 0x58cbbfe7, 0xfe15a7cf),
    family(0x122d8a, 0x60c90709, 0x122ef8, 0x33830dee, 0x0aa178dd, 0x77cda144),
    family(0x122f40, 0xf4847444, 0x1230f5, 0xc617a657, 0x557b0dd8, 0x4800e7af),
    family(0x1230f9, 0x696d470e, 0x12326a, 0x14a96f2b, 0x0af17aa3, 0x973e62d3),
    family(0x1232b2, 0xe66a44b1, 0x12340d, 0xa022719d, 0x68239bdc, 0x722ab85f),
    family(0x123468, 0xdd67e732, 0x12350e, 0x445300b9, 0x6e094af4, 0x16a91360),
    family(0x123622, 0xda90d241, 0x12376f, 0xdacc13e5, 0xe85e7275, 0x8c0f47e5),
    family(0x1237d7, 0x925d3f17, 0x123943, 0x5e17bd87, 0x120153ad, 0x0097842e),
];

const fn voice_id(sound: u32) -> u64 {
    0x001f_ffff_0000_0000 | sound as u64
}

type Voice = extern "win64" fn(u64, usize, usize, usize, usize) -> usize;

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static INSIDE: AtomicUsize = AtomicUsize::new(0);
/// The thread asking for a pop right now, 0 none: only its next backfire is changed.
static ASKING: AtomicUsize = AtomicUsize::new(0);
static LAYER: AtomicU32 = AtomicU32::new(0);
static KNOWN: AtomicU32 = AtomicU32::new(0);
static PICKED: AtomicBool = AtomicBool::new(false);
/// Milliseconds the pop asked for waits before it sounds, and whether the title's sound took that.
static WAIT: AtomicU32 = AtomicU32::new(0);
static WAITS: AtomicBool = AtomicBool::new(false);
/// Where the title keeps its sounds, 0 before the hook is in.
static SOUNDS: AtomicUsize = AtomicUsize::new(0);
/// The script thread while another mod's exhaust pops are to stay quiet, else 0.
static HUSH: AtomicUsize = AtomicUsize::new(0);
pub static HUSHED: AtomicU64 = AtomicU64::new(0);

type Fuel = extern "win64" fn(usize, usize, f32);

static FUEL_ORIGINAL: AtomicUsize = AtomicUsize::new(0);
/// The engine that bounces, 0 none.
static BOUNCING: AtomicUsize = AtomicUsize::new(0);

/// Runs for every engine near the player, on the title's own threads: one comparison for all but the one that bounces.
extern "win64" fn fuel(engine: usize, step: usize, seconds: f32) {
    INSIDE.fetch_add(1, Ordering::AcqRel);
    if engine != 0 && engine == BOUNCING.load(Ordering::Acquire) && step != 0 {
        // SAFETY: the title's own values of this step, on its stack, read and written as its rev limiter does.
        unsafe {
            let (gas, revs) = (step as *mut f32, (step + 4) as *const f32);
            if let Ok(mut b) = BOUNCE.lock()
                && b.step(revs.read_unaligned(), gas.read_unaligned(), 1000.0 * seconds)
            {
                gas.write_unaligned(0.0);
            }
        }
    }
    let original = FUEL_ORIGINAL.load(Ordering::Acquire);
    if original != 0 {
        // SAFETY: the host's way on to the title's function, with the arguments it was called with.
        unsafe { transmute::<usize, Fuel>(original)(engine, step, seconds) };
    }
    INSIDE.fetch_sub(1, Ordering::AcqRel);
}

/// Makes `engine` (as in `Reading`) bounce as wanted from here on, or not. When its cuts since the last tick began.
pub fn bounce(engine: usize, want: Option<Want>) -> Beats {
    let beats = BOUNCE.lock().map_or(Beats::default(), |mut b| b.tick(want));
    BOUNCING.store(if want.is_some() { engine } else { 0 }, Ordering::Release);
    beats
}

/// Whether the engine watched by `bounce` was on its limit since this was last asked.
pub fn reached() -> bool {
    BOUNCE.lock().is_ok_and(|mut b| b.there())
}

type Whine = extern "win64" fn(usize);

static WHINE_ORIGINAL: AtomicUsize = AtomicUsize::new(0);
/// The part that spools up, 0 none.
static SPOOLING: AtomicUsize = AtomicUsize::new(0);
/// How much it should whine at least, as bits; below 0: it's the title's again, from this level on.
static LEVEL: AtomicU32 = AtomicU32::new(0);
/// The title's clock when the mod last said so, and where that clock is.
static SAID: AtomicU32 = AtomicU32::new(0);
static TIME: AtomicUsize = AtomicUsize::new(0);

/// Runs on the title's sound update: one comparison for all but the car on the launch.
extern "win64" fn whine(part: usize) {
    INSIDE.fetch_add(1, Ordering::AcqRel);
    let original = WHINE_ORIGINAL.load(Ordering::Acquire);
    if original != 0 {
        // SAFETY: the host's way on to the title's function, with the argument it was called with.
        unsafe { transmute::<usize, Whine>(original)(part) };
    }
    let time = TIME.load(Ordering::Acquire);
    if part != 0 && time != 0 && part == SPOOLING.load(Ordering::Acquire) {
        // SAFETY: the title just used this part, and only it does on this thread; its clock is always there.
        unsafe {
            let now = get::<u32>(time, 0);
            let level = f32::from_bits(LEVEL.load(Ordering::Relaxed));
            // If the mod has gone quiet it's the title's again too.
            let late = now.wrapping_sub(SAID.load(Ordering::Relaxed)) > 500;
            if !spool(part, if late { -level.abs() } else { level }) {
                SPOOLING.store(0, Ordering::Release);
            }
        }
    }
    INSIDE.fetch_sub(1, Ordering::AcqRel);
}

/// `false`: that was the last time.
///
/// # Safety
/// `part` is a turbo or supercharger of the title's.
unsafe fn spool(part: usize, level: f32) -> bool {
    let write = |at: usize, v: u32| unsafe { ((part + at) as *mut u32).write_unaligned(v) };
    // SAFETY: the caller's.
    let own: f32 = unsafe { get(part, PART_LEVEL) };
    let on = level > 0.0;
    write(PART_LEVEL, if on { own.max(level) } else { -level }.to_bits());
    if !on {
        write(PART_SMOOTH, (-level).to_bits());
    }
    on
}

fn this_thread() -> usize {
    thread_local!(static HERE: u8 = const { 0 });
    HERE.try_with(|here| std::ptr::from_ref(here) as usize).unwrap_or(0)
}

/// The title's own function that starts a sound by its id. Everything but this mod's own request goes on untouched, and
/// so does what the title asks for itself: it never starts an exhaust pop directly, only other mods do.
extern "win64" fn voice(id: u64, a: usize, b: usize, c: usize, d: usize) -> usize {
    INSIDE.fetch_add(1, Ordering::AcqRel);
    let mut id = id;
    let (asking, hush) = (ASKING.load(Ordering::Acquire), HUSH.load(Ordering::Acquire));
    let (mut silent, mut ours) = (false, false);
    if asking != 0 && asking == this_thread() {
        let known = KNOWN.load(Ordering::Relaxed);
        if let Some(f) = FAMILIES.iter().enumerate().find(|(i, f)| known & (1 << i) != 0 && id == voice_id(f.backfire.0)) {
            id = voice_id(f.1.pop.0 + LAYER.load(Ordering::Relaxed));
            PICKED.store(true, Ordering::Relaxed);
            ASKING.store(0, Ordering::Release);
            ours = true;
        }
    } else if hush != 0 && hush == this_thread() && FAMILIES.iter().any(|f| id == voice_id(f.pop.0)) {
        HUSHED.fetch_add(1, Ordering::Relaxed);
        silent = true;
    }
    let original = ORIGINAL.load(Ordering::Acquire);
    let made = if silent || original == 0 {
        0 // as when the title has no such sound
    } else {
        // SAFETY: the host's way on to the title's function, with the arguments it was called with.
        let original = unsafe { transmute::<usize, Voice>(original) };
        original(id, a, b, c, d)
    };
    if ours && WAIT.load(Ordering::Relaxed) != 0 {
        // SAFETY: under the guard `play` runs in, and only a sound where the title keeps them.
        unsafe { hold_back(made, WAIT.load(Ordering::Relaxed)) };
    }
    INSIDE.fetch_sub(1, Ordering::AcqRel);
    made
}

/// Makes a sound that hasn't started yet wait.
///
/// # Safety
/// Under the host's guard.
unsafe fn hold_back(sound: usize, ms: u32) {
    let pool = SOUNDS.load(Ordering::Acquire);
    // SAFETY: guarded reads; written only inside one of the title's sounds.
    unsafe {
        let places: usize = if pool == 0 { 0 } else { get(pool, 0) };
        if !sane(places) || !sane(sound) {
            return;
        }
        let there = (0..6).any(|i| {
            let (place, n) = (get::<usize>(places, i * PLACE + PLACE_START), get::<u16>(places, i * PLACE + PLACE_COUNT));
            sound >= place && (sound - place).is_multiple_of(SOUND) && (sound - place) / SOUND < n as usize
        });
        let own: u16 = if there { get(sound, SOUND_WAIT) } else { u16::MAX };
        if own <= 1000 {
            ((sound + SOUND_WAIT) as *mut u16).write_unaligned(own + ms.min(1000) as u16);
            WAITS.store(true, Ordering::Relaxed);
        }
    }
}

/// The gas flame's numbers before the torch changed them, and where it was then.
#[derive(Clone, Debug)]
pub struct Borrowed {
    rule: usize,
    was: Vec<(usize, u32)>,
    /// How far it goes with the car meanwhile, and how fast it is, in percent.
    pub set: [i64; 2],
}
/// The shortest and the longest time of an effect that ends by itself, in seconds.
const LASTS: usize = 0x78;
/// `ptxu_matrixweight:m_mtxweightkfp` and `ptxemitterrule:m_spawnrateoverdistkfp`.
const GOES_ALONG: u32 = 0xe7af_1a2c;
const PER_METRE: u32 = 0xe00e_5025;
/// `ptxemitterrule:m_spawnrateovertimekfp` and `ptxu_colour:m_emissiveintensitykfp`.
const PER_SECOND: u32 = 0x61c5_0318;
const GLOWS: u32 = 0x8306_b23a;
/// From here on a layer of the flame is the white cone at its start: that one glows 500, the fire behind it 1 and 2.
const CONE: f32 = 100.0;
/// What says how fast the fire is: `ptxemitterrule:m_speedscalarkfp` and `m_particlelifekfp`, `ptxu_acceleration:m_xyzminkfp` and
/// `m_xyzmaxkfp`, `ptxu_animatetexture:m_animratekfp`.
const FLIES: u32 = 0xc9fe_6abb;
const LIVES: u32 = 0x9fc4_652b;
const RISES: [u32; 2] = [0x30e3_27d4, 0x412a_554c];
const FLICKERS: u32 = 0x2946_e76f;
/// Where the values of a curve are, if it's the one called `name`: up to four numbers at each.
///
/// # Safety
/// Under the host's guard.
unsafe fn curve(at: usize, name: u32) -> Vec<usize> {
    // SAFETY: guarded reads.
    unsafe {
        let (keys, n): (usize, u16) = (get(at, 0), get(at, 8));
        if get::<[u32; 2]>(at, 0x20) != [name; 2] || !sane(keys) {
            return vec![];
        }
        (0..n.min(16) as usize).map(|k| keys + 32 * k + 0x10).collect()
    }
}
/// What to write where in the gas flame to make it a torch, see `borrow_gas`. `None`: it isn't built as expected.
///
/// # Safety
/// Under the host's guard.
unsafe fn fitted(rule: usize, along: f32, cone: bool, speed: f32) -> Option<Vec<(usize, u32)>> {
    // SAFETY: guarded reads, of numbers found under their names.
    unsafe {
        let (events, n): (usize, u16) = (get(rule, 0x38), get(rule, 0x40));
        if !sane(events) || n > 32 {
            return None;
        }
        let mut new = vec![(rule + LASTS, get(rule, LASTS)), (rule + LASTS + 4, get(rule, LASTS + 4))];
        for i in 0..n as usize {
            let event: usize = get(events, 8 * i);
            let (emitter, particle): (usize, usize) = if sane(event) { (get(event, 0x50), get(event, 0x58)) } else { (0, 0) };
            if !sane(emitter) || !sane(particle) {
                return None;
            }
            // Its count goes to none, the room for it stays.
            if get::<[u32; 2]>(emitter, 0x90 + 0x20) == [PER_METRE; 2] && get::<u32>(emitter, 0x90 + 8) == 0x1_0001 {
                new.push((emitter + 0x98, 0x1_0000));
            }
            let (parts, m): (usize, u16) = (get(particle, 0x188), get(particle, 0x190));
            let parts: Vec<usize> = (0..if sane(parts) { m.min(32) as usize } else { 0 }).map(|k| get(parts, 8 * k)).filter(|p| sane(*p)).collect();
            for at in parts.iter().flat_map(|p| curve(p + 0x10, GOES_ALONG)).flat_map(|at| [at, at + 4]) {
                let own: f32 = get(at, 0);
                if (0.0..=1.0).contains(&own) {
                    new.push((at, own.max(along).to_bits()));
                }
            }
            if !cone && parts.iter().any(|p| curve(p + 0x10, GLOWS).first().is_some_and(|at| get::<f32>(*at, 0) >= CONE)) {
                // None of it is made any more.
                new.extend(curve(emitter + 0x50, PER_SECOND).into_iter().flat_map(|at| [(at, 0), (at + 4, 0)]));
                continue;
            }
            // The fire itself, the layers with moving pictures: the same way in another time, and as much of it in the air.
            let pictures: Vec<usize> = parts.iter().flat_map(|p| curve(p + 0x10, FLICKERS)).collect();
            if speed == 1.0 || pictures.is_empty() {
                continue;
            }
            let mut times = |at: Vec<usize>, by: f32| {
                for at in at.into_iter().flat_map(|at| [at, at + 4, at + 8]) {
                    new.push((at, (get::<f32>(at, 0) * by).to_bits()));
                }
            };
            times(pictures, speed);
            times(curve(emitter + 0x50, PER_SECOND), speed);
            times(curve(emitter + 0xd0, LIVES), 1.0 / speed);
            times(curve(emitter + 0x150, FLIES), speed);
            for p in parts.iter().filter(|p| get::<u32>(**p, 0x30) == RISES[0]) {
                times(curve(p + 0x10, RISES[0]), speed * speed);
                times(curve(p + 0x50, RISES[1]), speed * speed);
            }
        }
        Some(new)
    }
}
/// Where the title keeps an effect, looked up by name in all the effect files it has loaded.
///
/// # Safety
/// Under the host's guard.
unsafe fn effect_rule(base: usize, effect: u32) -> Option<usize> {
    const FIND: usize = 0x0298_3b90;
    const FIND_BYTES: [u8; 17] = [0x4c, 0x8b, 0x01, 0x0f, 0xb7, 0xc2, 0x48, 0x8d, 0x15, 0xa3, 0x80, 0x23, 0x05, 0x8b, 0x54, 0x82, 0x08];
    const LIVE: usize = 0x07bb_bc00;
    const BUSY: usize = 0x07bb_bc20;
    const NAMES: usize = 0x07bb_bc48;
    const FILES: usize = 0x07bb_c050;
    // SAFETY: guarded reads.
    unsafe {
        if get::<[u8; 17]>(base, FIND) != FIND_BYTES {
            return None;
        }
        (0..256).find_map(|i| {
            let word = i / 64 * 8;
            let there = (get::<u64>(base, LIVE + word) & !get::<u64>(base, BUSY + word)) >> (i % 64) & 1 != 0;
            let file: usize = if there && get::<u32>(base, NAMES + 4 * i) != 0 { get(base, FILES + 8 * i) } else { 0 };
            let list: usize = if sane(file) { get(file, 0x28) } else { 0 };
            if !sane(list) {
                return None;
            }
            let (names, n, rules, m): (usize, u16, usize, u16) = (get(list, 0x20), get(list, 0x28), get(list, 0x30), get(list, 0x38));
            if n != m || n > 4096 || !sane(rules) || names < 0x1_0000 {
                return None;
            }
            let k = (0..n as usize).find(|&k| get::<u32>(names, 4 * k) == effect)?;
            Some(get::<usize>(rules, 8 * k)).filter(|r| sane(*r))
        })
    }
}

fn sane(p: usize) -> bool {
    (0x1_0000..0x8000_0000_0000).contains(&p) && p & 7 == 0
}

/// # Safety
/// `at + offset` must be readable, or this runs under the host's guard.
unsafe fn get<T: Copy>(at: usize, offset: usize) -> T {
    // SAFETY: the caller's.
    unsafe { ((at + offset) as *const T).read_unaligned() }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Reading {
    pub rpm: f32,
    pub idle: f32,
    pub redline: f32,
    /// How much fuel the engine gets, 0 to 1: none on the rev limiter, whatever the pedal says.
    pub throttle: f32,
    pub gear: i32,
    /// The gear the automatic is changing to, `gear` when it isn't, and the highest there is (1: it can't shift).
    pub target: i32,
    pub top: i32,
    /// The clutch is open: between gears, or in Kerosene's neutral.
    pub open: bool,
    pub combustion: bool,
    /// Where the title takes the fuel away.
    pub limit: f32,
    /// Where the title keeps the engine.
    pub engine: usize,
}

/// RPM in the title's unit, radians a second.
const RPM: f32 = 9.549_297;

impl Reading {
    /// The engine bouncing off `rpm`, once every `ms`.
    pub fn want(rpm: f32, ms: i64) -> Want {
        Want { limit: rpm / RPM, span: ms as f32, rise: 0.5 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Both = 0,
    Sharp = 1,
    Bass = 2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Played {
    No,
    /// This car's exhaust pop.
    Pop,
    /// The car's engine isn't in a known family: its whole backfire.
    Whole,
}

#[repr(C, align(16))]
struct Request([u8; 0x3b0]);

/// The turbo or supercharger of a car, as far as sound goes.
#[derive(Clone, Copy, Debug)]
pub struct Blower {
    part: usize,
    pub turbo: bool,
    /// How much it whines at most, by itself.
    pub top: f32,
}

/// Sounds one engine may have running before this mod waits, and before it stops adding copies.
const CROWDED: u32 = 128;
const BUSY: u32 = 40;
/// Free places for sounds a pop needs, and those left before it gets copies: the title's own sounds need some too, and the
/// next pops matter more than louder ones.
const ROOM: u16 = 40;
const PLENTY: u16 = 140;
/// And before more copies than usual: they mustn't take what the next pops' usual ones need.
const LOTS: u16 = 300;

/// How a pop is started.
#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub copies: u32,
    /// So many of them also when there isn't much room.
    pub usual: u32,
    /// Of each copy.
    pub db: f32,
    pub cents: i32,
    /// Milliseconds until it sounds.
    pub wait: u32,
}

/// What became of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Outcome {
    pub played: Played,
    pub copies: u32,
    /// Free places for sounds before it.
    pub free: u16,
    /// It waits as asked, or needn't.
    pub waits: bool,
}

#[derive(Clone, Copy)]
pub struct Title {
    host: Host,
    base: usize,
}

impl Title {
    /// `Err`: what differs from build 1.0.2.1.
    pub fn check(host: Host) -> Result<Self, String> {
        if host.title_timestamp() != BUILD {
            return Err("this isn't build 1.0.2.1".into());
        }
        let base = host.title_base();
        let more = host.raw().detours_more;
        for (at, want) in SIGNATURES {
            let mut now = [0u8; 32];
            // SAFETY: `now` holds the length asked for.
            let ok =
                unsafe { (more.original_bytes)(more.ctx, base + at, now.as_mut_ptr(), want.len()) } || host.memory().read(base + at, &mut now[..want.len()]); // an older host
            if !ok || now[..want.len()] != *want {
                return Err(format!("the code at {at:#x} is {}", if ok { "different" } else { "unreadable" }));
            }
        }
        Ok(Self { host, base })
    }

    /// Not while mods load: Kerosene looks at this function's bytes then, and wants them untouched.
    pub fn hook(&self) -> Result<u64, u32> {
        let handle = self.install(VOICE, &VOICE_BYTES, voice as Voice as usize, &ORIGINAL)?;
        SOUNDS.store(self.base + SOUND_POOL, Ordering::Release);
        Ok(handle)
    }
    /// For `bounce`.
    pub fn hook_fuel(&self) -> Result<u64, u32> {
        self.install(FUEL, &FUEL_BYTES, fuel as Fuel as usize, &FUEL_ORIGINAL)
    }
    /// For `spool`.
    pub fn hook_whine(&self) -> Result<u64, u32> {
        let handle = self.install(WHINE, &WHINE_BYTES, whine as Whine as usize, &WHINE_ORIGINAL)?;
        TIME.store(self.base + CLOCK, Ordering::Release);
        Ok(handle)
    }
    /// `detour` must have the target's signature.
    fn install(&self, target: usize, bytes: &'static [u8], detour: usize, original: &'static AtomicUsize) -> Result<u64, u32> {
        let desc = DetourDesc {
            size: DetourDesc::SIZE_V1_6,
            flags: 0,
            target: self.base + target,
            expected: bytes.as_ptr(),
            expected_len: bytes.len(),
            detour,
            out_original: original.as_ptr(),
        };
        let api = self.host.raw().detours;
        let mut handle = 0;
        // SAFETY: `desc` and `handle` live through the call; the detour has the target's signature.
        match unsafe { (api.install)(api.ctx, &desc, &mut handle) } {
            HOOK_OK => Ok(handle),
            why => Err(why),
        }
    }

    pub fn unhook(&self, handle: u64) {
        let api = self.host.raw().detours;
        ASKING.store(0, Ordering::Release);
        HUSH.store(0, Ordering::Release);
        BOUNCING.store(0, Ordering::Release);
        SPOOLING.store(0, Ordering::Release);
        // SAFETY: a live handle of this mod.
        unsafe { (api.remove)(api.ctx, handle) };
        let end = std::time::Instant::now() + std::time::Duration::from_millis(250);
        while INSIDE.load(Ordering::Acquire) != 0 && std::time::Instant::now() < end {
            std::thread::yield_now();
        }
    }

    /// Script thread: other mods' exhaust pops asked for from here on stay quiet, or don't.
    pub fn hush(&self, on: bool) {
        HUSH.store(if on { this_thread() } else { 0 }, Ordering::Release);
    }

    /// # Safety
    /// `rva` is one of `SIGNATURES`' functions that takes one argument; under the guard.
    unsafe fn one(&self, rva: usize, argument: usize) -> usize {
        // SAFETY: the caller's.
        unsafe { transmute::<usize, extern "win64" fn(usize) -> usize>(self.base + rva)(argument) }
    }

    /// The car's id in the title, from its script handle. 0: none.
    pub fn id(&self, handle: [u64; 2]) -> u32 {
        let read = self.host.memory_ext().run_guarded(|| {
            #[repr(C, align(16))]
            struct Handle([u64; 2]);
            let handle = Handle(handle);
            // SAFETY: checked functions and guarded reads.
            unsafe {
                let vehicle = self.one(VEHICLE, std::ptr::from_ref(&handle) as usize);
                if sane(vehicle) { get::<u32>(vehicle, 0x9c) } else { 0 }
            }
        });
        read.ok().filter(|&id| id != u32::MAX).unwrap_or(0)
    }

    pub fn read(&self, id: u32) -> Option<Reading> {
        let read = self.host.memory_ext().run_guarded(|| {
            let id = id as usize;
            // SAFETY: checked functions and guarded reads.
            unsafe {
                if self.one(TOWED, id) != 0 {
                    return None;
                }
                let (gearbox, engines) = (self.one(GEARBOX, id), self.one(ENGINES, id));
                if !sane(gearbox) || !sane(engines) {
                    return None;
                }
                let (engine, n): (usize, i32) = (get(engines, 0xf0), get(engines, 0xec));
                let gearbox = gearbox + 0x10;
                let (count, first, now): (i32, i32, i32) = (get(gearbox, 0xd4), get(gearbox, 0xe8), get(gearbox, 0xc4));
                if !sane(engine) || !(1..=16).contains(&n) || !(1..=16).contains(&count) || !(0..count).contains(&first) || !(0..count).contains(&now) {
                    return None;
                }
                let reverse: i32 = get(gearbox, 0xe4);
                let want: i32 = get(gearbox, 0xcc);
                let named = |n: i32| if n == reverse { -1 } else { n - first + 1 };
                let redline = get::<f32>(engine, 0x70) * RPM;
                let kind: usize = get(engine, 0x10);
                let least = if sane(kind) { (1.0 - get::<f32>(kind, 0x24)) * get::<f32>(engine, 0xd0) } else { 0.99 };
                Some(Reading {
                    rpm: get::<f32>(engine, 0x34) * RPM,
                    idle: get::<f32>(engine, 0x74) * RPM,
                    redline,
                    throttle: get(engine, 0x30),
                    gear: named(now),
                    target: named(if (0..count).contains(&want) { want } else { now }),
                    top: if get::<u8>(gearbox, 0xf5) != 0 { 1 } else { count - first },
                    open: get::<u8>(gearbox, 0x6c) != 0 && get::<f32>(gearbox, 0x58) < 0.5,
                    combustion: (0..n as usize).any(|i| get::<u8>(engine + 0x120 * i, 0xed) == 0),
                    limit: redline * if (0.5..=1.0).contains(&least) { least } else { 0.99 },
                    engine,
                })
            }
        });
        let mut r = read.ok().flatten()?;
        if !(0.0..=40_000.0).contains(&r.rpm) || !(1_000.0..=25_000.0).contains(&r.redline) {
            return None;
        }
        if !(300.0..r.redline * 0.6).contains(&r.idle) {
            r.idle = (r.redline * 0.4).min(850.0);
        }
        Some(r)
    }

    /// Whether no other mod has changed the title's gearbox code.
    pub fn gearbox_free(&self) -> bool {
        let mut now = [0u8; 5];
        self.host.memory().read(self.base + GEARBOX_CODE, &mut now) && now == GEARBOX_BYTES
    }

    /// Finishes the gear change the title has begun, or calls it off. `false`: the gearbox isn't what it was, nothing done.
    pub fn shift(&self, id: u32, act: Act) -> bool {
        let done = self.host.memory_ext().run_guarded(|| {
            // SAFETY: checked functions and guarded reads; written only after everything read made sense, and only values
            // the title itself sets at the end of a gear change.
            unsafe {
                let gearbox = self.one(GEARBOX, id as usize);
                if !sane(gearbox) {
                    return false;
                }
                let gearbox = gearbox + 0x10;
                let (count, first): (i32, i32) = (get(gearbox, 0xd4), get(gearbox, 0xe8));
                let (Act::Into(gear) | Act::Stay(gear)) = act;
                let gear = first + gear - 1;
                let (ratios, last): (usize, f32) = (get(gearbox, 0x28), get(gearbox, 0x78));
                if !(1..=16).contains(&count) || !(0..count).contains(&first) || !(first..count).contains(&gear) || !sane(ratios) {
                    return false;
                }
                let ratio = get::<f32>(ratios, 4 * gear as usize) * last;
                if !(0.0001..1000.0).contains(&ratio.abs()) {
                    return false;
                }
                let int = |at: usize, v: i32| ((gearbox + at) as *mut i32).write_unaligned(v);
                let float = |at: usize, v: f32| ((gearbox + at) as *mut f32).write_unaligned(v);
                int(0xcc, gear);
                float(0x70, 0.0);
                if let Act::Into(_) = act {
                    int(0xc4, gear);
                    float(0x84, ratio);
                    // The clutch closed.
                    float(0x58, 1.0);
                    float(0x60, 1.0);
                    ((gearbox + 0x6c) as *mut u8).write(0);
                }
                true
            }
        });
        done.unwrap_or(false)
    }

    /// The plate as shown on the car, or (`copy`) the one its parts list keeps, which can come later.
    pub fn plate(&self, id: u32, copy: bool) -> Option<String> {
        let read = self.host.memory_ext().run_guarded(|| {
            let id = id as usize;
            // SAFETY: checked functions and guarded reads.
            unsafe {
                let text = if copy {
                    match self.one(MOD_PARTS, id) {
                        parts if sane(parts) => parts + 0x508,
                        _ => return [0; 8],
                    }
                } else {
                    let visual = self.one(VISUAL, id);
                    let owner = if visual == 0 { 0 } else { get(visual, 8) };
                    let data = if owner == 0 { 0 } else { self.one(PLATE_DATA, owner) };
                    if data == 0 { 0 } else { self.one(PLATE_TEXT, data) }
                };
                let mut out = [0u8; 8];
                if text != 0 {
                    for (i, b) in out.iter_mut().enumerate() {
                        *b = get(text, i);
                        if *b == 0 {
                            break;
                        }
                    }
                }
                out
            }
        });
        crate::book::plate(&read.ok()?)
    }

    /// Fewest free places for sounds in the five the title uses for cars.
    ///
    /// # Safety
    /// Under the guard.
    unsafe fn free(&self) -> u16 {
        // SAFETY: guarded reads.
        unsafe {
            let places: usize = get(self.base, SOUND_POOL);
            if !sane(places) {
                return 0;
            }
            (0..5).map(|i| get::<u16>(places, i * PLACE + PLACE_FREE)).min().unwrap_or(0)
        }
    }

    /// Starts a pop, with fewer copies when the engine or the title is busy. Script thread only.
    /// `Err`: the title faulted; nothing more is asked for in this session.
    pub fn play(&self, id: u32, layer: Layer, how: Start) -> Result<Outcome, ()> {
        let played = self.host.memory_ext().run_guarded(|| {
            // SAFETY: checked functions and guarded reads; the request is the title's own, built and ended by it.
            unsafe {
                let entity = self.one(ENTITY, id as usize);
                let audio = if entity == 0 { 0 } else { self.one(AUDIO, entity) };
                let engine: usize = if audio == 0 { 0 } else { get(audio, 0x68) };
                let mut result = Outcome { played: Played::No, copies: 0, free: self.free(), waits: true };
                if engine == 0 {
                    return result;
                }
                let playing = (engine + 0x1f4) as *const u32;
                let hash = |sound: u32| self.one(SOUND_HASH, sound as usize) as u32;
                let mut known = 0;
                for (i, f) in FAMILIES.iter().enumerate() {
                    let same = hash(f.backfire.0) == f.backfire.1 && (0..3).all(|k| hash(f.pop.0 + k) == f.pop.1[k as usize]);
                    known |= u32::from(same) << i;
                }
                for copy in 0..how.copies {
                    let before = playing.read_volatile();
                    let (most, least) = if copy == 0 { (CROWDED, ROOM) } else { (BUSY, if copy < how.usual { PLENTY } else { LOTS }) };
                    if before >= most || self.free() < least {
                        break;
                    }
                    let mut request = Request([0; 0x3b0]);
                    let at = std::ptr::from_mut(&mut request) as usize;
                    self.one(REQUEST, at);
                    let parameter = transmute::<usize, extern "win64" fn(usize, u32, u32)>(self.base + PARAMETER);
                    for (name, value) in [
                        (0xb8f9_d92f, 0.25f32),
                        (0xefcd_993d, 1.0),
                        (0xe326_fbea, 0.01),
                        (0x37b8_b90d, 1.0),
                        (0xdb13_ffbf, 0.0),
                        (0xda8f_8d9b, 1.0),
                        (0x7c46_ecec, 0.0),
                        (0x7423_23d9, 1.0),
                        (0xbb30_4615, 0.1),
                    ] {
                        parameter(at, name, value.to_bits());
                    }
                    ((at + 0x14c) as *mut f32).write_unaligned(how.db.clamp(-60.0, 24.0));
                    ((at + 0x270) as *mut i16).write_unaligned(how.cents.clamp(-1500, 1500) as i16);
                    // The title lets an engine backfire only now and then: this one is due.
                    ((engine + 0x210) as *mut u32).write_unaligned(get::<u32>(self.base, CLOCK).wrapping_sub(64));
                    KNOWN.store(known, Ordering::Relaxed);
                    LAYER.store(layer as u32, Ordering::Relaxed);
                    PICKED.store(false, Ordering::Relaxed);
                    WAITS.store(false, Ordering::Relaxed);
                    WAIT.store(how.wait, Ordering::Relaxed);
                    ASKING.store(this_thread(), Ordering::Release);
                    transmute::<usize, extern "win64" fn(usize, u32, usize)>(self.base + EVENT)(engine, 0x5f6b_9093, at);
                    ASKING.store(0, Ordering::Release);
                    self.one(REQUEST_END, at + 0x37a);
                    result.played = match (playing.read_volatile() > before, PICKED.load(Ordering::Relaxed)) {
                        (false, _) => break,
                        (true, true) => Played::Pop,
                        (true, false) => Played::Whole,
                    };
                    result.copies += 1;
                    result.waits &= how.wait == 0 || WAITS.load(Ordering::Relaxed);
                }
                result
            }
        });
        ASKING.store(0, Ordering::Release);
        played.map_err(|_| ())
    }

    /// Keeps the title from letting this car's engine backfire by itself for a moment: it waits 61 ms after the last one.
    pub fn calm(&self, id: u32) {
        let _ = self.host.memory_ext().run_guarded(|| {
            // SAFETY: checked functions, guarded reads and the time of the last backfire, as the title writes it there.
            unsafe {
                let entity = self.one(ENTITY, id as usize);
                let audio = if entity == 0 { 0 } else { self.one(AUDIO, entity) };
                let engine: usize = if audio == 0 { 0 } else { get(audio, 0x68) };
                if sane(engine) {
                    ((engine + 0x210) as *mut u32).write_unaligned(get::<u32>(self.base, CLOCK));
                }
            }
        });
    }

    /// The turbo or supercharger the car has now, `None` without one or with the engine off.
    pub fn blower(&self, id: u32) -> Option<Blower> {
        let found = self.host.memory_ext().run_guarded(|| {
            // SAFETY: checked functions and guarded reads, found the way the title's own engine sound finds them.
            unsafe {
                let entity = self.one(ENTITY, id as usize);
                let table: usize = if sane(entity) { get(entity, 0) } else { 0 };
                let parts: usize = if sane(table) { get(table, 0x160) } else { 0 };
                let audio = if table == 0 { 0 } else { self.one(AUDIO, entity) };
                let engine: usize = if audio == 0 { 0 } else { get(audio, 0x68) };
                if !(self.base + 0x1000..self.base + CODE_END).contains(&parts) || !sane(engine) || get::<u32>(engine, 0x18) == 3 {
                    return None;
                }
                let parts = transmute::<usize, extern "win64" fn(usize) -> usize>(parts)(entity);
                if !sane(parts) {
                    return None;
                }
                let find = transmute::<usize, extern "win64" fn(usize, u32) -> usize>(self.base + PART);
                let curve = transmute::<usize, extern "win64" fn(usize, f32) -> f32>(self.base + CURVE);
                let name = |sound: u32| Some(self.one(SOUND_HASH, sound as usize) as u32).filter(|n| *n != SILENCE).unwrap_or(0);
                for (kind, table, turbo) in [(joaat("turbo"), TURBO_TABLE, true), (joaat("supercharger"), CHARGER_TABLE, false)] {
                    let part = find(parts, kind);
                    if !sane(part) || get::<usize>(part, 0) != self.base + table || get::<usize>(part, 0x40) != entity {
                        continue;
                    }
                    let own: usize = get(part, 0x48);
                    let own: usize = if sane(own) { get(own, 0x10) } else { 0 };
                    if own == 0 {
                        continue;
                    }
                    // Every car can have the part, but one that isn't fitted has no sound.
                    if name(get(own, 0x10)) == 0 {
                        continue;
                    }
                    let real = |v: f32| if v > 0.0 && v <= 4.0 { v } else { 1.0 };
                    let top = real((5..=10).map(|i| curve(part + 0xa0, 0.1 * i as f32)).fold(0.0, f32::max));
                    return Some(Blower { part, turbo, top });
                }
                None
            }
        });
        found.ok().flatten()
    }

    /// It whines at least at `level` (1: all it can) from here on; or it's the title's again.
    pub fn spool(&self, to: Option<(&Blower, f32)>) {
        if let Some((b, level)) = to {
            let mut now = [0u8; 4];
            self.host.memory().read(self.base + CLOCK, &mut now);
            SAID.store(u32::from_le_bytes(now), Ordering::Relaxed);
            LEVEL.store((level.clamp(0.01, 1.0) * b.top).to_bits(), Ordering::Relaxed);
            SPOOLING.store(b.part, Ordering::Release);
        } else if SPOOLING.load(Ordering::Acquire) != 0 {
            LEVEL.store((-f32::from_bits(LEVEL.load(Ordering::Relaxed)).abs()).to_bits(), Ordering::Relaxed);
        }
    }
}

/// Bones an exhaust can have: exhaust, exhaust_2 … exhaust_16.
const EXHAUSTS: [u32; 16] = [
    0x80116e55, 0xb5a13fd0, 0xfee4d256, 0x111776bb, 0x63571b31, 0x7594bfac, 0xbf06529a, 0xd0ccf627, 0x1a618947, 0x9afe161a, 0xd6838d20, 0xe841b09c, 0xb228c46b,
    0xc5ebebf1, 0x1f8b1f36, 0x31134246,
];
const CORE: u64 = 0xc27b_fea1;
/// A gas tank that was shot: `ent_sht_dir_flame`.
pub const GAS: u32 = 0xf9f1_245b;
/// How big a coloured crackle is, of what the short flash would be.
const SMALL: f32 = 0.45;
/// The mod shop's "Exhaust Flames", and its parts that have a colour: the title's own numbers for them (1.0.2.1).
const FLAME_SLOT: u64 = 0x2a1b_3fe0;
const TINTS: [(u32, &str, [u8; 3]); 11] = [
    (0x1b92_1e98, "pink", [255, 145, 212]),
    (0x1f7c_6f61, "green", [69, 255, 47]),
    (0x4b04_cc43, "purple", [142, 0, 255]),
    (0x5760_579b, "blue", [0, 0, 255]),
    (0x7da6_ac13, "hot pink", [255, 0, 255]),
    (0x8c94_ad51, "red", [255, 0, 0]),
    (0x9c6d_de50, "lime green", [156, 255, 0]),
    (0xac33_f140, "cyan", [0, 255, 255]),
    (0xb7a8_aecb, "violet", [238, 130, 238]),
    (0xd680_efa0, "white", [255, 255, 255]),
    (0xf8cc_c62d, "yellow", [255, 217, 0]),
];
/// The name and colour of a part of that kind. `None`: the plain flame.
pub fn tint(part: u32) -> Option<(&'static str, [u8; 3])> {
    TINTS.iter().find(|t| t.0 == part).map(|t| (t.1, t.2))
}

const fn joaat(name: &str) -> u32 {
    let (b, mut h, mut i) = (name.as_bytes(), 0u32, 0);
    while i < b.len() {
        h = h.wrapping_add(b[i].to_ascii_lowercase() as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// The camera and its heading, the exhausts, and whether the camera is in the car.
pub type Heard = ([f32; 3], f32, [f32; 3], bool);

/// The title's script calls. Script thread only.
#[derive(Clone, Copy)]
pub struct Script(pub Host);

fn cells(v: [f32; 3]) -> [u64; 2] {
    [u64::from(v[0].to_bits()) | u64::from(v[1].to_bits()) << 32, u64::from(v[2].to_bits())]
}
fn vector(c: [u64; 2]) -> [f32; 3] {
    [f32::from_bits(c[0] as u32), f32::from_bits((c[0] >> 32) as u32), f32::from_bits(c[1] as u32)]
}

impl Script {
    fn call<const N: usize>(&self, hash: u64, args: &[u64]) -> [u64; N] {
        // SAFETY: the mod's tick, on the script thread, with each native's own arguments.
        unsafe { self.0.natives().call(hash, args) }.unwrap_or([0; N])
    }
    fn yes(&self, hash: u64, args: &[u64]) -> bool {
        self.call::<1>(hash, args)[0] & 0xff != 0
    }
    fn float(&self, hash: u64, args: &[u64]) -> f32 {
        let v = f32::from_bits(self.call::<1>(hash, args)[0] as u32);
        if v.is_finite() { v } else { 0.0 }
    }
    /// The car the player sits in, and whether at the wheel.
    pub fn car(&self) -> Option<([u64; 2], bool)> {
        let me: [u64; 2] = self.call(0x6471_f11f_f69d_8a77, &[]);
        if me == [0; 2] || !self.yes(0xe2da_35f4_6685_4298, &[me[0], me[1], 0, 0, 0]) {
            return None;
        }
        let car: [u64; 2] = self.call(0xe5d1_5782_9f6b_52fe, &[me[0], me[1], 0]);
        if car == [0; 2] || !self.yes(0xd1f0_e988_2bd4_2914, &car) {
            return None;
        }
        let driver: [u64; 2] = self.call(0x8f49_ac99_44bf_22dd, &[car[0], car[1], u64::from(u32::MAX)]);
        Some((car, driver == me))
    }
    pub fn model(&self, car: [u64; 2]) -> u64 {
        self.call::<1>(0x6def_2c9a_2589_560c, &car)[0]
    }
    pub fn on_wheels(&self, model: u64) -> bool {
        [0xa48b_c4ea_8663_0383, 0x5350_7852_9427_c5e3, 0x6241_eb3f_464a_92e9].iter().all(|&kind| !self.yes(kind, &[model]))
    }
    pub fn clock(&self) -> u32 {
        self.call::<1>(0x582c_0998_b098_1713, &[])[0] as u32
    }
    pub fn dark(&self) -> bool {
        self.yes(0x20d0_07b8_0ab8_d37f, &[])
    }
    /// Speed, pedals and handbrake.
    pub fn driving(&self, car: [u64; 2], x: &mut Input) {
        const GAS: u64 = joaat("INPUT_VEH_ACCELERATE") as u64;
        const BRAKE: u64 = joaat("INPUT_VEH_BRAKE") as u64;
        const HAND: u64 = joaat("INPUT_VEH_HANDBRAKE") as u64;
        let pad = (0..4).find_map(|slot| self.0.input().pad_state(slot)).unwrap_or_default();
        x.speed = self.float(0x5acc_207e_0494_5aef, &car).abs();
        // Its movement seen from the car: a tenth of the way or so to the side is grip, more is a slide.
        let [side, ahead, _] = vector(self.call(0x95be_623a_0d24_f67e, &[car[0], car[1], 1]));
        x.sliding = side.abs() > 1.2 && side.abs() > 0.18 * ahead.abs();
        x.gas = if pad.right_trigger >= 0.05 { pad.right_trigger } else { self.float(0x13ad_f63a_a47b_2f63, &[0, GAS]) }.clamp(0.0, 1.0);
        x.brake = pad.left_trigger.max(self.float(0x13ad_f63a_a47b_2f63, &[0, BRAKE])).clamp(0.0, 1.0);
        x.hand = self.float(0xacd8_4a9c_13c3_6472, &[0, HAND]) > 0.5;
    }
    /// Loads the particle effects the flames are in. `false`: not there yet.
    pub fn flames_ready(&self) -> bool {
        let ready = self.yes(0x6ec7_0a29_9a44_8d0d, &[CORE]);
        if !ready {
            self.call::<1>(0x43f2_b170_0d4d_cac4, &[CORE]);
        }
        ready
    }
    #[cfg(feature = "lab")]
    pub fn exhausts(&self, car: [u64; 2]) -> Vec<[f32; 3]> {
        self.outlets(car).into_iter().map(|f| f.1).collect()
    }
    /// Where the car's exhausts end, seen from the car, the outermost first, each with the number of its part of the car.
    pub fn outlets(&self, car: [u64; 2]) -> Vec<(u32, [f32; 3])> {
        let mut found: Vec<(u32, [f32; 3])> = Vec::new();
        for name in EXHAUSTS {
            let bone = self.call::<1>(0x3893_edb1_4535_7016, &[car[0], car[1], u64::from(name)])[0] as u32;
            if bone as i32 <= 0 {
                continue;
            }
            let at: [u64; 2] = self.call(0xcb97_e35a_7d30_5af1, &[car[0], car[1], u64::from(bone)]);
            let at = vector(self.call(0xd365_1963_b683_94e5, &[car[0], car[1], at[0], at[1]]));
            let far = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>();
            // One flash for each outlet, never at the car's middle.
            if (0.01..400.0).contains(&far(at, [0.0; 3])) && found.iter().all(|f| f.0 != bone && far(f.1, at) >= 0.0009) {
                found.push((bone, at));
            }
        }
        found.sort_by(|a, b| b.1[0].abs().total_cmp(&a.1[0].abs()));
        found
    }
    /// How a part of the car is turned, in radians; the last says how far to the left.
    pub fn aside(&self, car: [u64; 2], part: u32) -> [f32; 3] {
        vector(self.call(0xe3ed_b5dd_bde4_cb12, &[car[0], car[1], u64::from(part), 0, 2]))
    }
    /// Makes the title's gas flame fit for a car that drives: `set`, in percent, is how far its fire goes with the car, and how fast it flies out, to get as far as before. A tank stands, so
    /// as made the jet stays behind where it was lit, and gets longer the faster the car is; all of the title's own exhaust flames
    /// go along. Also no more of it with each metre, and without the white cone at the exhaust ("so only the orange flame stays")
    /// unless `cone`. Returns what it was, for `give_back`.
    pub fn borrow_gas(&self, set: [i64; 2], cone: bool) -> Option<Borrowed> {
        let mut out: Option<Borrowed> = None;
        let _ = self.0.memory_ext().run_guarded(|| {
            // SAFETY: guarded reads; written only to numbers found under their names in this effect.
            unsafe {
                let Some(rule) = effect_rule(self.0.title_base(), GAS) else { return };
                let Some(new) = fitted(rule, 0.01 * set[0] as f32, cone, 0.01 * set[1] as f32) else { return };
                let was = new.iter().map(|&(at, _)| (at, get(at, 0))).collect();
                new.iter().for_each(|&(at, v)| (at as *mut u32).write_unaligned(v));
                out = Some(Borrowed { rule, was, set });
            }
        });
        out
    }
    /// As the title made it.
    pub fn give_back(&self, b: Borrowed) {
        let _ = self.0.memory_ext().run_guarded(|| {
            // SAFETY: guarded; the effect is still where it was when these were read there.
            unsafe {
                if effect_rule(self.0.title_base(), GAS) == Some(b.rule) {
                    b.was.iter().for_each(|&(at, v)| (at as *mut u32).write_unaligned(v));
                }
            }
        });
    }
    /// How long the gas flames lit from now on burn. `false`: they aren't loaded, or not as expected.
    pub fn gas_lasts(&self, seconds: f32) -> bool {
        let mut done = false;
        let _ = self.0.memory_ext().run_guarded(|| {
            // SAFETY: guarded reads; written only where the title keeps this effect's time, after its name was found there.
            unsafe {
                let Some(rule) = effect_rule(self.0.title_base(), GAS) else { return };
                if get::<[f32; 2]>(rule, LASTS).iter().all(|v| (0.01..=60.0).contains(v)) {
                    ((rule + LASTS) as *mut [f32; 2]).write_unaligned([seconds; 2]);
                    done = true;
                }
            }
        });
        done
    }
    /// Lights the title's burning gas leak at `at`. As made it shoots straight up: `turn` is in radians, first over to the back
    /// and then to the side.
    pub fn jet(&self, car: [u64; 2], at: [f32; 3], turn: [f32; 3], scale: f32, alpha: f32, tint: Option<[u8; 3]>) {
        self.faint(alpha);
        if let Some(rgb) = tint {
            self.call::<1>(0x9a88_5ca4_9f47_a412, &rgb.map(|c| u64::from((f32::from(c) / 255.0).to_bits())));
        }
        let (at, turn) = (cells(at), cells(turn));
        self.call::<1>(0x3dcb_22ed_5ef2_4f80, &[CORE]);
        self.call::<1>(0xeccb_f9de_a319_8df7, &[u64::from(GAS), car[0], car[1], at[0], at[1], turn[0], turn[1], u64::from(scale.to_bits()), 0, 0, 0, 0, 0]);
    }
    /// Where the exhausts end in the world, their middle; and where the camera is, how it's turned, and whether it's in the car.
    pub fn hears(&self, car: [u64; 2]) -> Option<Heard> {
        let from = self.call::<2>(0xf467_a691_a6ac_dfdf, &[]);
        // Radians, the heading last.
        let heading = vector(self.call(0xa7d6_a859_fdad_2d4a, &[2]))[2];
        let mut ends: Vec<[f32; 3]> = Vec::new();
        for name in EXHAUSTS.into_iter().take(4) {
            let bone = self.call::<1>(0x3893_edb1_4535_7016, &[car[0], car[1], u64::from(name)])[0] as u32;
            if bone as i32 > 0 {
                ends.push(vector(self.call(0xcb97_e35a_7d30_5af1, &[car[0], car[1], u64::from(bone)])));
            }
        }
        if from == [0; 2] || ends.is_empty() {
            return None;
        }
        let at = [0, 1, 2].map(|i| ends.iter().map(|e| e[i]).sum::<f32>() / ends.len() as f32);
        let [side, ahead, up] = vector(self.call(0xd365_1963_b683_94e5, &[car[0], car[1], from[0], from[1]]));
        Some((vector(from), heading, at, side.abs() < 0.9 && ahead.abs() < 1.9 && up.abs() < 1.1))
    }
    /// The first wall from a place in a direction, up to `far` metres, and which way it faces. Buildings and the ground only.
    pub fn wall(&self, car: [u64; 2], from: [f32; 3], way: [f32; 3], far: f32) -> Option<([f32; 3], [f32; 3])> {
        #[repr(C, align(16))]
        #[derive(Default)]
        struct Out {
            hit: [u64; 4],
            at: [f32; 8],
            faces: [f32; 8],
            what: [u64; 4],
        }
        let (a, b) = (cells(from), cells([0, 1, 2].map(|i| from[i] + far * way[i])));
        let test = self.call::<1>(0x5ce1_aa79_c886_f927, &[a[0], a[1], b[0], b[1], 1, car[0], car[1], 7])[0] as u32;
        if test == 0 {
            return None;
        }
        let mut o = Out::default();
        let to = [(&raw mut o.hit) as u64, (&raw mut o.at) as u64, (&raw mut o.faces) as u64, (&raw mut o.what) as u64];
        self.call::<1>(0xaef7_04e2_1217_5383, &[u64::from(test), to[0], to[1], to[2], to[3], 0]);
        (o.hit[0] & 0xff != 0).then_some(([o.at[0], o.at[1], o.at[2]], [o.faces[0], o.faces[1], o.faces[2]]))
    }
    /// The part fitted under "Exhaust Flames", 0 none.
    pub fn flame_part(&self, car: [u64; 2]) -> u32 {
        let part = self.call::<1>(0x5f92_5840_40af_fa8b, &[car[0], car[1], FLAME_SLOT])[0] as u32;
        if u64::from(part) == FLAME_SLOT || part == u32::MAX { 0 } else { part }
    }
    /// `turn`: 90 makes what would rise point backwards.
    #[cfg(feature = "lab")]
    #[allow(clippy::too_many_arguments)]
    pub fn start(&self, effect: u32, car: [u64; 2], at: [f32; 3], back: f32, scale: f32, turn: f32, tint: Option<[u8; 3]>) -> Option<u32> {
        let (at, turn) = (cells([at[0], at[1] - back, at[2]]), cells([turn, 0.0, 0.0]));
        self.call::<1>(0x3dcb_22ed_5ef2_4f80, &[CORE]);
        let args = [u64::from(effect), car[0], car[1], at[0], at[1], turn[0], turn[1], u64::from(scale.to_bits()), 0, 0, 0, 0, 0];
        let id = self.call::<1>(0x5841_bd56_08dd_ae5f, &args)[0] as u32;
        if id as i32 <= 0 {
            return None;
        }
        if let Some(rgb) = tint {
            let [r, g, b] = rgb.map(|c| u64::from((f32::from(c) / 255.0).to_bits()));
            self.call::<1>(0x9e39_ef33_dc67_8603, &[u64::from(id), r, g, b, 0]);
        }
        Some(id)
    }
    #[cfg(feature = "lab")]
    #[allow(clippy::too_many_arguments)]
    pub fn once(&self, effect: u32, car: [u64; 2], at: [f32; 3], back: f32, scale: f32, turn: f32, tint: Option<[u8; 3]>) {
        let (at, turn) = (cells([at[0], at[1] - back, at[2]]), cells([turn, 0.0, 0.0]));
        self.call::<1>(0x3dcb_22ed_5ef2_4f80, &[CORE]);
        if let Some(rgb) = tint {
            self.call::<1>(0x9a88_5ca4_9f47_a412, &rgb.map(|c| u64::from((f32::from(c) / 255.0).to_bits())));
        }
        self.call::<1>(0xeccb_f9de_a319_8df7, &[u64::from(effect), car[0], car[1], at[0], at[1], turn[0], turn[1], u64::from(scale.to_bits()), 0, 0, 0, 0, 0]);
    }
    #[cfg(feature = "lab")]
    pub fn burns(&self, id: u32) -> bool {
        self.yes(0x9e17_70d5_622a_500a, &[u64::from(id)])
    }
    #[cfg(feature = "lab")]
    pub fn evolve(&self, id: u32, alpha: Option<f32>, evo: &[(u32, f32)]) {
        let bits = |v: f32| u64::from(v.to_bits());
        if let Some(alpha) = alpha {
            self.call::<1>(0xdcb0_8fab_7787_9189, &[u64::from(id), bits(alpha)]);
        }
        for &(name, value) in evo {
            self.call::<1>(0x4f05_327f_c98b_0c76, &[u64::from(id), u64::from(name), bits(value), 0]);
        }
    }
    /// How strong the next flame is, 0 to 1. Only that one.
    pub fn faint(&self, alpha: f32) {
        self.call::<1>(0x3dcb_22ed_5ef2_4f80, &[CORE]);
        self.call::<1>(0x58fd_9315_175c_a6c7, &[u64::from(alpha.to_bits())]);
    }
    /// Moves one that burns, seen from the car.
    #[cfg(feature = "lab")]
    pub fn carry(&self, id: u32, at: [f32; 3], back: f32, turn: f32, scale: f32, alpha: f32) {
        let (at, turn) = (cells([at[0], at[1] - back, at[2]]), cells([turn, 0.0, 0.0]));
        self.call::<1>(0x36b0_17c4_2c5b_56a0, &[u64::from(id), at[0], at[1], turn[0], turn[1]]);
        self.torch_size(id, scale);
        self.call::<1>(0xdcb0_8fab_7787_9189, &[u64::from(id), u64::from(alpha.to_bits())]);
    }
    /// Gone with all that is in the air.
    #[cfg(feature = "lab")]
    pub fn remove(&self, id: u32) {
        self.douse(id);
        self.call::<1>(0x8636_76d6_ba6a_670a, &[u64::from(id), 0]);
    }
    /// How big it burns from now on.
    #[cfg(feature = "lab")]
    pub fn torch_size(&self, id: u32, scale: f32) {
        self.call::<1>(0x672f_6c48_e561_e3f2, &[u64::from(id), u64::from(scale.to_bits())]);
    }
    /// No more fire comes out; what is in the air burns away.
    #[cfg(feature = "lab")]
    pub fn douse(&self, id: u32) {
        if self.yes(0x9e17_70d5_622a_500a, &[u64::from(id)]) {
            self.call::<1>(0xf774_ecc4_dd68_f0c5, &[u64::from(id), 0]);
        }
    }
    /// `small`: the short flash of a quick gear change, as Kerosene can have it with its Native Lift. That one can't be
    /// coloured: with a `tint` it's a small one of the title's flame for colours. As made they shoot straight back.
    pub fn flame(&self, car: [u64; 2], pipe: Pipe, scale: f32, small: bool, tint: Option<[u8; 3]>) {
        const FIRE: u64 = joaat("veh_exhaust_backfire") as u64;
        const FLASH: u64 = joaat("veh_exhaust_quickshift") as u64;
        const TINTED: u64 = joaat("veh_exhaust_backfire_tint") as u64;
        let (at, turn) = (cells(pipe.at), cells([pipe.down, 0.0, pipe.aside]));
        let (effect, scale) = match (tint, small) {
            (Some(_), true) => (TINTED, SMALL * scale),
            (Some(_), false) => (TINTED, scale),
            (None, true) => (FLASH, scale),
            (None, false) => (FIRE, scale),
        };
        self.call::<1>(0x3dcb_22ed_5ef2_4f80, &[CORE]);
        if let Some(rgb) = tint {
            // For the next effect only.
            self.call::<1>(0x9a88_5ca4_9f47_a412, &rgb.map(|c| u64::from((f32::from(c) / 255.0).to_bits())));
        }
        self.call::<1>(0xeccb_f9de_a319_8df7, &[effect, car[0], car[1], at[0], at[1], turn[0], turn[1], u64::from(scale.to_bits()), 0, 0, 0, 0, 0]);
    }
}

pub fn layer(kind: Kind, sharp: bool) -> Layer {
    if kind == Kind::Crackle && sharp { Layer::Sharp } else { Layer::Both }
}

/// Whether the host has Kerosene switched on, from its list of mods.
pub fn has_kerosene(state: &str) -> bool {
    state.lines().filter_map(|l| l.split_once('=')).any(|l| l.0.trim().eq_ignore_ascii_case("kerosene") && l.1.trim() == "true")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_vectors() {
        assert_eq!(joaat("turbo"), 0x63cb_9f3e);
        assert_eq!((joaat("veh_exhaust_backfire"), joaat("veh_exhaust_backfire_tint")), (0x2ef7_0754, 0x7fd4_59ea), "both in the title's list");
        assert_eq!((tint(0x7da6_ac13), tint(0), tint(0x7546_30e6)), (Some(("hot pink", [255, 0, 255])), None, None));
        assert_eq!(joaat("Exhaust"), EXHAUSTS[0]);
        assert_eq!(joaat("exhaust_16"), EXHAUSTS[15]);
        assert_eq!(vector(cells([1.5, -2.0, 0.25])), [1.5, -2.0, 0.25]);
        assert_eq!(voice_id(0x121919), 0x001f_ffff_0012_1919);
    }

    extern "win64" fn made(id: u64, a: usize, b: usize, c: usize, d: usize) -> usize {
        assert_eq!((a, b, c, d), (1, 2, 3, 4));
        id as u32 as usize
    }

    /// The title's function as far as it matters: what it saw comes back as torque.
    extern "win64" fn burn(_: usize, step: usize, seconds: f32) {
        // SAFETY: the test's own values.
        unsafe { ((step + 12) as *mut f32).write(get::<f32>(step, 0) * 100.0 + seconds) };
    }

    #[test]
    fn only_the_bouncing_engine_loses_its_fuel() {
        FUEL_ORIGINAL.store(burn as Fuel as usize, Ordering::Release);
        let torque = |engine: usize, revs: f32| {
            let mut step = [1.0f32, revs, 0.0, 0.0, 0.0, 0.0];
            fuel(engine, step.as_mut_ptr() as usize, 0.005);
            assert_eq!(step[1], revs);
            step[3]
        };
        let want = Some(Reading::want(6930.0, 60));
        let (over, under) = (6950.0 / RPM, 6900.0 / RPM);
        assert_eq!(torque(0x1000, over), 100.005, "nothing asked for");
        assert_eq!(bounce(0x1000, want), [None; 2]);
        assert_eq!((torque(0x1000, under), torque(0x2000, over)), (100.005, 100.005), "below it; another car");
        assert_eq!((torque(0x1000, over), torque(0x1000, under)), (0.005, 0.005));
        assert_eq!(bounce(0x1000, want), [Some(10), None]);
        bounce(0x1000, None);
        assert_eq!(torque(0x1000, over), 100.005);
    }

    extern "win64" fn hum(part: usize) {
        // SAFETY: the test's own values.
        unsafe { ((part + PART_LEVEL) as *mut f32).write(0.4) };
    }

    #[test]
    fn the_launch_spools_up_one_part_and_gives_it_back() {
        WHINE_ORIGINAL.store(hum as Whine as usize, Ordering::Release);
        let clock = Box::new(10_000u32);
        TIME.store(std::ptr::from_ref(&*clock) as usize, Ordering::Release);
        let mut parts = [[0u32; 0x60]; 2];
        let at = [0, 1].map(|i: usize| parts[i].as_mut_ptr() as usize);
        let run = |i: usize| {
            whine(at[i]);
            // SAFETY: inside `parts`.
            unsafe { (get::<f32>(at[i], PART_LEVEL), get::<f32>(at[i], PART_SMOOTH)) }
        };
        let want = |level: f32, said: u32| {
            LEVEL.store(level.to_bits(), Ordering::Relaxed);
            SAID.store(said, Ordering::Relaxed);
            SPOOLING.store(at[0], Ordering::Release);
        };
        assert_eq!(run(0), (0.4, 0.0), "nothing asked for");
        want(0.9, 9_990);
        assert_eq!((run(0), run(1)), ((0.9, 0.0), (0.4, 0.0)), "only the one");
        want(0.2, 9_990);
        assert_eq!(run(0).0, 0.4, "never less than by itself");
        want(-0.9, 9_990);
        assert_eq!(run(0), (0.9, 0.9), "the title goes on from there");
        assert_eq!(run(0), (0.4, 0.9), "it's the title's");
        want(0.8, 9_000);
        assert_eq!((run(0), run(0)), ((0.8, 0.8), (0.4, 0.8)), "the mod has gone quiet");
        TIME.store(0, Ordering::Release);
    }

    #[test]
    fn only_a_sound_of_the_titles_waits() {
        let mut sounds = vec![0u64; 4 * SOUND / 8];
        let mut places = vec![0u64; 6 * PLACE / 8];
        let (at, start) = (places.as_mut_ptr() as usize, sounds.as_mut_ptr() as usize);
        let pool = Box::new(at);
        // SAFETY: inside the two vectors.
        unsafe {
            ((at + 2 * PLACE + PLACE_START) as *mut usize).write(start);
            ((at + 2 * PLACE + PLACE_COUNT) as *mut u16).write(3);
            ((start + SOUND + SOUND_WAIT) as *mut u16).write(100);
            hold_back(start, 15);
            assert!(!WAITS.load(Ordering::Relaxed), "before the hook");
            SOUNDS.store(std::ptr::from_ref(&*pool) as usize, Ordering::Release);
            hold_back(start + 8, 15);
            hold_back(start + 3 * SOUND, 15);
            hold_back(0, 15);
            assert!(!WAITS.load(Ordering::Relaxed) && sounds.iter().filter(|s| **s != 0).count() == 1);
            hold_back(start + SOUND, 15);
            hold_back(start + 2 * SOUND, 20);
            SOUNDS.store(0, Ordering::Release);
            assert!(WAITS.load(Ordering::Relaxed));
            assert_eq!([0, 1, 2, 3].map(|i| get::<u16>(start, i * SOUND + SOUND_WAIT)), [0, 115, 20, 0]);
        }
        assert!(has_kerosene("[enabled]\nKerosene = true\n") && !has_kerosene("kerosene = false\nx = true"));
    }

    #[test]
    fn only_our_request_and_other_mods_pops_are_changed() {
        ORIGINAL.store(made as Voice as usize, Ordering::Release);
        let call = |sound: u32| voice(voice_id(sound), 1, 2, 3, 4);
        assert_eq!((call(0x121919), call(0x121a8c), call(5)), (0x121919, 0x121a8c, 5), "nothing asked");
        KNOWN.store(0b10, Ordering::Relaxed);
        LAYER.store(1, Ordering::Relaxed);
        ASKING.store(this_thread(), Ordering::Release);
        assert_eq!(call(0x121919), 0x121919, "a family that wasn't confirmed");
        assert_eq!(std::thread::spawn(|| voice(voice_id(0x121ad4), 1, 2, 3, 4)).join().unwrap(), 0x121ad4, "another thread");
        assert_eq!((call(0x121ad4), call(0x121ad4)), (0x121b37, 0x121ad4), "once");
        HUSH.store(this_thread(), Ordering::Release);
        assert_eq!((call(0x121a8c), call(0x121919), call(0x121a8d)), (0, 0x121919, 0x121a8d));
        assert_eq!(std::thread::spawn(|| voice(voice_id(0x121a8c), 1, 2, 3, 4)).join().unwrap(), 0x121a8c);
        assert_eq!(HUSHED.load(Ordering::Relaxed), 1);
        HUSH.store(0, Ordering::Release);
    }
}

#[cfg(test)]
mod gas_tests {
    use super::*;

    /// Memory laid out like the title's, in one block of 8 byte words.
    struct Fake(Vec<u64>);
    impl Fake {
        fn room(&mut self, bytes: usize) -> usize {
            let at = self.0.len();
            self.0.resize(at + bytes / 8, 0);
            self.0.as_ptr() as usize + 8 * at
        }
        fn put<T: Copy>(&self, at: usize, v: T) {
            assert!(at >= self.0.as_ptr() as usize && at + size_of::<T>() <= self.0.as_ptr() as usize + 8 * self.0.len());
            // SAFETY: inside the block.
            unsafe { (at as *mut T).write_unaligned(v) }
        }
        fn curve(&mut self, at: usize, name: u32, value: [f32; 3]) -> usize {
            let keys = self.room(32);
            self.put(at, keys);
            self.put(at + 8, 0x1_0001_u32);
            self.put(at + 0x20, [name; 2]);
            self.put(keys + 0x10, value);
            keys + 0x10
        }
        fn list(&mut self, at: usize, of: &[usize]) {
            let list = self.room(8 * of.len());
            self.put(at, list);
            self.put(at + 8, of.len() as u16);
            of.iter().enumerate().for_each(|(i, p)| self.put(list + 8 * i, *p));
        }
    }

    #[test]
    fn the_gas_flame_becomes_a_torch() {
        let mut m = Fake(Vec::with_capacity(4096));
        let rule = m.room(0x100);
        let mut layer = |glow: f32, pictures: bool| {
            let (event, emitter, particle) = (m.room(0x80), m.room(0x300), m.room(0x1a0));
            m.put(event + 0x50, [emitter, particle]);
            let made = m.curve(emitter + 0x50, PER_SECOND, [24.0, 24.0, 0.0]);
            m.curve(emitter + 0x90, PER_METRE, [1.0, 2.0, 0.0]);
            let lives = m.curve(emitter + 0xd0, LIVES, [0.4, 0.5, 0.0]);
            let flies = m.curve(emitter + 0x150, FLIES, [5.5, 6.0, 0.0]);
            let parts = [m.room(0x100), m.room(0x100), m.room(0x100), m.room(0x100)];
            m.curve(parts[0] + 0x10, GLOWS, [glow, glow, 0.0]);
            let along = m.curve(parts[1] + 0x10, GOES_ALONG, [0.4, 1.0, 0.0]);
            let up = m.curve(parts[2] + 0x10, RISES[0], [0.0, 0.0, 10.0]);
            let most = m.curve(parts[2] + 0x50, RISES[1], [0.0, 0.0, 12.0]);
            let shows = m.curve(parts[3] + 0x10, if pictures { FLICKERS } else { 1 }, [60.0, 60.0, 0.0]);
            m.list(particle + 0x188, &parts);
            (event, [made, lives, flies, along, up + 8, most + 8, shows], emitter)
        };
        let (fire, light, cone) = (layer(1.0, true), layer(2.0, false), layer(500.0, false));
        m.list(rule + 0x38, &[fire.0, light.0, cone.0]);
        // SAFETY: all of it is in the block.
        let now = |along, keep, speed| unsafe { fitted(rule, along, keep, speed) }.unwrap();
        let of = |new: &[(usize, u32)], at: [usize; 7]| {
            // SAFETY: as above.
            at.map(|at| new.iter().find(|n| n.0 == at).map_or(unsafe { get::<f32>(at, 0) }, |n| f32::from_bits(n.1)))
        };
        let own = [24.0, 0.4, 5.5, 0.95, 10.0, 12.0, 60.0];
        let usual = now(0.95, false, 1.0);
        assert_eq!((of(&usual, fire.1), of(&usual, light.1)), (own, own));
        assert_eq!(of(&usual, cone.1), [0.0, 0.4, 5.5, 0.95, 10.0, 12.0, 60.0], "none of the white cone");
        assert!([fire.2, light.2, cone.2].iter().all(|e| usual.contains(&(e + 0x98, 0x1_0000))), "no more with each metre");
        assert_eq!(of(&now(0.95, true, 1.0), cone.1), own);
        assert_eq!([0.0, 0.3, 0.7, 1.0].map(|along| of(&now(along, false, 1.0), fire.1)[3]), [0.4, 0.4, 0.7, 1.0], "never less than the title's own");
        for speed in [0.4, 0.5, 2.0] {
            let new = now(0.95, false, speed);
            let [made, lives, flies, _, up, _, shows] = of(&new, fire.1);
            let near = |a: f32, b: f32| (a / b - 1.0).abs() < 1e-4;
            // As far, as high, as many of them at once and as much of the pictures, in another time.
            assert!(near(flies * lives, 2.2) && near(up * lives * lives, 1.6) && near(made * lives, 9.6) && near(shows * lives, 24.0), "{speed}");
            assert!(near(flies, 5.5 * speed));
            assert_eq!(of(&new, light.1), own, "its light is as it was");
            let mut at: Vec<usize> = new.iter().map(|n| n.0).collect();
            at.sort_unstable();
            assert!(at.windows(2).all(|w| w[0] != w[1]), "nothing is changed twice");
        }
    }
}
