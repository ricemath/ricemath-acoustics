#include "ricemath_acoustics.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    const double levels[] = {90, 90};
    const float levels_f32[] = {90, 90};
    double ranked[] = {20, 80, 40};
    double out = 0;
    float out_f32 = 0;
    rm_acoustics_band band = {0, 0, 0};
    rm_acoustics_error_detail d;
    int32_t code;

    if (rm_acoustics_db_sum(levels, 2, &out, NULL) != 0) { return 1; }
    printf("db_sum: %.15g\n", out);
    if (rm_acoustics_speed_of_sound_air(293.15, &out, NULL) != 0) { return 1; }
    printf("speed_of_sound_air: %.15g\n", out);
    if (rm_acoustics_band_edges(3, 0, &band, NULL) != 0) { return 1; }
    printf("band_edges: %.15g %.15g %.15g\n", band.lower, band.centre, band.upper);
    if (rm_acoustics_sabine_reverberation_time(100, 20, 343, 0, &out, NULL) != 0) { return 1; }
    printf("sabine_reverberation_time: %.15g\n", out);
    if (rm_acoustics_exceedance_level(ranked, 3, 50, &out, NULL) != 0) { return 1; }
    printf("exceedance_level: %.15g; sorted: %.15g %.15g %.15g\n",
           out, ranked[0], ranked[1], ranked[2]);
    if (rm_acoustics_db_sum_f32(levels_f32, 2, &out_f32, NULL) != 0) { return 1; }
    printf("db_sum_f32: %.6g\n", (double)out_f32);
    code = rm_acoustics_air_density(300, -1, &out, &d);
    printf("air_density: code=%" PRId32 " kind=%" PRId32 " %s position=%" PRId32 " field=%s\n",
           code, rm_acoustics_error_kind(code), rm_acoustics_error_kind_name(code),
           code / 256 - 1, d.field);
    return code == 513 ? 0 : 1;
}
