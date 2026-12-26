#pragma once

/// Counts the locks and allocations of the current thread while it lives, in all libraries of the
/// process. An audio thread must have none. Only one guard can be in use at a time.
class AudioThreadGuard {
public:
    AudioThreadGuard();
    ~AudioThreadGuard();
    int violations() const;
};
