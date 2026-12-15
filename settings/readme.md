# ⚙️ otium-settings

Phone controls in one call, for phone sudo. It ships in the OTIUM ROM at `/system_ext/bin/otium-settings`, root-owned and read-only. Agents use it instead of raw `cmd`/`settings` lines: one argv, no shell.

## Common settings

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

## Everything else

```sh
otium-settings get <system|secure|global> <key>          # prints the value
otium-settings set <system|secure|global> <key> <value>  # prints the resulting readback
otium-settings delete <system|secure|global> <key>
otium-settings list <system|secure|global>               # prints all key=value lines
otium-settings cmd <args...>                             # any /system/bin/cmd service
```

- `set`/`delete` accept any setting key in the `system`, `secure` or `global` namespace. `set` returns the readback value, not the value requested.
- `cmd` passes its arguments verbatim to `/system/bin/cmd` (for example `otium-settings cmd statusbar expand-notifications`).
- The value for `set` is arbitrary text; it stays one argv element and is never interpreted by a shell.

Exit codes:
- `0`: done.
- `2`: refused. That covers a malformed command, an unknown alias, a value outside a fixed alias's range, or an invalid namespace/key. Nothing runs.
- `1`: a `cmd` step failed or its output could not be written.

Wi-Fi and Bluetooth switch asynchronously, so their state can lag the exit by a moment.

## Inputs

- There is no allowlist: this is a checked convenience over root `cmd`, not an access boundary. Phone sudo already runs root exec.
- Every step calls `/system/bin/cmd` with an argv array and an empty environment, with no shell.
- Setting namespaces are `system`, `secure` and `global` only. Keys are 1–128 ASCII letters, digits, `_`, `.` or `-`, and may not start with `-`.
- Command lines are refused if the shape is wrong; nothing is interpolated or split.

To add a common alias, add a row to `src/plan/mod.rs` with tests in `src/plan/tests.rs`.

## Build

- CI runs `cargo test`, clippy and fmt (std only, no crates).
- The ROM builds it from `Android.bp` as a `rust_binary`. The os repo pulls this repo from its GitHub mirror at a tag.
- To try it on an emulator: `cargo build --release --target x86_64-linux-android` with the NDK linker, `adb push` it, and run it as root.

