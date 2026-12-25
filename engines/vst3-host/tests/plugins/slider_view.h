#pragma once

#include <public.sdk/source/vst/vsteditcontroller.h>

/// A window with one NSSlider for a parameter.
Steinberg::IPlugView* createSliderView(Steinberg::Vst::EditController* controller,
                                       Steinberg::Vst::ParamID parameter);
