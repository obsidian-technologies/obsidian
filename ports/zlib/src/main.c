/* Native smoke test for the real upstream zlib core compiled for ObsidianOS. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <zlib.h>

int main(int argc, char **argv) {
    (void)argc; (void)argv;
    static const char message[] =
        "ObsidianOS zlib round-trip: upstream deflate/inflate running in userland.";
    uLong src_len = (uLong)(sizeof(message) - 1);
    uLongf bound = compressBound(src_len);
    Bytef *compressed = (Bytef *)malloc(bound);
    Bytef *restored = (Bytef *)malloc(src_len + 1);

    if (!compressed || !restored) { printf("zlib test: allocation failed\n"); return 1; }

    uLongf comp_len = bound;
    int cr = compress(compressed, &comp_len, (const Bytef *)message, src_len);
    if (cr != Z_OK) { printf("zlib test: compress failed (%d)\n", cr); return 2; }

    uLongf out_len = src_len;
    int ur = uncompress(restored, &out_len, compressed, comp_len);
    if (ur != Z_OK) { printf("zlib test: uncompress failed (%d)\n", ur); return 3; }

    int same = memcmp(restored, message, src_len) == 0;
    printf("zlib %s: %s (%lu -> %lu bytes, round-trip=%s)\n",
           zlibVersion(), same ? "OK" : "FAIL",
           (unsigned long)src_len, (unsigned long)comp_len,
           same ? "OK" : "FAIL");
    return same ? 0 : 4;
}
