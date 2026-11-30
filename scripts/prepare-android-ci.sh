#!/bin/sh
# Replace the partial Android tree with the Tauri 2.13 project, then put the
# share-sheet sources back. `tauri android init` refuses to overwrite files
# that already exist, and the checked-in Gradle plugin does not build Rust.
set -eu
cd "$(dirname "$0")/.."

PKG_REL=app/src/main/java/com/audiojoiner/app
SAVE=$(mktemp -d)
mkdir -p "$SAVE"
for f in \
  AudioDurationProbe.kt \
  AudioJoinerPlugin.kt \
  MediaCodecDecoder.kt \
  PendingShareStore.kt \
  ShareFileCopier.kt \
  ShareMimeValidator.kt \
  ShareReceiveActivity.kt \
  MainActivity.kt
do
  cp "src-tauri/gen/android/$PKG_REL/$f" "$SAVE/$f"
done
cp src-tauri/gen/android/app/src/main/res/values/strings.xml "$SAVE/strings.xml"

rm -rf src-tauri/gen/android
npm run tauri -- android init --ci --skip-targets-install

mkdir -p "src-tauri/gen/android/$PKG_REL"
cp "$SAVE"/*.kt "src-tauri/gen/android/$PKG_REL/"

STRINGS=src-tauri/gen/android/app/src/main/res/values/strings.xml
if ! grep -q share_reject_generic "$STRINGS"; then
  # Keep the generated app_name / main_activity_title and add the share errors.
  awk '
    /<\/resources>/ && !done {
      while ((getline line < "'"$SAVE"'/strings.xml") > 0) {
        if (line ~ /share_reject_generic|share_decode_failed|share_copy_failed/) print line
      }
      done = 1
    }
    { print }
  ' "$STRINGS" > "$STRINGS.tmp"
  mv "$STRINGS.tmp" "$STRINGS"
fi

MANIFEST=src-tauri/gen/android/app/src/main/AndroidManifest.xml
if ! grep -q ShareReceiveActivity "$MANIFEST"; then
  python3 - "$MANIFEST" <<'PY'
import pathlib, sys
path = pathlib.Path(sys.argv[1])
text = path.read_text()
activity = """
        <activity
            android:name=".ShareReceiveActivity"
            android:exported="true"
            android:excludeFromRecents="true"
            android:launchMode="singleTask"
            android:taskAffinity=""
            android:theme="@android:style/Theme.Translucent.NoTitleBar">
            <intent-filter>
                <action android:name="android.intent.action.SEND" />
                <category android:name="android.intent.category.DEFAULT" />
                <data android:mimeType="audio/*" />
            </intent-filter>
            <intent-filter>
                <action android:name="android.intent.action.SEND" />
                <category android:name="android.intent.category.DEFAULT" />
                <data android:mimeType="application/octet-stream" />
            </intent-filter>
            <intent-filter>
                <action android:name="android.intent.action.SEND_MULTIPLE" />
                <category android:name="android.intent.category.DEFAULT" />
                <data android:mimeType="audio/*" />
            </intent-filter>
            <intent-filter>
                <action android:name="android.intent.action.SEND_MULTIPLE" />
                <category android:name="android.intent.category.DEFAULT" />
                <data android:mimeType="application/octet-stream" />
            </intent-filter>
        </activity>
"""
needle = "</application>"
if needle not in text:
    raise SystemExit("generated manifest has no </application>")
path.write_text(text.replace(needle, activity + "    " + needle, 1))
PY
fi

# Google's SDK repository has platform 36. Tauri 2.13's template still asks for 37.
find src-tauri/gen/android -type f \( -name '*.kts' -o -name '*.gradle' -o -name '*.properties' \) \
  -exec sed -i 's/compileSdk = 37/compileSdk = 36/g; s/targetSdk = 37/targetSdk = 36/g' {} +

rm -rf "$SAVE"
echo "Android project ready"
