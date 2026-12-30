fn tick_gamma(game: &mut Game<'_>) {
    let settings_gamma = game.__horizon_mixins_omega_settings().gamma;
    if let Some(renderer) = game.__horizon_mixins_omega_renderer().as_mut()
        && let Some(gamma) = mod_omega::gamma::tick_target(settings_gamma, renderer.gamma)
    {
        renderer.gamma = gamma;
    }
}
