# OpenClaw Android 🦞

![](https://img.shields.io/gitlab/pipeline-status/otium-hq/openclaw-android?branch=main&logo=gitlab)

## 📖 About

OTIUM's build of [OpenClaw](https://github.com/openclaw/openclaw)'s Android node app: the `thirdParty` flavor, which runs without Google Play services. It is signed with the OTIUM release key and published to OTIUM's F-Droid repo. See the [system](../otium/readme.md).

- The upstream release is pinned in `cfg.yml`. Bumping `openclawTag` (and `pnpmVersion` if upstream changed it) is how a new version ships.
- CI builds in the pinned image from `Dockerfile` (node, JDK 21, Android SDK), so the runner needs only docker. Publishing skips a versionCode that is already in the repo.
- OpenClaw's Wear OS companion needs Play services and doesn't work on microG.

## 🛠️ Build locally

```sh
OTIUM_RELEASE_KEYSTORE_B64=… OTIUM_RELEASE_KEYSTORE_PASSWORD=… ./build.sh   # → build/out/ai.openclaw.app.apk
```

Secret names are listed in `template-secrets.env`. The values are otium-hq group CI variables.

## 🔑 phone sudo

`node-sudo/otium-node-sudo` runs OpenClaw's canonical headless node host as root on OTIUM phones, as a second paired node, "phone sudo". The ROM installs it at `/system_ext/bin/otium-node-sudo`, and init runs it as the `otium_node_sudo` service. Exec runs on OpenClaw's shipped defaults: no approvals file, no allowlist and no review layer.

- It advertises only `system.run`, `system.run.prepare`, `system.which` and `system.execApprovals.get/set`.
- State lives in `/data/adb/otium/openclaw-node` (root only, 0700).
- Pairing: the owner's laptop hands a single-use join URL to setup (`configure` with `nodePairCode`). The service takes it from setup (uid 0 only, once) and connects. Later starts resume the saved pairing.
- `/system_ext/bin/otium-settings` gives the agent phone controls: fixed aliases for common toggles, plus `get`/`set`/`delete`/`list` for any Android setting and `cmd` for any Android `cmd` service, in `settings/` (see its readme).

Tests: `sh node-sudo/test/otium-node-sudo.test.sh`, and `cargo test` in `settings/`.
