# libsndfile in this package

`python/lib/python3.13/site-packages/_soundfile_data/libsndfile_arm64.dylib` is the unchanged library of the `soundfile` 0.14.0 wheel. It is a separate dynamic library, licensed under LGPL-2.1-or-later.

It statically contains LAME 3.100 (LGPL-2.0-or-later) and mpg123 1.32.3 (LGPL-2.1), and Ogg 1.3.5, Vorbis 1.3.7, FLAC 1.4.3 and Opus 1.4 under BSD licenses.

This folder contains the complete sources of libsndfile, LAME and mpg123 with their license texts, and the license texts of the other four libraries. The publisher of the wheel built the library with these scripts:
https://github.com/bastibe/libsndfile-binaries/tree/a9a4f7f
