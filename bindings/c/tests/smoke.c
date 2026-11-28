/* 生成したヘッダー（include/zumen.h）を C から使うテスト。tests/smoke.rs が呼ぶ */

#include <string.h>

#include "zumen.h"

/* 満たさなければ、その行の番号を返す。MSVC の /W4 が do { } while (0) に警告を出すことがあるので、if だけにする */
#define EXPECT(condition) \
    if (!(condition))     \
    return __LINE__

/* バッファが、text を含むか */
static int contains(const zm_buf *buf, const char *text) {
    size_t length = strlen(text);
    size_t i;
    if (buf->ptr == NULL || buf->len < length) {
        return 0;
    }
    for (i = 0; i + length <= buf->len; i++) {
        if (memcmp(buf->ptr + i, text, length) == 0) {
            return 1;
        }
    }
    return 0;
}

int zumen_c_smoke(void) {
    static const char capabilities[] = "{\"v\":1,\"op\":\"capabilities\"}";
    static const char unknown[] = "{\"v\":1,\"op\":\"draw\"}";
    static const char options[] = "{\"v\":1,\"engine\":\"native\"}";
    zm_session *session = NULL;
    zm_buf response = {NULL, 0};
    struct ArrowArrayStream stream;

    EXPECT(zm_abi_version() == (uint32_t)ZM_ABI_VERSION);
    EXPECT(zm_session_new((const uint8_t *)options, sizeof options - 1, &session) == ZM_OK);
    EXPECT(session != NULL);

    EXPECT(zm_call(session, (const uint8_t *)capabilities, sizeof capabilities - 1, &response) == ZM_OK);
    EXPECT(contains(&response, "\"abi\":1"));
    zm_free(&response);
    EXPECT(response.ptr == NULL && response.len == 0);

    EXPECT(zm_call(session, (const uint8_t *)unknown, sizeof unknown - 1, &response) == ZM_FAILED);
    EXPECT(contains(&response, "\"code\":\"call.op.unsupported\""));
    zm_free(&response);

    EXPECT(zm_push(session, (const uint8_t *)"a.txt", 5, (const uint8_t *)"x", 1) == ZM_OK);
    EXPECT(zm_push(session, (const uint8_t *)"../a", 4, NULL, 0) == ZM_INVALID);
    EXPECT(zm_call(session, NULL, 1, &response) == ZM_INVALID);
    EXPECT(zm_take(session, 0, &response) == ZM_INVALID);
    memset(&stream, 0, sizeof stream);
    EXPECT(zm_take_arrow(session, 0, &stream) == ZM_INVALID);

    {
        static const char dxf[] =
            "0\nSECTION\n2\nENTITIES\n"
            "0\nLINE\n5\n2F\n8\n0\n10\n0\n20\n0\n11\n10\n21\n0\n"
            "0\nENDSEC\n0\nEOF\n";
        static const char open_req[] = "{\"v\":1,\"op\":\"open\",\"input\":\"line.dxf\"}";
        static const char ent_arrow[] =
            "{\"v\":1,\"op\":\"entities\",\"doc\":\"line.dxf\",\"fields\":[\"kind\",\"layer\",\"bbox\"],\"format\":\"arrow\"}";
        static const char ent_tsv[] =
            "{\"v\":1,\"op\":\"entities\",\"doc\":\"line.dxf\",\"fields\":[\"kind\"],\"format\":\"tsv\"}";
        struct ArrowSchema schema;
        struct ArrowArray batch;
        struct ArrowArray end_batch;

        EXPECT(zm_push(session, (const uint8_t *)"line.dxf", 8, (const uint8_t *)dxf, sizeof dxf - 1) == ZM_OK);
        EXPECT(zm_call(session, (const uint8_t *)open_req, sizeof open_req - 1, &response) == ZM_OK);
        zm_free(&response);

        EXPECT(zm_call(session, (const uint8_t *)ent_arrow, sizeof ent_arrow - 1, &response) == ZM_OK);
        EXPECT(contains(&response, "\"kind\":\"arrow\""));
        zm_free(&response);

        memset(&stream, 0, sizeof stream);
        EXPECT(zm_take_arrow(session, 0, &stream) == ZM_OK);
        EXPECT(stream.release != NULL);
        EXPECT(zm_take_arrow(session, 0, &stream) == ZM_INVALID);

        memset(&schema, 0, sizeof schema);
        EXPECT(stream.get_schema(&stream, &schema) == 0);
        EXPECT(schema.release != NULL);
        EXPECT(strcmp(schema.format, "+s") == 0);
        EXPECT(schema.n_children == 7);
        EXPECT(strcmp(schema.children[0]->name, "id") == 0);
        EXPECT(strcmp(schema.children[0]->format, "u") == 0);
        EXPECT(strcmp(schema.children[3]->name, "bbox_min_x") == 0);
        EXPECT(strcmp(schema.children[3]->format, "g") == 0);
        schema.release(&schema);
        EXPECT(schema.release == NULL);

        memset(&batch, 0, sizeof batch);
        EXPECT(stream.get_next(&stream, &batch) == 0);
        EXPECT(batch.release != NULL);
        EXPECT(batch.length == 1);
        EXPECT(batch.n_children == 7);
        batch.release(&batch);
        EXPECT(batch.release == NULL);

        memset(&end_batch, 0, sizeof end_batch);
        EXPECT(stream.get_next(&stream, &end_batch) == 0);
        EXPECT(end_batch.release == NULL);
        EXPECT(stream.get_last_error(&stream) == NULL);
        stream.release(&stream);
        EXPECT(stream.release == NULL);

        EXPECT(zm_call(session, (const uint8_t *)ent_tsv, sizeof ent_tsv - 1, &response) == ZM_OK);
        EXPECT(contains(&response, "\"kind\":\"tsv\""));
        zm_free(&response);
        /* tsv の blob は zm_take_arrow で拒み、zm_take で取り出せる */
        EXPECT(zm_take_arrow(session, 0, &stream) == ZM_INVALID);
        EXPECT(zm_take(session, 0, &response) == ZM_OK);
        EXPECT(contains(&response, "id\tkind\nspace/0/h2F\tline\n"));
        zm_free(&response);
    }

    zm_cancel(session);
    zm_session_close(session);
    zm_session_close(NULL);
    zm_free(NULL);
    return 0;
}
