//! Player > Money (ONLINE/RISKY): story money through the game's own inventory reward, after oakboat/gta6master's
//! `src/player_progress.cpp:96-213, 214-268` (MIT). The way and every offset are theirs; the code is GHST's.
//!
//! Off by default: the row is dimmed unless `money = yes` is under `[risky]` in `ghst-trainer.ini`. It calls the
//! executable's functions at fixed offsets, which are right for 1.0.2.1 only, so it is also dimmed unless:
//! - the executable's timestamp is 1.0.2.1's (`0x6AF783D4`);
//! - each of the three functions starts an entry of the executable's unwind table (`.pdata`), which stands in for
//!   a check of their first bytes (GHST has no copy of them to compare);
//! - the request's table pointer lies in a data section and the "invalid transaction" value in a readable one;
//! - GET_PLAYER_PED is in the native table.
//!
//! gta6master wraps each call in SEH; Rust cannot, so a wrong offset on a build that passed these checks would
//! crash the game. Money is added in batches of at most $100,000, each read back from the balance before the next,
//! and given up after 10 s without the balance moving. Every step goes to `ghst-trainer.log`.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use leonida_menu::knobs;
use leonida_menu::model::Value;
use leonida_menu::tree::MONEY_AMOUNTS;
use leonida_sites::natives::functions_of;
use leonida_sites::pe::{ImageInfo, SectionInfo};

use super::Game;
use super::nat::N;
use crate::log::line as log;

/// 1.0.2.1's executable ([`leonida_sites::engine::VIPER_TIMESTAMP`]).
pub const BUILD: u32 = 0x6AF7_83D4;
/// gta6master `player_progress.cpp:96-99`: the player's inventory.
const INVENTORY: u32 = 0x02ED_E700;
/// `:100-106`: an inventory's balance of (item, currency).
const BALANCE: u32 = 0x00B1_EF00;
const CASH_ITEM: u32 = 0x7C40_7083;
const CASH_CURRENCY: u32 = 0x96F2_DE61;
/// `:124-136`: the reward grant, its request's table, and the transaction id it gives when it fails.
const GRANT: u32 = 0x01BD_FAB0;
const REQUEST_VTABLE: u32 = 0x0670_ED20;
const INVALID_TRANSACTION: u32 = 0x0AB3_CD80;
const REQUEST_TYPE: u32 = 0xBC94_03C8;
const REQUEST_REASON: u32 = 0xE945_8527;
const CASH_REWARD: u32 = 0x64C3_5A35;
/// `:143`, `:265`: one batch at most, and how long its balance may take.
pub const BATCH: i64 = 100_000;
const WAIT: Duration = Duration::from_secs(10);

const SCN_MEM_EXECUTE: u32 = 0x2000_0000;
const SCN_MEM_READ: u32 = 0x4000_0000;

static GATE: OnceLock<Result<(), String>> = OnceLock::new();
static AMOUNT: AtomicUsize = AtomicUsize::new(0);
static BUSY: AtomicBool = AtomicBool::new(false);

#[repr(C)]
struct CashReward {
    hash: u32,
    amount: f32,
    flags: u32,
}

#[repr(C)]
struct RewardRequest {
    vtable: usize,
    context: u64,
    kind: u32,
    flags: u32,
    reason: u32,
    reserved: u32,
    capacity: u32,
    count: u32,
    rewards: *const CashReward,
    extra_capacity: u32,
    extra_count: u32,
    extra: usize,
}
const _: () = assert!(
    size_of::<RewardRequest>() == 0x40 && std::mem::offset_of!(RewardRequest, rewards) == 0x28
);
const _: () = assert!(size_of::<CashReward>() == 12);

struct Cash {
    ped: [u64; 2],
    owner: usize,
    remaining: i64,
    expected: i64,
    at: Instant,
    total: i64,
}
static CASH: Mutex<Option<Cash>> = Mutex::new(None);

/// The amounts of each batch for `total`.
pub fn batches(total: i64) -> Vec<i64> {
    let mut left = total.max(0);
    let mut out = Vec::new();
    while left > 0 {
        let b = left.min(BATCH);
        out.push(b);
        left -= b;
    }
    out
}

