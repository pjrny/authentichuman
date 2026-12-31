// C17 control for Meta v1. Empty stdin means a single pass from seed 7.
// Two bytes select the pass count and initial seed. Each pass consumes the
// previous result. A zero-pass request measures process and pipe overhead.
#include <inttypes.h>
#include <stdio.h>

static uint64_t mix(uint64_t acc, uint64_t value) {
    return (acc * 31 + value) % UINT64_C(1000000007);
}

static uint64_t checksum(uint64_t acc) {
    for (uint64_t s = 0; s < 8; s++)
    for (uint64_t t = 0; t < 6; t++)
    for (uint64_t a = 0; a < 5; a++)
    for (uint64_t c = 0; c < 5; c++)
    for (uint64_t i = 0; i < 7; i++)
    for (uint64_t m = 0; m < 5; m++)
    for (uint64_t live = 0; live < 2; live++)
    for (uint64_t counter = 0; counter < 2; counter++) {
        // The exhaustive fixture always uses 21 columns.
        uint64_t score = s + 2*t + 3*a + 5*c + 7*i + 11*m;
        if (s >= 1 && s <= 6 && t >= 1 && t <= 4 &&
            a >= 1 && a <= 3 && c >= 1 && c <= 3 &&
            i >= 1 && i <= 5 && m >= 1 && m <= 3) score += 100;
        if (i >= 4 || live == 1 || counter == 1) score += 10;
        acc = mix(acc, score);
    }
    for (uint64_t tool = 0; tool < 2; tool++)
    for (uint64_t interactive = 0; interactive < 2; interactive++) {
        acc = mix(acc, interactive ? 3 : (tool ? 2 : 1));
    }
    const uint64_t dates[4] = {20261030, 20261207, 20261230, 20270101};
    for (uint64_t i = 0; i < 7; i++)
    for (unsigned d = 0; d < 4; d++) {
        acc = mix(acc, (i * 100000000 + dates[d]) % UINT64_C(1000000007));
    }
    // Fixed registry invariants in v1.
    return mix(mix(mix(acc, 5), 6), 18);
}

int main(void) {
    uint8_t input[3] = {1, 7, 0};
    size_t n = fread(input, 1, sizeof input, stdin);
    if (ferror(stdin) || (n != 0 && n != 2) || input[0] > 200) return 2;
    uint64_t acc = input[1];
    for (unsigned pass = 0; pass < input[0]; pass++) acc = checksum(acc);
    return printf("%" PRIu64 "\n", acc) < 0 ? 1 : 0;
}
