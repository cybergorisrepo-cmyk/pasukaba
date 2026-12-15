<p align="center"><img src="docs/img/icon.png" width="112" alt="Pasukaba hippo icon"></p>

# Pasukaba

**Passport and ID photos at home. Free, forever.**

Pasukaba (パスカバ, "passport hippo") is a free, open-source passport and ID
photo maker for **Windows** (Android, Mac and Linux come later). Take a photo against a
plain light wall, open it in Pasukaba, and get a correctly sized photo plus a
print sheet for home or any photo counter.

No subscription · no upload · no watermark · no ads · works offline.

## Download (Windows)

### **[⬇ Download Pasukaba for Windows](https://github.com/cybergorisrepo-cmyk/pasukaba/releases/latest/download/Pasukaba-Windows.exe)**

Free, Windows 10 and 11, one file with nothing to install. Double-click
**Pasukaba-Windows.exe**. The first time, Windows may say "Windows protected
your PC": click **More info**, then **Run anyway**
([pictures of each step](https://cybergorisrepo-cmyk.github.io/pasukaba/#open)).
Each [release](../../releases/latest) also has `SHA256SUMS.txt` so you can
check the file.

## Why

Most passport photo apps charge $7.99 to $12.99 **a week**, add watermarks,
or upload your face to a server. Some "fix" the photo by cutting out the
background or smoothing skin, which many agencies (including the U.S. State
Department) do not allow. Pasukaba does the honest part well:

- Finds the face and sizes the head to the official range for you.
- Never edits your face or background: it only crops, scales and straightens.
- Checks for the usual rejection reasons: head cut off or too small, tilted
  head, background not plain, shadows, uneven light, blur, low resolution,
  photo older than 6 months.
- Print sheets (4 × 6 in, 10 × 15 cm, 5 × 7 in, Letter, A4) with a ruler, so
  you can check the print came out at 100%.
- Digital photos for online forms, within each form's pixel and file-size
  limits, with no hidden EXIF data.
- Links to each country's official photo rules.

## Photo sizes

| Size | Photo | Head (chin to top of hair) |
|---|---|---|
| U.S. passport / U.S. visa | 2 × 2 in | 1 to 1⅜ in |
| Canada passport | 50 × 70 mm | 31 to 36 mm |
| UK passport | 35 × 45 mm | 29 to 34 mm |
| EU / Schengen, Australia, Japan | 35 × 45 mm | 32 to 36 mm |
| China visa | 33 × 48 mm | 28 to 33 mm |
| ID 35 × 45 mm, ID 2 × 2 in | | |

Rules change. Always check the official page linked in the app. The agency
that receives your photo decides whether it is accepted; Pasukaba cannot
guarantee acceptance.

## Using it

See the [quick guide](docs/GUIDE.md). In short: pick your document, open a
photo (or drag it in), check the two dots on the top of the head and the chin,
look at the checklist, then save a print sheet or a digital photo.

## Privacy

Your photos never leave your device. See [PRIVACY.md](PRIVACY.md).

## Building from source

Desktop (Rust 1.85+):

```
cargo run --release -p pasukaba-desktop
cargo test --workspace
```

Linux needs `libxkbcommon-dev libwayland-dev` to build.

Android (JDK 21, Android SDK):

```
cd android
./gradlew :app:assembleDebug :app:testDebugUnitTest
```

Layout: `core/` (photo maths, face finder, checks, print sheets, exports),
`desktop/` (egui app for Windows, Mac, Linux), `android/` (Kotlin + Compose),
`tools/` (icon and translation generators), `packaging/` (installers),
`docs/` (download page and guide).

## Feedback

Found a problem or have an idea? [Open an issue](https://github.com/cybergorisrepo-cmyk/pasukaba/issues/new/choose)
or email koolhippollc@gmail.com. Please never attach photos of real people or
documents.

## License

Apache License 2.0, Copyright 2026 KoolHippo LLC. See [LICENSE](LICENSE),
[NOTICE](NOTICE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). The
names "KoolHippo" and "Pasukaba" and the hippo artwork are not covered by the
license ([BRAND-NOTICE.md](BRAND-NOTICE.md)).

Pasukaba is not made by, or affiliated with, any government agency.

**Disclaimer:** Pasukaba is provided "as is", without warranty of any kind, as
the license explains. It helps you meet published photo size rules, but the
agency that receives your photo decides whether it is accepted. KoolHippo LLC
is not responsible for rejected photos, fees or delays. Always check the
official rules for your document.
