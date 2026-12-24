#include "ricemath_acoustics_uncertain.h"
#include <inttypes.h>
#include <stdio.h>

/* Call the measured form, check the status, then read the note even when the status is 0. */
static int show(const char *label, double temperature, double std_dev) {
    rm_measured t;
    rm_measured_out out = {0, 0, 0};
    double plain = 0;
    int32_t status;
    t.value = temperature;
    t.std_dev = std_dev;
    if (rm_acoustics_speed_of_sound_air(temperature, &plain, NULL) != 0) { return 1; }
    status = rm_acoustics_speed_of_sound_air_u(t, &out, NULL);
    if (status != 0) {
        printf("%s: status=%" PRId32 " kind=%" PRId32 "\n", label, status,
               rm_acoustics_error_kind(status));
        return 0;
    }
    printf("%s: plain=%.6f value=%.6f std_dev=%.6f note=%" PRId32 " (%s)\n", label, plain,
           out.value, out.std_dev, out.note, rm_acoustics_note_text(out.note));
    return 0;
}

int main(void) {
    if (show("ordinary", 293.15, 0.5) != 0) { return 1; }
    if (show("exact", 293.15, 0.0) != 0) { return 1; }
    if (show("warning", 1.0, 0.6) != 0) { return 1; }
    if (show("bad std_dev", 293.15, -1.0) != 0) { return 1; }
    return 0;
}
