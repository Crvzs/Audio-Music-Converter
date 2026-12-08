# FFmpeg source offer

MusicConverter itself is MIT licensed. The Windows installer and portable zip
also contain `ffmpeg.exe`, an unmodified official **LGPL** build of
[FFmpeg](https://ffmpeg.org/), which the application runs as a separate child
process.

FFmpeg is licensed under the **GNU Lesser General Public License, version 2.1 or
later**. The complete licence text ships with the application
(`licenses\COPYING.LGPLv2.1`) and in this repository
([`installer/COPYING.LGPLv2.1`](installer/COPYING.LGPLv2.1)).

## Which build is shipped

Every release records the exact binary in `licenses\FFMPEG-BUILD.txt`:

- the `ffmpeg -version` line,
- the download URL of the archive it was extracted from,
- the SHA-256 of both the archive and the extracted `ffmpeg.exe`.

The build is checked for `--enable-gpl` and `--enable-nonfree` before packaging;
the release job fails rather than ship a GPL or non-free FFmpeg.

## Where the corresponding source is

The binary is built from the FFmpeg source tree at the revision named in its
version string. The Windows build recipes are published at
[FFmpeg-Builds](https://github.com/FFmpeg-Builds/FFmpeg-Builds), and upstream
source releases are at
[ffmpeg.org/download.html#get-sources](https://ffmpeg.org/download.html#get-sources).

## Written offer

For three years from the release date of a version, the distributor will
provide the complete corresponding source code for the bundled FFmpeg binary,
on request, for no more than the cost of physically performing the source
distribution.

Open an issue at
[github.com/Crvzs/Audio-Music-Converter/issues](https://github.com/Crvzs/Audio-Music-Converter/issues)
and name the release version.

No warranty is given for FFmpeg beyond what its own licence states.