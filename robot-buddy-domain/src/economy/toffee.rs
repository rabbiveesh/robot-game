//! Toffees: the wedding's sweets. Every dance that lands on your partner,
//! the guests throw toffees and the kid catches one. Sparky LOVES toffee:
//! give him one and he gives you a Dum Dum for it, one for one.
//!
//! Only Sparky trades. Toffees are a reason to go and find your buddy, not a
//! second currency the shops need to know about.

/// Toffees the kid catches per dance landed.
pub const TOFFEES_PER_DANCE: u32 = 1;

/// Dum Dums Sparky gives back per toffee.
pub const DUM_DUMS_PER_TOFFEE: u32 = 1;

/// Who takes toffees: Sparky, and only Sparky.
pub fn takes_toffee(npc_id: &str) -> bool {
    npc_id == "sparky"
}

/// Give Sparky one toffee: `(toffees, dum_dums)` after, or `None` with no
/// toffee to give.
pub fn give_toffee(toffees: u32, dum_dums: u32) -> Option<(u32, u32)> {
    (toffees > 0).then(|| (toffees - 1, dum_dums.saturating_add(DUM_DUMS_PER_TOFFEE)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_toffee_for_sparky_is_a_dum_dum_for_you() {
        assert_eq!(give_toffee(3, 5), Some((2, 6)));
        assert_eq!(give_toffee(0, 5), None);
    }

    #[test]
    fn only_sparky_takes_toffee() {
        assert!(takes_toffee("sparky"));
        assert!(!takes_toffee("sock_bot"));
    }
}
