fn tick_gamma(game: &mut Game<'_>) {
    let settings_gamma = game.__horizon_mixins_omega_settings().gamma;
    if let Some(renderer) = game.__horizon_mixins_omega_renderer().as_mut() {
        // At maximum the lightmap goes uniform, ignoring torches and
        // lanterns. `hold_fullbright` ran just before this helper and
        // rewrote the flag from Horizon's own setting, so below maximum
        // and when off there is nothing to restore here.
        if mod_omega::gamma::uniform_wanted() {
            renderer.fullbright = true;
        }
        if let Some(gamma) = mod_omega::gamma::tick_target(settings_gamma, renderer.gamma) {
            renderer.gamma = gamma;
        }
    }
}
