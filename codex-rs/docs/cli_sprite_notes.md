# CLI Sprite Notes

## What changed

I added a small animated sprite to the TUI footer.

- Idle sprite: shown when Codex is not working.
- Running sprite: shown when Codex is working.
- The existing `Working...` status row was left in place.

So the sprite is additive. It does not replace the current status UI.

## Where the code lives

- `codex-rs/tui/src/cli_sprite.rs`
- `codex-rs/tui/src/bottom_pane/mod.rs`
- `codex-rs/tui/src/bottom_pane/chat_composer.rs`
- `codex-rs/tui/src/bottom_pane/footer.rs`

The same change was mirrored in:

- `codex-rs/tui_app_server/src/...`

## How it works

### 1. Sprite frames

`cli_sprite.rs` defines two frame sets:

- idle: `<o_o>`, `<-_->`, `<o_o>`, `<^_^>`
- running: `<o_o>>`, `<<o_o>`, `<o_o>>`, `<<o_o>`

It also defines the timing for each animation.

### 2. Mode switching

`BottomPane` decides whether the sprite should be:

- `Idle`
- `Running`

It switches to `Running` when:

- a task is running, or
- a transient status indicator is visible

Otherwise it switches back to `Idle`.

### 3. Rendering

`ChatComposer` asks `cli_sprite.rs` for the current frame during render, then passes that frame into the footer renderer.

The footer prepends the sprite to the left side of the footer line.

It also reserves width for the sprite first, so the sprite does not collide with the right-aligned context text.

## Rust basics for these changes

- `struct`: a type that stores data, similar to an object with fields.
- `enum`: a type with a fixed set of states. Here: `Idle` or `Running`.
- `impl`: where methods for a type live.
- `Option<T>`: a value that may exist or may be absent.
- `Instant` and `Duration`: Rust time types used for animation timing.
- `&mut self`: this method is allowed to modify the current value.

## Current behavior

- When idle, the footer shows the idle sprite.
- When running, the footer shows the running sprite.
- The top status row still shows detailed working state.

## Validation

Validation run:

- `cargo check -p codex-tui -p codex-tui-app-server`
- `just fmt`
- `cargo test -p codex-tui`
- `cargo test -p codex-tui-app-server`
- `just fix -p codex-tui`
- `just fix -p codex-tui-app-server`
