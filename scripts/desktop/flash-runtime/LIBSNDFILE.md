# libsndfile in this package

`python/lib/python3.13/site-packages/_soundfile_data/libsndfile_arm64.dylib` is the library of the `soundfile` 0.14.0 wheel. Only its code signature is replaced. It is a separate dynamic library, licensed under LGPL-2.1-or-later, and statically contains six other libraries.

This folder contains the complete sources of all seven. Each archive is the publisher's unchanged release and includes its license text:

| Library | License | Source | License text in the archive |
| --- | --- | --- | --- |
| libsndfile 1.2.2 | LGPL-2.1-or-later | `libsndfile-1.2.2.tar.xz` | `COPYING` |
| LAME 3.100 | LGPL-2.0-or-later | `lame-3.100.tar.gz` | `COPYING` |
| mpg123 1.32.3 | LGPL-2.1 | `mpg123-1.32.3.tar.bz2` | `COPYING` |
| Ogg 1.3.5 | BSD-3-Clause | `libogg-1.3.5.tar.gz` | `COPYING` |
| Vorbis 1.3.7 | BSD-3-Clause | `libvorbis-1.3.7.tar.gz` | `COPYING` |
| FLAC 1.4.3 (libFLAC) | BSD-3-Clause | `flac-1.4.3.tar.xz` | `COPYING.Xiph` |
| Opus 1.4 | BSD-3-Clause | `opus-1.4.tar.gz` | `COPYING` |

The publisher of the wheel built the library with `mac_build.sh arm64` and `darwin.cmake`, both included here unchanged from
https://github.com/bastibe/libsndfile-binaries/tree/a9a4f7fc136fe1da32ca729e9c3afdd5ce70a6a2

The script downloads the same source archives.
