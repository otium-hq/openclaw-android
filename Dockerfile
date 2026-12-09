# Pinned build environment: node (OpenClaw's protocol and asset generators), JDK and the Android SDK.
FROM node:26-trixie@sha256:dbb2466ce9312874d6fb2e7424c0b85a11ba3da17d1c322d0760c78c47d031ff

RUN apt-get update \
	&& apt-get install -y --no-install-recommends openjdk-21-jdk-headless unzip \
	&& rm -rf /var/lib/apt/lists/*

ENV ANDROID_HOME=/opt/android-sdk
RUN curl -fsSL -o /tmp/tools.zip https://dl.google.com/android/repository/commandlinetools-linux-17093898_latest.zip \
	&& mkdir -p $ANDROID_HOME/cmdline-tools \
	&& unzip -q /tmp/tools.zip -d $ANDROID_HOME/cmdline-tools \
	&& mv $ANDROID_HOME/cmdline-tools/cmdline-tools $ANDROID_HOME/cmdline-tools/latest \
	&& rm /tmp/tools.zip \
	&& yes | $ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager --licenses > /dev/null \
	&& $ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager "platforms;android-37.0" "build-tools;37.0.0" > /dev/null \
	&& chmod -R a+rwX $ANDROID_HOME
