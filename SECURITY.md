# Security

Please report security problems privately to **koolhippollc@gmail.com** with
the subject "Pasukaba security". We aim to reply within 7 days. Please do not
open a public issue for a vulnerability, and never attach photos of real
people or documents.

Design notes:
- No network access, no server, no accounts. The Android app asks for no
  permissions at all (not even Internet or Camera; the phone's own camera app
  takes the picture).
- Pictures are decoded with memory-safe code, with size limits (very large
  pictures are scaled down, decoding is capped at 1 GB of memory).
- Saved photos are re-encoded from pixels, so no EXIF data (GPS location,
  camera serial number, date) is copied into them.
- Settings and logs hold no photos. Android backups are turned off.
- Release builds are produced and signed by KoolHippo LLC only.
