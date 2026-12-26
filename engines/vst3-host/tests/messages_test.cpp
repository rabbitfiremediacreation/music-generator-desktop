#include "check.h"

#include "hosting/messages.h"
#include "hosting/problem.h"

using namespace vst3host;

TEST("Base64 keeps all bytes") {
    CHECK(encodeBase64("") == "" && encodeBase64("M") == "TQ==" && encodeBase64("Ma") == "TWE=");
    std::string all;
    for (int byte = 0; byte < 256; ++byte)
        all += static_cast<char>(byte);
    CHECK(decodeBase64(encodeBase64(all)) == all);
    CHECK(check::throws<Problem>([] { decodeBase64("a*b"); }));
}
