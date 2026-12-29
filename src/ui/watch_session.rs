//! Local, approximate watch-time for this app session. No persistence/network.
use gpui_kit::*;
use std::time::{Duration, Instant};

#[derive(Default)]
struct WatchSession {
    total: Duration,
    last: Option<Instant>,
    was_playing: bool,
}
impl Global for WatchSession {}

impl WatchSession {
    fn tick(&mut self, now: Instant, playing: bool) {
        if let Some(previous) = self.last {
            let elapsed = now.saturating_duration_since(previous);
            // Ignore sleep/suspend or long UI stalls; count wall time once even
            // if several tabs play. Both observations must be playing.
            if self.was_playing && playing && elapsed <= Duration::from_secs(6) {
                self.total += elapsed;
            }
        }
        self.last = Some(now);
        self.was_playing = playing;
    }
}

pub fn sample(cx: &mut App) {
    let enabled = !crate::incognito::active() && crate::store::settings_snapshot().history_enabled;
    let playing = enabled && crate::player::controller::tab_players(cx).iter().any(|tab| {
        let p = tab.read(cx);
        p.video.is_some() && p.playback_ready && !p.loading && !p.paused && !p.buffering && !p.eof
    });
    cx.default_global::<WatchSession>().tick(Instant::now(), playing);
}

pub fn label(cx: &App) -> String {
    let seconds = cx.try_global::<WatchSession>().map(|s| s.total.as_secs()).unwrap_or(0);
    format!("{:02}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn does_not_count_pause_or_large_time_gap() {
        let now = Instant::now();
        let mut s = WatchSession::default();
        s.tick(now, true);
        s.tick(now + Duration::from_secs(3), true);
        s.tick(now + Duration::from_secs(6), false);
        s.tick(now + Duration::from_secs(9), true);
        s.tick(now + Duration::from_secs(12), true);
        s.tick(now + Duration::from_secs(90), true);
        assert_eq!(s.total.as_secs(), 6);
    }
}
