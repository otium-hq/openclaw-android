#!/usr/bin/env bash
# Builds OpenClaw's thirdParty release APK at the cfg.yml tag, signed with the OTIUM release key, into build/out/.
# Needs docker, OTIUM_RELEASE_KEYSTORE_B64 and OTIUM_RELEASE_KEYSTORE_PASSWORD. Used by CI and for local runs.
set -euo pipefail
cd "$(dirname "$0")"

cfg() { awk -v k="$1" -F': *' '$1 == k { print $2 }' cfg.yml; }
TAG=$(cfg openclawTag)
PNPM=$(cfg pnpmVersion)
CACHE="${OPENCLAW_BUILD_CACHE:-$HOME/.cache/openclaw-android}"
IMAGE="otium/openclaw-android-builder:$(sha256sum Dockerfile | cut -c1-12)"

docker image inspect "$IMAGE" > /dev/null 2>&1 || docker build -t "$IMAGE" .
rm -rf build && mkdir -p build/out "$CACHE"
git -c advice.detachedHead=false clone -q --depth 1 --branch "$TAG" https://github.com/openclaw/openclaw.git build/openclaw
COMMIT=$(git -C build/openclaw rev-parse HEAD)
# Reason: release builds need a fixed timestamp to be reproducible; the tagged commit's time is stable
STAMP=$(TZ=UTC git -C build/openclaw log -1 --format=%cd --date=format-local:%Y-%m-%dT%H:%M:%SZ)
echo "$OTIUM_RELEASE_KEYSTORE_B64" | base64 -d > build/release.jks
trap 'rm -f build/release.jks' EXIT
# Reason: passed by name below, so the password never shows on docker's command line
export ORG_GRADLE_PROJECT_OPENCLAW_ANDROID_STORE_PASSWORD="$OTIUM_RELEASE_KEYSTORE_PASSWORD"
export ORG_GRADLE_PROJECT_OPENCLAW_ANDROID_KEY_PASSWORD="$OTIUM_RELEASE_KEYSTORE_PASSWORD"

docker run --rm -u "$(id -u):$(id -g)" \
	-v "$PWD/build:/work" -v "$CACHE:/cache" \
	-e HOME=/cache/home -e GRADLE_USER_HOME=/cache/gradle -e npm_config_store_dir=/cache/pnpm-store \
	-e ORG_GRADLE_PROJECT_OPENCLAW_ANDROID_STORE_FILE=/work/release.jks \
	-e ORG_GRADLE_PROJECT_OPENCLAW_ANDROID_KEY_ALIAS=otium-release \
	-e ORG_GRADLE_PROJECT_OPENCLAW_ANDROID_STORE_PASSWORD -e ORG_GRADLE_PROJECT_OPENCLAW_ANDROID_KEY_PASSWORD \
	-w /work/openclaw "$IMAGE" bash -euc "
		getent ahosts api.nuget.org | head -4
		curl -4 -sS -o /dev/null -I -w 'v4 %{http_code}\\n' https://api.nuget.org/v3-flatcontainer/libsodium/index.json || true
		curl -6 -sS -o /dev/null -I -w 'v6 %{http_code}\\n' https://api.nuget.org/v3-flatcontainer/libsodium/index.json || true
		curl -sS -o /dev/null -I -w 'default %{http_code} %{remote_ip}\\n' https://repo.maven.apache.org/maven2/ || true
		printf 'public class N { public static void main(String[] a) throws Exception { for (var x : java.net.InetAddress.getAllByName(\"api.nuget.org\")) System.out.println(x); var c = (java.net.HttpURLConnection) new java.net.URL(\"https://api.nuget.org/v3-flatcontainer/libsodium/index.json\").openConnection(); System.out.println(\"java \" + c.getResponseCode()); } }' > /tmp/N.java && java /tmp/N.java || true
		exit 1
		# Reason: gradle's asset tasks call pnpm from PATH, so the pinned pnpm is installed, not run through npx
		npm install -g -s --prefix /cache/pnpm-$PNPM pnpm@$PNPM
		export PATH=/cache/pnpm-$PNPM/bin:\$PATH
		pnpm install --frozen-lockfile
		cd apps/android
		./gradlew --console=plain :app:assembleThirdPartyRelease -PopenclawBuildCommit=$COMMIT -PopenclawBuildTimestamp=$STAMP
		apk=\$(ls app/build/outputs/apk/thirdParty/release/openclaw-*-thirdParty-release.apk)
		\$ANDROID_HOME/build-tools/37.0.0/apksigner verify \$apk
		cp \$apk /work/out/ai.openclaw.app.apk
		\$ANDROID_HOME/build-tools/37.0.0/aapt2 dump badging \$apk | grep -oP \"versionCode='\\K[0-9]+\" > /work/out/versionCode
	"
echo "built ai.openclaw.app $TAG versionCode $(cat build/out/versionCode)"
