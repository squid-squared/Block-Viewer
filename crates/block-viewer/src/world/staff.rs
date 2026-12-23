//! Block team marks on name plates (`ui/nameplate`), lists, chat and
//! profiles (`ui/staff.rs`). Matching is local to the viewer — nothing is
//! sent to the grid. Hardcoded seeds below are always on; extra names / IDs
//! come from `peers/block-staff.json` (fetched at runtime — see
//! `block_staff`) so GitHub or a Discord bot can grant marks without a
//! rebuild. Linden Lab employees keep the star mark via the "Linden" last
//! name rule.

use super::{World, block_staff};
use std::sync::atomic::{AtomicBool, Ordering};
use uuid::Uuid;

/// The agent is on a Second Life grid: the only grids whose "Linden" last
/// name is Linden Lab's. Set by the app (`set_second_life`); off until then.
static SECOND_LIFE: AtomicBool = AtomicBool::new(false);

/// The grid of the session is Second Life's, or not.
pub fn set_second_life(on: bool) {
    SECOND_LIFE.store(on, Ordering::Relaxed);
}

/// Extra agent UUIDs for Block developers (optional; usernames below are enough).
const TEAM_IDS: &[Uuid] = &[];

/// Block managers recognised by agent key (nameplate "Block Manager").
const MANAGER_IDS: &[Uuid] = &[];

/// Block testers recognised by agent key (nameplate "Block Tester").
const TESTER_IDS: &[Uuid] = &[
    // Fr3sh3r
    uuid::uuid!("4250c4e6-4819-4b0e-a20e-44a3509bc4c5"),
];

/// Whose staff a resident is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Block Viewer developer / team.
    Block,
    /// Block Viewer manager (community / ops).
    Manager,
    /// Block Viewer tester.
    Tester,
    /// A Linden Lab employee: the last name "Linden".
    Linden,
}

/// Whether `id` is a known Block team agent key.
pub fn is_staff(id: &Uuid) -> bool {
    !id.is_nil()
        && (TEAM_IDS.contains(id)
            || is_manager(id)
            || is_tester(id)
            || block_staff::listed(block_staff::Role::Staff, Some(id), "")
            || crate::demo::staff::is_staff(id))
}

/// Whether `id` is a known Block manager agent key.
pub fn is_manager(id: &Uuid) -> bool {
    !id.is_nil() && (MANAGER_IDS.contains(id) || block_staff::listed(block_staff::Role::Manager, Some(id), ""))
}

/// Whether `id` is a known Block tester agent key.
pub fn is_tester(id: &Uuid) -> bool {
    !id.is_nil() && (TESTER_IDS.contains(id) || block_staff::listed(block_staff::Role::Tester, Some(id), ""))
}

/// Normalize an SL username / legacy name for team checks:
/// `Heard Resident`, `heard.resident`, `heard` → `heard`.
pub fn normalize_username(raw: &str) -> String {
    let mut s = raw.trim().to_ascii_lowercase().replace(' ', ".");
    while s.ends_with('.') {
        s.pop();
    }
    if let Some(stripped) = s.strip_suffix(".resident") {
        s = stripped.to_string();
    }
    s
}

/// Block developers recognised by username (legacy or modern form).
const DEV_USERNAMES: &[&str] = &["heard"];

/// Block managers recognised by username.
const MANAGER_USERNAMES: &[&str] = &[];

/// Block testers recognised by username (seed; also in `peers/block-staff.json`).
const TESTER_USERNAMES: &[&str] = &["r1sk1kutta", "jr.alpha", "fr3sh3r"];

/// Whether `raw` is a known Block developer username.
pub fn is_block_dev_name(raw: &str) -> bool {
    let n = normalize_username(raw);
    DEV_USERNAMES.iter().any(|d| n == *d) || block_staff::listed(block_staff::Role::Staff, None, &n)
}

/// Whether `raw` is a known Block manager username.
pub fn is_block_manager_name(raw: &str) -> bool {
    let n = normalize_username(raw);
    MANAGER_USERNAMES.iter().any(|d| n == *d) || block_staff::listed(block_staff::Role::Manager, None, &n)
}

/// Whether `raw` is a known Block tester username.
pub fn is_block_tester_name(raw: &str) -> bool {
    let n = normalize_username(raw);
    TESTER_USERNAMES.iter().any(|d| n == *d) || block_staff::listed(block_staff::Role::Tester, None, &n)
}

