#pragma once

#include <pluginterfaces/vst/vsttypes.h>

/// What the tests know about "Delayed Gain".
constexpr Steinberg::uint32 testLatency = 1234;
constexpr Steinberg::Vst::ParamID gainParameter = 7;
