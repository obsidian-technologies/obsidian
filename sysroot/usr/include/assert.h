#ifndef OBS_ASSERT_H
#define OBS_ASSERT_H
void __obs_assert_fail(const char *expr, const char *file, int line);
#ifdef NDEBUG
#define assert(x) ((void)0)
#else
#define assert(x) ((x) ? (void)0 : __obs_assert_fail(#x, __FILE__, __LINE__))
#endif
#endif
