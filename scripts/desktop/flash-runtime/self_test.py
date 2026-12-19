"""Check that the packaged Python loads the engine with the right MLX build and can start its workers."""

import os
import platform
import subprocess
import sys

import acemusic.backend.mlx.lm  # noqa: F401
import acemusic.backend.mlx.worker  # noqa: F401
import acemusic.engine  # noqa: F401
import mlx.core

version = tuple(int(part) for part in platform.mac_ver()[0].split(".")[:2])
if ("macos26" in mlx.core.__file__) != (version >= (26, 2)):
    raise SystemExit(f"Wrong MLX build for macOS {version}: {mlx.core.__file__}")

# Only the app's helper can start Python again; the build-time check runs without it.
if "MUSIC_PYTHON_PLUGIN" in os.environ:
    subprocess.run([sys.executable, "-c", "import mlx.core"], check=True)

print("flash-python/1")
