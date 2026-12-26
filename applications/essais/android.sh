#!/bin/sh
# The application and its screen saver in the Android emulator:  sh android.sh the.apk folder-for-the-pictures
set -eu
apk="$1"; images="$2"; nom=io.github.hestiafb.veilleur
mkdir -p "$images"
# Counts the colours of the picture, and the share of the paper colour of the settings, in thousandths.
photo() {
  adb exec-out screencap -p > "$images/android-$1.png"
  convert "$images/android-$1.png" -alpha off "$images/a.miff"
  couleurs=$(convert "$images/a.miff" -format %k info:)
  papier=$(convert "$images/a.miff" -fill black +opaque '#FFFDF6' -fill white -opaque '#FFFDF6' -colorspace gray -format '%[fx:int(1000*mean)]' info:)
  rm "$images/a.miff"; echo "$1 : $couleurs couleurs, papier $papier millièmes"
}
fautes() { if adb logcat -d -s AndroidRuntime:E | grep -A8 "FATAL EXCEPTION" | grep -B2 -A8 "$nom"; then echo "L'application est tombée." >&2; exit 1; fi; }
timeout 90 adb wait-for-device || { echo "L'émulateur ne répond pas." >&2; exit 1; }
i=0; until [ "$(adb shell getprop sys.boot_completed | tr -d '\r')" = 1 ]; do i=$((i + 1)); [ $i -lt 150 ] || { echo "L'émulateur ne démarre pas." >&2; exit 1; }; sleep 2; done
adb shell settings put secure immersive_mode_confirmations confirmed
adb logcat -c
adb install "$apk"
adb shell am start -W -n "$nom/.Ile"
sleep 40; photo application; fautes
# The first time, the settings are open over the island.
[ "$papier" -gt 50 ] && [ "$couleurs" -gt 1000 ]
adb shell dumpsys activity activities | grep -m1 -E "ResumedActivity.*$nom"
adb shell input keyevent KEYCODE_HOME
adb shell settings put secure screensaver_components "$nom/.Veille"
adb shell settings put secure screensaver_enabled 1
# Only the root of the emulator may start it at once; at home, Android waits for the screen to rest.
adb root > /dev/null; sleep 3; timeout 60 adb wait-for-device
adb shell cmd dreams start-dreaming
sleep 35; photo veille; fautes
[ "$papier" -lt 5 ] && [ "$couleurs" -gt 1000 ]
adb shell dumpsys activity services "$nom" > "$images/services.txt" || true
grep -m1 -E "ServiceRecord.*$nom/.Veille" "$images/services.txt" || { cat "$images/services.txt"; adb shell dumpsys dreams; echo "L'écran de veille n'est pas là." >&2; exit 1; }
echo "Tout est bon."
