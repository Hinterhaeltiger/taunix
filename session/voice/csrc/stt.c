// Thin C layer over libwhisper (whisper.cpp 1.9.3, Alpine's whisper.cpp-libs): the parameter structs
// are passed by value and change between releases, so Rust only sees these four functions.
#include <stdio.h>
#include <string.h>
#include "ggml-backend.h"
#include "whisper.h"

static void quiet(enum ggml_log_level level, const char *text, void *user) {
    (void)user;
    if (level >= GGML_LOG_LEVEL_ERROR) fputs(text, stderr);
}

struct whisper_context *stt_load(const char *path) {
    static int backends;
    if (!backends) {
        whisper_log_set(quiet, NULL);
        // the CPU backend is a plugin (libggml-cpu-armv8.0_1.so etc. in /usr/lib): pick the best one
        ggml_backend_load_all_from_path("/usr/lib");
        backends = 1;
    }
    struct whisper_context_params cp = whisper_context_default_params();
    cp.use_gpu = false;
    cp.flash_attn = true;
    return whisper_init_from_file_with_params(path, cp);
}

void stt_free(struct whisper_context *ctx) { whisper_free(ctx); }

// Transcribe 16 kHz mono float samples; the text (UTF-8, NUL-terminated) goes to `out`.
// `audio_ctx` > 0 shortens the encoder window (50 per second of audio) for short clips.
int stt_run(struct whisper_context *ctx, const float *pcm, int n, int threads, const char *lang,
            int audio_ctx, char *out, int cap) {
    struct whisper_full_params p = whisper_full_default_params(WHISPER_SAMPLING_GREEDY);
    p.n_threads = threads;
    p.language = lang;
    p.translate = false;
    p.no_context = true;
    p.single_segment = true;
    p.no_timestamps = true;
    p.print_progress = false;
    p.print_realtime = false;
    p.print_special = false;
    p.print_timestamps = false;
    p.suppress_blank = true;
    p.suppress_nst = true;
    p.audio_ctx = audio_ctx;
    if (whisper_full(ctx, p, pcm, n) != 0) return -1;
    int len = 0;
    out[0] = 0;
    for (int i = 0; i < whisper_full_n_segments(ctx); i++) {
        const char *t = whisper_full_get_segment_text(ctx, i);
        int l = (int)strlen(t);
        if (len + l + 1 > cap) break;
        memcpy(out + len, t, l + 1);
        len += l;
    }
    return len;
}
