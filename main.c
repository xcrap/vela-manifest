#include "../input.h"
#include <json-c/json.h>
#include <limits.h>

static const char *field(struct json_object *root, const char *key) {
    struct json_object *v;
    if (!json_object_object_get_ex(root, key, &v) || !json_object_is_type(v, json_type_string))
        return NULL;
    const char *value = json_object_get_string(v);
    return value && strlen(value) == (size_t)json_object_get_string_len(v) ? value : NULL;
}

int main(int argc, char **argv) {
    size_t n;
    char *data = read_text(argc, argv, &n);
    if (!data) return 1;
    struct json_tokener *parser = json_tokener_new_ex(128);
    if (!parser || n >= INT_MAX) {
        if (parser) json_tokener_free(parser);
        free(data);
        return 1;
    }
    json_tokener_set_flags(parser, JSON_TOKENER_STRICT);
    struct json_object *root = json_tokener_parse_ex(parser, data, (int)n + 1);
    bool valid = json_tokener_get_error(parser) == json_tokener_success &&
                 json_object_is_type(root, json_type_object);
    const char *name = valid ? field(root, "name") : NULL;
    const char *version = valid ? field(root, "version") : NULL;
    bool ok = name && version;
    if (ok) printf("%s@%s\n", name, version);
    else fputs("expected a manifest with name and version strings\n", stderr);
    json_object_put(root);
    json_tokener_free(parser);
    free(data);
    return !ok;
}
