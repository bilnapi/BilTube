//! Session-only sleep timer. A generation guard makes cancellation/replacement safe.
use gpui_kit::*;
use std::time::{Duration, Instant};

#[derive(Default)]
struct SleepTimer {
    generation: u64,
    deadline: Option<Instant>,
}
impl Global for SleepTimer {}

impl SleepTimer {
    fn replace(&mut self, minutes: u64, now: Instant) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.deadline = (minutes > 0).then(|| now + Duration::from_secs(minutes * 60));
        self.generation
    }
    fn expire(&mut self, generation: u64, now: Instant) -> bool {
        if self.generation != generation || !self.deadline.is_some_and(|d| now >= d) {
            return false;
        }
        self.deadline = None;
        true
    }
}

pub fn active(cx: &App) -> bool {
    cx.try_global::<SleepTimer>().is_some_and(|timer| timer.deadline.is_some())
}

pub fn status(cx: &App) -> String {
    let remaining = cx.try_global::<SleepTimer>().and_then(|timer| timer.deadline)
        .map(|deadline| deadline.saturating_duration_since(Instant::now()).as_secs().div_ceil(60));
    match remaining {
        Some(minutes) => crate::i18n::format("{0} min remaining", &[&minutes]),
        None => crate::i18n::t("Off").to_string(),
    }
}

/// Cancels on zero, otherwise replaces the current deadline. Pauses playback;
/// it does not close the app, shut down Windows or change persistent preferences.
pub fn set(minutes: u64, cx: &mut App) {
    if !matches!(minutes, 0 | 5 | 15 | 30 | 60 | 90 | 120) { return; }
    let generation = cx.default_global::<SleepTimer>().replace(minutes, Instant::now());
    if minutes == 0 {
        super::toast(cx, crate::i18n::t("Sleep timer cancelled").to_string());
        return;
    }
    super::toast(cx, crate::i18n::format("Sleep timer: {0} min", &[&minutes]));
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(minutes * 60)).await;
        let _ = cx.update(|cx| {
            if !cx.default_global::<SleepTimer>().expire(generation, Instant::now()) { return; }
            crate::player::preview::stop(cx);
            for player in crate::player::controller::tab_players(cx) {
                player.update(cx, |p, cx| {
                    if p.video.is_some() {
                        p.sleep_paused = true;
                        p.set_paused(true, cx);
                    }
                    cx.notify();
                });
            }
            super::toast(cx, crate::i18n::t("Sleep timer ended. Playback paused.").to_string());
        });
    }).detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacing_or_cancelling_a_timer_invalidates_old_expiry() {
        let start = Instant::now();
        let mut t = SleepTimer::default();
        let old = t.replace(5, start);
        let newer = t.replace(15, start);
        assert!(!t.expire(old, start + Duration::from_secs(300)));
        assert!(!t.expire(newer, start + Duration::from_secs(899)));
        assert!(t.expire(newer, start + Duration::from_secs(900)));
        assert!(!t.expire(newer, start + Duration::from_secs(901)));
        let last = t.replace(5, start);
        t.replace(0, start);
        assert!(!t.expire(last, start + Duration::from_secs(300)));
    }
}
