#ifndef OBS_STDDEF_H
#define OBS_STDDEF_H
#define NULL ((void *)0)
typedef unsigned long size_t;
typedef long ptrdiff_t;
typedef int wchar_t;
#define offsetof(type, field) __builtin_offsetof(type, field)
#endif