/// Whether the offsets fit this executable (see the module's list).
pub fn gate(
    timestamp: u32,
    functions: &[(u32, u32)],
    sections: &[SectionInfo],
) -> Result<(), String> {
    if timestamp != BUILD {
        return Err(format!(
            "this executable's timestamp is {timestamp:#010x}, not 1.0.2.1's {BUILD:#010x}: the offsets are for 1.0.2.1 only"
        ));
    }
    for (name, rva) in [
        ("inventory", INVENTORY),
        ("balance", BALANCE),
        ("grant", GRANT),
    ] {
        if functions.binary_search_by_key(&rva, |f| f.0).is_err() {
            return Err(format!(
                "the {name} function at +{rva:#x} does not start a function of this executable"
            ));
        }
    }
    let section = |rva: u32| {
        sections
            .iter()
            .find(|s| (s.rva..s.rva.saturating_add(s.virtual_size)).contains(&rva))
    };
    match section(REQUEST_VTABLE) {
        Some(s) if s.characteristics & SCN_MEM_EXECUTE == 0 => {}
        _ => {
            return Err(format!(
                "the request's table at +{REQUEST_VTABLE:#x} is not in a data section"
            ));
        }
    }
    match section(INVALID_TRANSACTION) {
        Some(s) if s.characteristics & SCN_MEM_READ != 0 => Ok(()),
        _ => Err(format!(
            "the transaction value at +{INVALID_TRANSACTION:#x} is not in a readable section"
        )),
    }
}

/// Checks the executable once, at start ([`super::look`]).
///
/// # Safety
/// `base` is the mapped image `info` was read from.
pub unsafe fn check(base: usize, info: &ImageInfo) {
    let functions = info
        .sections
        .iter()
        .find(|s| {
            s.name == ".pdata" && s.rva as u64 + s.virtual_size as u64 <= info.size_of_image as u64
        })
        // SAFETY: a section of the mapped image (the caller's contract), inside its size.
        .map(|s| {
            functions_of(unsafe {
                std::slice::from_raw_parts(
                    (base + s.rva as usize) as *const u8,
                    s.virtual_size as usize,
                )
            })
        })
        .unwrap_or_default();
    let _ = GATE.set(gate(info.timestamp, &functions, &info.sections));
}

pub fn ours(id: &str) -> bool {
    id == "money.amount" || id == "money.give"
}

pub fn missing(game: &Game) -> Result<(), String> {
    if !super::viper::config().money {
        return Err("ONLINE/RISKY, off: put money = yes under [risky] in ghst-trainer.ini to allow it (story mode only; it changes your save).".into());
    }
    match GATE.get() {
        Some(Ok(())) => {}
        Some(Err(why)) => return Err(format!("Not in this executable: {why}.")),
        None => return Err("Not yet: the executable has not been checked.".into()),
    }
    if game.natives.find(N::GET_PLAYER_PED.hash).is_none() {
        return Err(
            "Not in this executable: the game's native GET_PLAYER_PED was not found.".into(),
        );
    }
    Ok(())
}

pub fn value(id: &str) -> Option<Value> {
    (id == "money.amount").then(|| Value::Index(AMOUNT.load(Ordering::Relaxed)))
}

/// The amount to add when `id` is Add money.
pub fn apply(id: &str, value: Value) -> Result<Option<u32>, String> {
    match (id, value) {
        ("money.amount", Value::Index(i)) => {
            AMOUNT.store(i.min(MONEY_AMOUNTS.len() - 1), Ordering::Relaxed);
            Ok(None)
        }
        ("money.give", _) => {
            if BUSY.load(Ordering::Relaxed) {
                return Err("Money is still being added; wait for it to finish.".into());
            }
            let (_, amount) =
                MONEY_AMOUNTS[AMOUNT.load(Ordering::Relaxed).min(MONEY_AMOUNTS.len() - 1)];
            Ok(Some(amount as u32))
        }
        _ => Ok(None),
    }
}

pub fn busy() -> bool {
    BUSY.load(Ordering::Relaxed)
}

impl Game {
    fn rva(&self, rva: u32) -> usize {
        self.base + rva as usize
    }

