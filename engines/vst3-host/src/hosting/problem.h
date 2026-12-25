#pragma once

#include <stdexcept>

namespace vst3host {

/// A failure with a message for the user of the app.
struct Problem : std::runtime_error {
    using std::runtime_error::runtime_error;
};

} // namespace vst3host
