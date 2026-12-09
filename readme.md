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
