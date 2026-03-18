use std::time::Duration;
use std::time::Instant;

use unicode_width::UnicodeWidthStr;

use crate::tui::FrameRequester;

pub(crate) const FOOTER_GAP: &str = "  ";

const IDLE_FRAMES: [&str; 4] = ["<o_o>", "<-_->", "<o_o>", "<^_^>"];
const RUNNING_FRAMES: [&str; 4] = ["<o_o>>", "<<o_o>", "<o_o>>", "<<o_o>"];
const IDLE_TICK: Duration = Duration::from_millis(700);
const RUNNING_TICK: Duration = Duration::from_millis(160);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CliSpriteMode {
    #[default]
    Idle,
    Running,
}

pub(crate) fn current_frame(
    mode: CliSpriteMode,
    started_at: Instant,
    animations_enabled: bool,
) -> &'static str {
    let frames = match mode {
        CliSpriteMode::Idle => &IDLE_FRAMES,
        CliSpriteMode::Running => &RUNNING_FRAMES,
    };
    if !animations_enabled {
        return frames[0];
    }

    let tick_ms = tick_for_mode(mode).as_millis();
    if tick_ms == 0 {
        return frames[0];
    }

    let elapsed_ms = started_at.elapsed().as_millis();
    let idx = ((elapsed_ms / tick_ms) % frames.len() as u128) as usize;
    frames[idx]
}

pub(crate) fn footer_prefix_width(sprite_frame: Option<&str>) -> u16 {
    sprite_frame
        .map(|frame| UnicodeWidthStr::width(frame) + UnicodeWidthStr::width(FOOTER_GAP))
        .unwrap_or(0) as u16
}

pub(crate) fn schedule_next_frame(
    request_frame: &FrameRequester,
    mode: CliSpriteMode,
    started_at: Instant,
    animations_enabled: bool,
) {
    if !animations_enabled {
        return;
    }

    let tick_ms = tick_for_mode(mode).as_millis();
    if tick_ms == 0 {
        request_frame.schedule_frame();
        return;
    }

    let elapsed_ms = started_at.elapsed().as_millis();
    let rem_ms = elapsed_ms % tick_ms;
    let delay_ms = if rem_ms == 0 {
        tick_ms
    } else {
        tick_ms - rem_ms
    };
    if let Ok(delay_ms_u64) = u64::try_from(delay_ms) {
        request_frame.schedule_frame_in(Duration::from_millis(delay_ms_u64));
    } else {
        request_frame.schedule_frame();
    }
}

fn tick_for_mode(mode: CliSpriteMode) -> Duration {
    match mode {
        CliSpriteMode::Idle => IDLE_TICK,
        CliSpriteMode::Running => RUNNING_TICK,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn current_frame_uses_first_frame_when_animations_are_disabled() {
        assert_eq!(
            current_frame(
                CliSpriteMode::Idle,
                Instant::now() - Duration::from_secs(60),
                false,
            ),
            "<o_o>",
        );
        assert_eq!(
            current_frame(
                CliSpriteMode::Running,
                Instant::now() - Duration::from_secs(60),
                false,
            ),
            "<o_o>>",
        );
    }

    #[test]
    fn footer_prefix_width_includes_sprite_and_gap() {
        assert_eq!(footer_prefix_width(Some("<o_o>")), 7);
        assert_eq!(footer_prefix_width(Some("<o_o>>")), 8);
        assert_eq!(footer_prefix_width(None), 0);
    }
}
