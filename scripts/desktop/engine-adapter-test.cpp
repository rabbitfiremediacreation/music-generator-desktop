// Merges a known adapter delta on every backend of this machine, without model weights.
#include "adapter-merge.h"

static constexpr int64_t N_IN  = 512;
static constexpr int64_t N_OUT = 64;
static constexpr int64_t N_ALL = N_IN * N_OUT;

static std::vector<float> wave(float amplitude, float frequency) {
    std::vector<float> values((size_t) N_ALL);
    for (size_t i = 0; i < values.size(); i++) {
        values[i] = amplitude * std::sin(frequency * (float) i);
    }
    return values;
}

static std::vector<uint8_t> encode(const std::vector<float> & values, ggml_type type) {
    std::vector<uint8_t> data(ggml_row_size(type, N_IN) * (size_t) N_OUT);
    adapter_requant(values.data(), data.data(), N_ALL, N_IN, type);
    return data;
}

static std::vector<float> decode(const void * data, ggml_type type) {
    std::vector<float> values((size_t) N_ALL);
    ggml_get_type_traits(type)->to_float(data, values.data(), N_ALL);
    return values;
}

static double distance(const std::vector<float> & a, const std::vector<float> & b) {
    double sum = 0;
    for (size_t i = 0; i < a.size(); i++) {
        sum += std::pow((double) a[i] - (double) b[i], 2);
    }
    return std::sqrt(sum / (double) a.size());
}

// The merge on the backend must match the same sum computed on the host.
static bool merge_matches_host(ggml_backend_t backend, ggml_type type) {
    const std::vector<uint8_t> native = encode(wave(0.1f, 0.37f), type);
    const std::vector<float>   base   = decode(native.data(), type);
    const std::vector<float>   delta  = wave(0.05f, 0.11f);

    // The engine rounds every delta to BF16, like PEFT does.
    std::vector<float> sum = decode(encode(delta, GGML_TYPE_BF16).data(), GGML_TYPE_BF16);
    for (size_t i = 0; i < sum.size(); i++) {
        sum[i] += base[i];
    }
    const std::vector<float> expected = decode(encode(sum, type).data(), type);

    WeightCtx wctx = {};
    wctx.pending.push_back({ nullptr, native.data(), native.size(), 0 });
    std::unordered_map<const void *, size_t> pending = { { native.data(), 0 } };

    auto build = [&](ggml_context * ctx) {
        ggml_tensor * tensor = ggml_new_tensor_2d(ctx, GGML_TYPE_F32, N_IN, N_OUT);
        return adapter_delta_build{ tensor, [tensor, &delta]() {
                                       ggml_backend_tensor_set(tensor, delta.data(), 0, ggml_nbytes(tensor));
                                   } };
    };
    if (!adapter_merge_on_backend(&wctx, pending, native.data(), type, N_IN, N_OUT, nullptr, 1.0f, backend, "test",
                                  build)) {
        return false;
    }
    const std::vector<float> merged = decode(wctx.pending[0].src, type);
    const double             error  = distance(merged, expected) / distance(expected, base);
    printf("  %-5s decode on %-7s error %.5f\n", ggml_type_name(type),
           adapter_backend_can_decode(backend, type) ? "backend" : "host", error);
    return error < 0.01;
}

static bool check_device(ggml_backend_dev_t device) {
    printf("%s\n", ggml_backend_dev_name(device));
    ggml_backend_t backend = ggml_backend_dev_init(device, nullptr);
    if (!backend || !adapter_backend_can_encode(backend, GGML_TYPE_BF16)) {
        printf("  skipped: not usable for adapters\n");
        ggml_backend_free(backend);
        return true;
    }
    bool ok = true;
    for (ggml_type type : { GGML_TYPE_BF16, GGML_TYPE_Q8_0, GGML_TYPE_Q4_K, GGML_TYPE_Q5_K, GGML_TYPE_Q6_K }) {
        ok = merge_matches_host(backend, type) && ok;
    }
    ggml_backend_free(backend);
    return ok;
}

int main() {
    ggml_backend_load_all();
    bool   ok      = true;
    size_t checked = 0;
    for (size_t i = 0; i < ggml_backend_dev_count(); i++) {
        ggml_backend_dev_t device = ggml_backend_dev_get(i);
        // Accelerators such as BLAS only multiply matrices.
        if (ggml_backend_dev_type(device) == GGML_BACKEND_DEVICE_TYPE_ACCEL) {
            continue;
        }
        ok = check_device(device) && ok;
        checked++;
    }
    return ok && checked > 0 ? 0 : 1;
}
