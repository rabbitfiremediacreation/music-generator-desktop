#pragma once

#include <public.sdk/source/vst/vsteditcontroller.h>

/// A window with one slider for a parameter.
Steinberg::IPlugView* createSliderView(Steinberg::Vst::EditController* controller,
                                       Steinberg::Vst::ParamID parameter);
