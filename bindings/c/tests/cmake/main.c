/* ZumenConfig.cmake 経由で zumen.h をリンクして呼ぶ最小の C11 テスト */

#include <stdio.h>
#include <string.h>

#include "zumen.h"

static int contains(const zm_buf *buf, const char *needle) {
    size_t len = strlen(needle);
    size_t i;
    if (buf->ptr == NULL || buf->len < len) {
        return 0;
    }
    for (i = 0; i + len <= buf->len; i++) {
        if (memcmp(buf->ptr + i, needle, len) == 0) {
            return 1;
        }
    }
    return 0;
}

int main(void) {
    static const char caps[] = "{\"v\":1,\"op\":\"capabilities\"}";
    static const char dxf[] =
        "0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n0\n20\n0\n11\n10\n21\n0\n0\nENDSEC\n0\nEOF\n";
    static const char open_req[] = "{\"v\":1,\"op\":\"open\",\"input\":\"line.dxf\"}";
    zm_session *session = NULL;
    zm_buf response = {NULL, 0};

    if (zm_abi_version() != (uint32_t)ZM_ABI_VERSION) {
        fprintf(stderr, "ABI version mismatch\n");
        return 1;
    }
    if (zm_session_new(NULL, 0, &session) != ZM_OK || session == NULL) {
        fprintf(stderr, "zm_session_new failed\n");
        return 2;
    }
    if (zm_call(session, (const uint8_t *)caps, sizeof caps - 1, &response) != ZM_OK ||
        !contains(&response, "\"abi\":1")) {
        fprintf(stderr, "capabilities call failed\n");
        zm_free(&response);
        zm_session_close(session);
        return 3;
    }
    zm_free(&response);

    if (zm_push(session, (const uint8_t *)"line.dxf", 8, (const uint8_t *)dxf, sizeof dxf - 1) != ZM_OK) {
        fprintf(stderr, "zm_push failed\n");
        zm_session_close(session);
        return 4;
    }
    if (zm_call(session, (const uint8_t *)open_req, sizeof open_req - 1, &response) != ZM_OK ||
        !contains(&response, "\"format\":\"dxf\"")) {
        fprintf(stderr, "open call failed\n");
        zm_free(&response);
        zm_session_close(session);
        return 5;
    }
    zm_free(&response);
    zm_session_close(session);
    return 0;
}
