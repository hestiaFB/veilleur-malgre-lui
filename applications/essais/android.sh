#!/bin/sh
# The application and its screen saver in the Android emulator:  sh android.sh the.apk folder-for-the-pictures
set -eu
apk="$1"; images="$2"; nom=io.github.hestiafb.veilleur
mkdir -p "$images"
photo() { adb exec-out screencap -p > "$images/android-$1.png"; }
fautes() { if adb logcat -d -s AndroidRuntime:E | grep -A8 "FATAL EXCEPTION" | grep -B2 -A8 "$nom"; then echo "L'application est tombée." >&2; exit 1; fi; }
adb wait-for-device
i=0; until [ "$(adb shell getprop sys.boot_completed | tr -d '\r')" = 1 ]; do i=$((i + 1)); [ $i -lt 150 ] || { echo "L'émulateur ne démarre pas." >&2; exit 1; }; sleep 2; done
adb shell settings put secure immersive_mode_confirmations confirmed
adb logcat -c
adb install "$apk"
adb shell am start -W -n "$nom/.Ile"
sleep 40; photo application; fautes
adb shell dumpsys activity activities | grep -m1 -E "ResumedActivity.*$nom"
adb shell input keyevent KEYCODE_HOME
adb shell settings put secure screensaver_components "$nom/.Veille"
adb shell settings put secure screensaver_enabled 1
adb shell cmd dreams start-dreaming || adb shell am start -n com.android.systemui/.Somnambulator
sleep 35; photo veille; fautes
adb shell dumpsys dreams | grep -m3 -i "$nom"
echo "Tout est bon."
