# ⚙️ otium-settings

Zero-tap safe settings for phone sudo. It ships in the OTIUM ROM at `/system_ext/bin/otium-settings`, root-owned and read-only. Phone sudo's approvals allowlist names that exact path, so it runs without the reviewer or a confirmation tap.

```sh
otium-settings <name> <value>
```

| name | value | runs `/system/bin/cmd …` |
|---|---|---|
| `wifi` | `on` \| `off` | `wifi set-wifi-enabled enabled\|disabled` |
| `bluetooth` | `on` \| `off` | `bluetooth_manager enable\|disable` |
| `dnd` | `on` \| `off` | `notification set_dnd on\|off` |
| `airplane` | `on` \| `off` | `connectivity airplane-mode enable\|disable` |
| `brightness` | `0`–`255` | `settings put system screen_brightness_mode 0`, then `… screen_brightness <n>` |
| `screen_timeout` | seconds, `15`–`1800` | `settings put system screen_off_timeout <ms>` |
| `font_scale` | `0.85`–`2.0` (`d`, `d.d` or `d.dd`) | `settings put system font_scale <value>` |

Exit codes:
- `0`: done.
- `2`: refused. That covers an unknown name, a value out of range or in the wrong form, or anything other than exactly two arguments. Nothing runs.
- `1`: a `cmd` step failed.

Wi-Fi and Bluetooth switch asynchronously, so their state can lag the exit by a moment.

## The boundary

The allowlist matches the binary, so every argument it accepts runs with no taps. That makes this program the whole security boundary.
- It has a fixed table of names. Each value is checked against an exact form: plain ASCII digits, or `on`/`off`.
- It accepts no file paths and no extra arguments.
- It runs each step with `execve` on `/system/bin/cmd`, using an argv array and an empty environment, with no shell.
- Proxy, private DNS, adb, the lock screen and everything else stay behind review. They aren't in the table, and the real `settings`, `cmd` and `pm` aren't on the allowlist.

To add a setting, add a row to `src/plan/mod.rs` with tests in `src/plan/tests.rs`. Then tag the repo, so the ROM picks it up.

## Build

- CI runs `cargo test`, clippy and fmt (std only, no crates).
- The ROM builds it from `Android.bp` as a `rust_binary`. The os repo pulls this repo from its GitHub mirror at a tag.
- To try it on an emulator: `cargo build --release --target x86_64-linux-android` with the NDK linker, `adb push` it, and run it as root.
