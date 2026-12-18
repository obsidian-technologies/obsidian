#ifndef OBS_TIME_H
#define OBS_TIME_H
#include <sys/types.h>
struct timespec { long long tv_sec; long long tv_nsec; };
#define CLOCK_REALTIME 0
#define CLOCK_MONOTONIC 1
time_t time(time_t *out);
int clock_gettime(int clock_id, struct timespec *ts);
#endif
