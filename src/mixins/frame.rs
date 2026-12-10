// Runs at HEAD of ClientGame::finish_render_frame to capture internal telemetry
// and enforce BetterF3's debug overlay / chart state.
fn betterf3_frame_post(game: &mut crate::game::ClientGame<'_>) {
    crate::game::client_side::betterf3_bridge::on_frame_post(game);
}