    /// # Safety
    /// On the title's thread; the gate passed.
    unsafe fn inventory(&self) -> usize {
        // SAFETY: the function gta6master calls at this offset of 1.0.2.1 (the gate checked the build), taking nothing.
        unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn() -> usize>(self.rva(INVENTORY))()
        }
    }

    /// # Safety
    /// As [`Game::inventory`]; `owner` is what it gave.
    unsafe fn balance(&self, owner: usize) -> Option<i64> {
        let f: unsafe extern "win64" fn(usize, u32, u32) -> i64 =
            // SAFETY: as above.
            unsafe { std::mem::transmute(self.rva(BALANCE)) };
        // SAFETY: as above, with gta6master's arguments.
        let b = unsafe { f(owner, CASH_ITEM, CASH_CURRENCY) };
        (b >= 0).then_some(b)
    }

    /// # Safety
    /// As [`Game::balance`].
    unsafe fn grant(&self, owner: usize, amount: i64) -> Result<u32, String> {
        let reward = CashReward {
            hash: CASH_REWARD,
            amount: amount as f32,
            flags: 0,
        };
        let request = RewardRequest {
            vtable: self.rva(REQUEST_VTABLE),
            context: 0,
            kind: REQUEST_TYPE,
            flags: 0,
            reason: REQUEST_REASON,
            reserved: 0,
            capacity: 1,
            count: 1,
            rewards: &reward,
            extra_capacity: 0,
            extra_count: 0,
            extra: 0,
        };
        let mut transaction = 0u32;
        let f: unsafe extern "win64" fn(usize, *mut u32, *const RewardRequest, u8) =
            // SAFETY: as above.
            unsafe { std::mem::transmute(self.rva(GRANT)) };
        // SAFETY: gta6master's call: the worker copies the request before it returns.
        unsafe { f(owner, &mut transaction, &request, 2) };
        let invalid = super::read_u32(self.rva(INVALID_TRANSACTION))
            .ok_or("the invalid-transaction value does not read")?;
        if transaction == invalid {
            return Err(format!(
                "the game refused the reward (transaction {transaction:#x})"
            ));
        }
        Ok(transaction)
    }

    /// # Safety
    /// On the title's thread.
    unsafe fn player_ped(&self) -> Result<[u64; 2], String> {
        // SAFETY: forwarded; GET_PLAYER_PED (player 0), as gta6master.
        let r = unsafe { self.call(N::GET_PLAYER_PED, &[0]) }?;
        if r[0] == 0 {
            Err("there is no player".into())
        } else {
            Ok([r[0], r[1]])
        }
    }

    /// One batch of `cash`, logged.
    ///
    /// # Safety
    /// As [`Game::balance`].
    unsafe fn submit(&self, cash: &mut Cash, frame: u64) -> Result<(), String> {
        // SAFETY: forwarded.
        let before = unsafe { self.balance(cash.owner) }.ok_or("the balance does not read")?;
        let amount = cash.remaining.min(BATCH);
        let expected = before
            .checked_add(amount)
            .ok_or("the balance would overflow")?;
        let transaction = unsafe { self.grant(cash.owner, amount) }?;
        cash.remaining -= amount;
        cash.expected = expected;
        cash.at = Instant::now();
        log(&format!(
            "update {frame}: money (ONLINE/RISKY): batch ${amount} sent as transaction {transaction:#x}; balance ${before}, waiting for ${expected}; ${} left after it",
            cash.remaining
        ));
        Ok(())
    }

    /// Player > Money: the first batch.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn start_money(&self, amount: u32, frame: u64) -> Result<String, String> {
        missing(self)?;
        if BUSY.swap(true, Ordering::Relaxed) {
            return Err("money is already being added".into());
        }
        // SAFETY: forwarded; the gate passed.
        let started = unsafe {
            (|| {
                let ped = self.player_ped()?;
                let owner = self.inventory();
                if owner < 0x10000 {
                    return Err("the player's inventory was not given".to_owned());
                }
                let mut cash = Cash {
                    ped,
                    owner,
                    remaining: i64::from(amount),
                    expected: 0,
                    at: Instant::now(),
                    total: i64::from(amount),
                };
                log(&format!(
                    "update {frame}: money (ONLINE/RISKY): ${amount} asked for in {} batches; inventory {owner:#x}",
                    batches(i64::from(amount)).len()
                ));
                self.submit(&mut cash, frame)?;
                *CASH.lock().unwrap_or_else(|e| e.into_inner()) = Some(cash);
                Ok(())
            })()
        };
        match started {
            Ok(()) => Ok(format!("money (ONLINE/RISKY): adding ${amount}")),
            Err(why) => {
                BUSY.store(false, Ordering::Relaxed);
                Err(format!("Money not added: {why}."))
            }
        }
    }

    /// Each update while money is being added: the balance read back, the next batch, or the end.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_money(&self, frame: u64) {
        let mut slot = CASH.lock().unwrap_or_else(|e| e.into_inner());
        let Some(cash) = slot.as_mut() else {
            BUSY.store(false, Ordering::Relaxed);
            return;
        };
        let end = |line: String, warn: bool| {
            log(&format!("update {frame}: money (ONLINE/RISKY): {line}"));
            knobs::notify(format!("Money: {line}"), warn);
            BUSY.store(false, Ordering::Relaxed);
        };
        // SAFETY: forwarded; the gate passed when it started.
        let same = unsafe { self.player_ped() }.is_ok_and(|p| p == cash.ped)
            && unsafe { self.inventory() } == cash.owner;
        if !same {
            end(
                format!(
                    "stopped: the player changed; ${} of ${} not added",
                    cash.remaining, cash.total
                ),
                true,
            );
            *slot = None;
            return;
        }
        let Some(balance) = (unsafe { self.balance(cash.owner) }) else {
            end("stopped: the balance does not read".into(), true);
            *slot = None;
            return;
        };
        if balance == cash.expected {
            if cash.remaining == 0 {
                end(format!("${} added; balance ${balance}", cash.total), false);
                *slot = None;
            } else if let Err(why) = unsafe { self.submit(cash, frame) } {
                end(
                    format!("stopped: {why}; ${} not added", cash.remaining),
                    true,
                );
                *slot = None;
            }
        } else if cash.at.elapsed() > WAIT {
            end(
                format!(
                    "not confirmed: the balance is ${balance}, ${} was expected; stopped",
                    cash.expected
                ),
                true,
            );
            *slot = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(name: &str, rva: u32, size: u32, characteristics: u32) -> SectionInfo {
        SectionInfo {
            name: name.into(),
            rva,
            virtual_size: size,
            file_offset: 0,
            file_size: 0,
            characteristics,
        }
    }

    #[test]
    fn money_goes_in_batches_of_at_most_100000() {
        assert_eq!(batches(10_000), vec![10_000]);
        assert_eq!(batches(250_000), vec![100_000, 100_000, 50_000]);
        assert_eq!(batches(10_000_000).len(), 100);
        assert!(batches(0).is_empty());
    }

    #[test]
    fn the_gate_wants_the_build_the_functions_and_the_sections() {
        let functions = vec![
            (BALANCE, BALANCE + 0x40),
            (GRANT, GRANT + 0x80),
            (INVENTORY, INVENTORY + 0x20),
        ];
        let mut functions = functions;
        functions.sort_unstable();
        let sections = vec![
            section(".text", 0x1000, 0x0600_0000, SCN_MEM_EXECUTE | SCN_MEM_READ),
            section(".rdata", 0x0660_0000, 0x0100_0000, SCN_MEM_READ),
            section(
                ".data",
                0x0A00_0000,
                0x0100_0000,
                SCN_MEM_READ | 0x8000_0000,
            ),
        ];
        assert_eq!(gate(BUILD, &functions, &sections), Ok(()));
        assert!(
            gate(BUILD + 1, &functions, &sections)
                .unwrap_err()
                .contains("1.0.2.1")
        );
        assert!(
            gate(BUILD, &functions[1..], &sections)
                .unwrap_err()
                .contains("function")
        );
        let code_only = vec![section(
            ".text",
            0x1000,
            0x0F00_0000,
            SCN_MEM_EXECUTE | SCN_MEM_READ,
        )];
        assert!(
            gate(BUILD, &functions, &code_only)
                .unwrap_err()
                .contains("data section")
        );
    }

    #[test]
    fn money_is_off_unless_the_ini_allows_it() {
        assert!(!leonida_menu::config::Config::default().money);
        assert!(ours("money.give") && ours("money.amount") && !ours("money.other"));
    }
}
