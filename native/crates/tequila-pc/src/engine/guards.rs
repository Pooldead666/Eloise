//! Faults of the engine's that are put right as they happen, by the handler of crashes (`larp_loader`): nothing of its code is changed for them.
//! Each is on unless its variable turns it off, as in Tequila (`apps/larp/src/run.rs`).

fn off(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v.trim() == "0")
}

pub(super) fn install(base: usize) {
    let build = crate::title::BUILD;
    // A mission's script that reads past what a parachute has.
    // (It takes one call of one mission, by its program, its place in it and its arguments.)
    if off("LARP_PARACHUTE_GUARD") {
        tracing::info!("the parachute mission's guard: off (LARP_PARACHUTE_GUARD=0)");
    } else {
        let on = larp_loader::enable_parachute_guard(build, base);
        tracing::info!("the parachute mission's guard: {}", if on { "on" } else { "not for this program" });
    }
    // A script that asks a field of no object. (A call on one: `larp_loader::answer_gone_objects`, from `start.rs`.)
    if off("LARP_SCRIPT_GUARD") {
        tracing::info!("a script's field of no object: left to crash (LARP_SCRIPT_GUARD=0)");
    } else {
        let on = larp_loader::enable_script_guard(build, base);
        tracing::info!("a script's field of no object: {}", if on { "reads as zero" } else { "left to crash, not for this program" });
    }
    // Its read of an entry of a list that is not there.
    if !off("LARP_SCRIPT_GUARD") {
        let on = larp_loader::enable_script_list_guard(build, base);
        tracing::info!("a script's entry of a missing list: {}", if on { "reads as zero" } else { "left to crash, not for this program" });
    }
    // A frame pool asked before it is set up, and the break after some slow frames.
    if off("LARP_TITLE_BREAKS") {
        tracing::info!("a frame pool asked too soon: left to stop the game (LARP_TITLE_BREAKS=0)");
    } else {
        let on = larp_loader::enable_title_breaks(build, base);
        tracing::info!("a frame pool asked too soon: {}", if on { "waited for" } else { "left to stop the game, not for this program" });
    }
    // A kind that no table of the title screen has.
    if off("LARP_KIND_LOOKUP_GUARD") {
        tracing::info!("the title screen's unknown kind: left to crash (LARP_KIND_LOOKUP_GUARD=0)");
    } else {
        let on = larp_loader::enable_kind_lookup_guard(build, base);
        tracing::info!("the title screen's unknown kind: {}", if on { "answered as none" } else { "left to crash, not for this program" });
    }
}
