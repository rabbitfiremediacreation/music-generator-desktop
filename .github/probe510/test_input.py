"""Reproduce the 48 kHz stereo test input from PR #681 using only the Python standard library."""
import math
import struct
import sys
import wave
from pathlib import Path

if len(sys.argv) != 2:
    raise SystemExit('Usage: python3 test_input.py NEW_FILE.wav')
rate = 48000
with Path(sys.argv[1]).open('xb') as f, wave.open(f, 'wb') as w:
    w.setparams((2, 2, rate, 0, 'NONE', ''))
    out = bytearray()
    for i in range(9 * rate + 3):
        t = i / rate
        a = math.tau * t
        b = t % 0.42
        pulse = .38 * math.exp(-25*b) * math.sin(math.tau*(70*b + 3*(1-math.exp(-45*b))))
        left = .21*math.sin(111*a) + .14*math.cos(523*a + 2*math.sin(5*a)) + .07*math.sin(1046*a)
        right = .15*math.sin(221*a) + .13*math.cos(659*a) + .09*math.sin(1977*a)
        env = .2 + .8*math.exp(-4*(t % .63))
        out += struct.pack('<hh', int((.027+pulse+env*left)*32767), int((-.009+.81*pulse+env*right)*32767))
    w.writeframes(out)