/// Whether this avatar is Block team (by UUID and/or username).
pub fn is_block_team(world: &World, id: &Uuid) -> bool {
    if is_staff(id) {
        return true;
    }
    world.social.avatar_names.get(id).is_some_and(|n| {
        is_block_dev_name(&n.user_name())
            || is_block_dev_name(&n.legacy_first)
            || is_block_manager_name(&n.user_name())
            || is_block_manager_name(&n.legacy_first)
            || is_block_tester_name(&n.user_name())
            || is_block_tester_name(&n.legacy_first)
    })
}

/// The mark of `id`, if any.
pub fn mark(world: &World, id: &Uuid) -> Option<Mark> {
    if is_manager(id)
        || world
            .social
            .avatar_names
            .get(id)
            .is_some_and(|n| is_block_manager_name(&n.user_name()) || is_block_manager_name(&n.legacy_first))
    {
        return Some(Mark::Manager);
    }
    if is_tester(id)
        || world
            .social
            .avatar_names
            .get(id)
            .is_some_and(|n| is_block_tester_name(&n.user_name()) || is_block_tester_name(&n.legacy_first))
    {
        return Some(Mark::Tester);
    }
    if is_block_team(world, id) {
        return Some(Mark::Block);
    }
    let names = &world.social.avatar_names;
    let linden = SECOND_LIFE.load(Ordering::Relaxed)
        && names
            .get(id)
            .is_some_and(|n| super::mutes::is_linden(&n.user_name_for_display(&names.options)));
    (linden || crate::demo::staff::is_linden(id)).then_some(Mark::Linden)
}

/// The mark of a resident whose legacy name is already known (name plates).
pub fn mark_named(id: &Uuid, legacy: &str) -> Option<Mark> {
    if is_manager(id) || is_block_manager_name(legacy) {
        Some(Mark::Manager)
    } else if is_tester(id) || is_block_tester_name(legacy) {
        Some(Mark::Tester)
    } else if (is_staff(id) && !is_manager(id) && !is_tester(id)) || is_block_dev_name(legacy) {
        Some(Mark::Block)
    } else if super::mutes::is_linden(legacy) || crate::demo::staff::is_linden(id) {
        Some(Mark::Linden)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heard_is_block_dev() {
        for name in ["heard", "Heard", "heard.resident", "Heard Resident", "HEARD.RESIDENT"] {
            assert!(is_block_dev_name(name), "{name}");
            assert_eq!(mark_named(&Uuid::from_u128(1), name), Some(Mark::Block));
        }
        assert!(!is_block_dev_name("hearing"));
        assert!(!is_block_dev_name("heardish"));
        assert_eq!(mark_named(&Uuid::from_u128(1), "Nova Example"), None);
    }

    #[test]
    fn fr3sh3r_is_block_tester() {
        let id = uuid::uuid!("4250c4e6-4819-4b0e-a20e-44a3509bc4c5");
        assert!(is_tester(&id));
        assert!(!is_manager(&id));
        assert_eq!(mark_named(&id, "Someone Else"), Some(Mark::Tester));
        for name in ["fr3sh3r", "Fr3sh3r", "fr3sh3r.resident", "Fr3sh3r Resident"] {
            assert!(is_block_tester_name(name), "{name}");
            assert!(!is_block_manager_name(name), "{name}");
            assert_eq!(mark_named(&Uuid::from_u128(9), name), Some(Mark::Tester));
        }
    }

    #[test]
    fn r1sk1kutta_is_block_tester() {
        for name in ["r1sk1kutta", "R1sk1kutta", "r1sk1kutta.resident", "R1sk1kutta Resident"] {
            assert!(is_block_tester_name(name), "{name}");
            assert_eq!(mark_named(&Uuid::from_u128(3), name), Some(Mark::Tester));
        }
        assert!(!is_block_tester_name("r1sk1kuttaX"));
    }

    #[test]
    fn jr_alpha_is_block_tester() {
        for name in ["jr.alpha", "Jr.Alpha", "jr.alpha.resident", "Jr Alpha", "JR.ALPHA"] {
            assert!(is_block_tester_name(name), "{name}");
            assert_eq!(mark_named(&Uuid::from_u128(4), name), Some(Mark::Tester));
        }
        assert!(!is_block_tester_name("jr.alphax"));
    }

    #[test]
    fn lindens_are_marked_by_their_last_name() {
        let id = Uuid::from_u128(7);
        assert_eq!(mark_named(&id, "Philip Linden"), Some(Mark::Linden));
        assert_eq!(mark_named(&id, "philip.linden"), Some(Mark::Linden));
        assert_eq!(mark_named(&id, "Lindenberg Resident"), None);
    }

    #[test]
    fn normalize_strips_resident() {
        assert_eq!(normalize_username("Heard Resident"), "heard");
        assert_eq!(normalize_username("heard.resident"), "heard");
    }
}
