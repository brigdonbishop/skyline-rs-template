use smash::app::lua_bind::*;
use smash::lib::lua_const::*;
use smash::lua2cpp::{L2CAgentBase, L2CFighterCommon};
use smashline::*;

unsafe extern "C" fn zelda_game_attack11(agent: &mut L2CAgentBase) {
    // Jab: keep frame-4 startup, pull end/cancel timing 3 frames earlier
}

unsafe extern "C" fn zelda_game_catch(agent: &mut L2CAgentBase) {
    // Standing Grab: shift grab hitbox startup from frame 10 to frame 7
}

unsafe extern "C" fn zelda_game_attackairf(agent: &mut L2CAgentBase) {
    // Forward Air: keep frame-6 startup, prioritize sweetspot hitbox IDs (0, 1)
}

unsafe extern "C" fn zelda_game_attackairb(agent: &mut L2CAgentBase) {
    // Back Air: keep frame-6 startup, prioritize sweetspot hitbox IDs (0, 1)
}

unsafe extern "C" fn zelda_game_specialn(agent: &mut L2CAgentBase) {
    // Nayru's Love: keep intangibility (4-13) and reflector (4-40), cut 6 frames of end lag
}

unsafe extern "C" fn zelda_status_specials_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    // Din's Fire: lower minimum detonation startup from 44 to 30 frames
    0.into()
}

unsafe extern "C" fn zelda_status_speciallw_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    // Phantom Slash: lower manual release lag from 39 to 24 frames
    0.into()
}

pub fn install() {
    Agent::new("zelda")
        .game_acmd("game_attack11", zelda_game_attack11, Priority::Default)
        .game_acmd("game_catch", zelda_game_catch, Priority::Default)
        .game_acmd("game_attackairf", zelda_game_attackairf, Priority::Default)
        .game_acmd("game_attackairb", zelda_game_attackairb, Priority::Default)
        .game_acmd("game_specialn", zelda_game_specialn, Priority::Default)
        .game_acmd("game_specialairn", zelda_game_specialn, Priority::Default)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, zelda_status_specials_main)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_LW, zelda_status_speciallw_main)
        .install();
}
