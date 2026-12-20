// Small SDL_mixer-compatible audio backend for the Android TH06 build.
//
// The original game only needs WAV chunks for effects and OGG/WAV decoded PCM
// for BGM. The desktop SDL2_mixer DLL cannot be packaged in an Android APK, so
// this file implements the small subset the game uses: WAV/OGG decode, channel
// mixing, and Mix_HookMusic for the streaming BGM path. Keeping it local also
// avoids another native dependency in the universal APK.
#include <SDL.h>
#include <SDL_mixer.h>
#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <cstring>
#include <mutex>
#include <vector>

#include "stb_vorbis.h"

namespace {

struct Voice {
    Mix_Chunk *chunk = nullptr;
    Uint32 position = 0;
    int loops = 0;
    bool active = false;
};

SDL_AudioDeviceID s_device = 0;
SDL_AudioSpec s_spec{};
int s_frequency = 44100;
Uint16 s_format = AUDIO_S16SYS;
int s_channels = 2;
int s_music_volume = MIX_MAX_VOLUME;
Mix_Music *s_music = nullptr;
void (*s_music_hook)(void *, Uint8 *, int) = nullptr;
void *s_music_hook_arg = nullptr;
std::mutex s_mutex;
std::vector<Voice> s_voices(8);

bool read_all(SDL_RWops *src, std::vector<Uint8> &out) {
    if (src == nullptr) return false;
    Sint64 size = SDL_RWsize(src);
    if (size > 0 && size < 128 * 1024 * 1024) {
        out.resize(static_cast<size_t>(size));
        size_t got = SDL_RWread(src, out.data(), 1, out.size());
        out.resize(got);
        return got != 0;
    }
    Uint8 block[64 * 1024];
    for (;;) {
        size_t got = SDL_RWread(src, block, 1, sizeof(block));
        if (got == 0) break;
        out.insert(out.end(), block, block + got);
        if (out.size() > 128 * 1024 * 1024) break;
    }
    return !out.empty();
}

bool decode_wav(const std::vector<Uint8> &bytes, std::vector<Sint16> &pcm,
                int &rate, int &channels) {
    if (bytes.size() < 44 || std::memcmp(bytes.data(), "RIFF", 4) != 0 ||
        std::memcmp(bytes.data() + 8, "WAVE", 4) != 0) {
        return false;
    }
    const Uint8 *fmt = nullptr;
    Uint32 fmt_size = 0;
    const Uint8 *data = nullptr;
    Uint32 data_size = 0;
    size_t at = 12;
    while (at + 8 <= bytes.size()) {
        const Uint8 *chunk = bytes.data() + at;
        Uint32 size = 0;
        std::memcpy(&size, chunk + 4, 4);
        at += 8;
        if (at + size > bytes.size()) break;
        if (std::memcmp(chunk, "fmt ", 4) == 0) {
            fmt = bytes.data() + at;
            fmt_size = size;
        } else if (std::memcmp(chunk, "data", 4) == 0) {
            data = bytes.data() + at;
            data_size = size;
        }
        at += (size + 1u) & ~1u;
    }
    if (fmt == nullptr || fmt_size < 16 || data == nullptr) return false;
    Uint16 tag = 0, bits = 0, block_align = 0;
    Uint32 sample_rate = 0;
    Uint16 nch = 0;
    std::memcpy(&tag, fmt, 2);
    std::memcpy(&nch, fmt + 2, 2);
    std::memcpy(&sample_rate, fmt + 4, 4);
    std::memcpy(&block_align, fmt + 12, 2);
    std::memcpy(&bits, fmt + 14, 2);
    if (tag != 1 || (bits != 8 && bits != 16) || nch == 0 ||
        block_align < nch * (bits / 8) || sample_rate == 0) {
        return false;
    }
    const Uint32 frames = data_size / block_align;
    pcm.resize(static_cast<size_t>(frames) * nch);
    for (Uint32 i = 0; i < frames; i++) {
        const Uint8 *frame = data + i * block_align;
        for (Uint16 c = 0; c < nch; c++) {
            if (bits == 8) {
                pcm[static_cast<size_t>(i) * nch + c] =
                    static_cast<Sint16>((static_cast<int>(frame[c]) - 128) << 8);
            } else {
                Sint16 sample = 0;
                std::memcpy(&sample, frame + c * 2, 2);
                pcm[static_cast<size_t>(i) * nch + c] = sample;
            }
        }
    }
    rate = static_cast<int>(sample_rate);
    channels = nch;
    return true;
}

bool decode_ogg(const std::vector<Uint8> &bytes, std::vector<Sint16> &pcm,
                int &rate, int &channels) {
    short *decoded = nullptr;
    int ch = 0, hz = 0;
    int frames = stb_vorbis_decode_memory(bytes.data(), static_cast<int>(bytes.size()),
                                          &ch, &hz, &decoded);
    if (frames <= 0 || decoded == nullptr || ch <= 0 || hz <= 0) {
        if (decoded) std::free(decoded);
        return false;
    }
    pcm.assign(decoded, decoded + static_cast<size_t>(frames) * ch);
    std::free(decoded);
    rate = hz;
    channels = ch;
    return true;
}

Mix_Chunk *decode_chunk(SDL_RWops *src, int freesrc) {
    std::vector<Uint8> bytes;
    bool ok = read_all(src, bytes);
    if (src && freesrc) SDL_RWclose(src);
    if (!ok) {
        SDL_SetError("Mix_LoadWAV_RW: cannot read source");
        return nullptr;
    }

    std::vector<Sint16> pcm;
    int rate = 0, channels = 0;
    if (!decode_wav(bytes, pcm, rate, channels) &&
        !decode_ogg(bytes, pcm, rate, channels)) {
        SDL_SetError("Mix_LoadWAV_RW: unsupported WAV/OGG data");
        return nullptr;
    }

    if (pcm.empty() || channels <= 0 || rate <= 0) {
        SDL_SetError("Mix_LoadWAV_RW: empty decoded audio");
        return nullptr;
    }
    const int out_rate = s_frequency > 0 ? s_frequency : 44100;
    const int out_channels = std::max(1, s_channels);
    const size_t in_frames = pcm.size() / channels;
    const size_t out_frames = std::max<size_t>(1, (in_frames * out_rate) / rate);
    std::vector<Sint16> converted(out_frames * out_channels);
    for (size_t i = 0; i < out_frames; i++) {
        const double source = static_cast<double>(i) * rate / out_rate;
        const size_t i0 = std::min(in_frames ? in_frames - 1 : 0,
                                   static_cast<size_t>(source));
        const size_t i1 = std::min(in_frames ? in_frames - 1 : 0, i0 + 1);
        const double frac = source - static_cast<double>(i0);
        for (int c = 0; c < out_channels; c++) {
            const int sc = std::min(c, channels - 1);
            const double a = pcm[i0 * channels + sc];
            const double b = pcm[i1 * channels + sc];
            converted[i * out_channels + c] =
                static_cast<Sint16>(std::clamp(a + (b - a) * frac, -32768.0, 32767.0));
        }
    }

    Mix_Chunk *chunk = new Mix_Chunk{};
    chunk->allocated = 1;
    chunk->alen = static_cast<Uint32>(converted.size() * sizeof(Sint16));
    chunk->abuf = static_cast<Uint8 *>(std::malloc(chunk->alen));
    if (chunk->abuf == nullptr) {
        delete chunk;
        SDL_SetError("Mix_LoadWAV_RW: out of memory");
        return nullptr;
    }
    std::memcpy(chunk->abuf, converted.data(), chunk->alen);
    chunk->volume = MIX_MAX_VOLUME;
    return chunk;
}

void scale_music(Uint8 *stream, int len) {
    if (s_music_volume >= MIX_MAX_VOLUME) return;
    Sint16 *samples = reinterpret_cast<Sint16 *>(stream);
    const int count = len / 2;
    for (int i = 0; i < count; i++) {
        samples[i] = static_cast<Sint16>((static_cast<int>(samples[i]) * s_music_volume) /
                                         MIX_MAX_VOLUME);
    }
}

void audio_callback(void *, Uint8 *stream, int len) {
    std::memset(stream, 0, len);
    std::lock_guard<std::mutex> lock(s_mutex);
    if (s_music_hook != nullptr) {
        s_music_hook(s_music_hook_arg, stream, len);
        scale_music(stream, len);
    }
    for (Voice &voice : s_voices) {
        if (!voice.active || voice.chunk == nullptr || voice.chunk->abuf == nullptr) continue;
        const Uint32 total = voice.chunk->alen;
        Uint32 copied = 0;
        while (copied < static_cast<Uint32>(len)) {
            if (voice.position >= total) {
                if (voice.loops == 0) {
                    voice.active = false;
                    break;
                }
                if (voice.loops > 0) voice.loops--;
                voice.position = 0;
            }
            const Uint32 remaining = total - voice.position;
            const Uint32 take = std::min<Uint32>(remaining, len - copied);
            SDL_MixAudioFormat(stream + copied, voice.chunk->abuf + voice.position,
                               s_format, take, voice.chunk->volume);
            voice.position += take;
            copied += take;
        }
    }
}

} // namespace

extern "C" {

const SDL_version *Mix_Linked_Version(void) {
    static SDL_version version{2, 8, 1};
    return &version;
}
int Mix_Init(int flags) { return flags; }
void Mix_Quit(void) {}
int Mix_OpenAudio(int frequency, Uint16 format, int channels, int chunksize) {
    Mix_CloseAudio();
    if (SDL_InitSubSystem(SDL_INIT_AUDIO) != 0) return -1;
    SDL_AudioSpec want{};
    want.freq = frequency;
    want.format = format;
    want.channels = static_cast<Uint8>(std::max(1, channels));
    want.samples = static_cast<Uint16>(chunksize > 0 ? chunksize : 2048);
    want.callback = audio_callback;
    SDL_AudioDeviceID device = SDL_OpenAudioDevice(nullptr, 0, &want, &s_spec, 0);
    if (device == 0) {
        SDL_SetError("Mix_OpenAudio: %s", SDL_GetError());
        return -1;
    }
    {
        std::lock_guard<std::mutex> lock(s_mutex);
        s_device = device;
        s_frequency = s_spec.freq;
        s_format = s_spec.format;
        s_channels = s_spec.channels;
        s_voices.assign(std::max(8, static_cast<int>(s_voices.size())), Voice{});
    }
    SDL_PauseAudioDevice(device, 0);
    return 0;
}
void Mix_CloseAudio(void) {
    // Do not close the device while holding s_mutex: SDL waits for the audio
    // callback, and the callback needs the same mutex.
    SDL_AudioDeviceID device = 0;
    {
        std::lock_guard<std::mutex> lock(s_mutex);
        s_music_hook = nullptr;
        s_music_hook_arg = nullptr;
        for (Voice &voice : s_voices) voice = Voice{};
        device = s_device;
        s_device = 0;
    }
    if (device != 0) SDL_CloseAudioDevice(device);
}
int Mix_QuerySpec(int *frequency, Uint16 *format, int *channels) {
    const bool open = s_device != 0;
    if (frequency) *frequency = s_frequency;
    if (format) *format = s_format;
    if (channels) *channels = s_channels;
    return open ? 1 : 0;
}
int Mix_AllocateChannels(int numchans) {
    if (numchans < 0) return static_cast<int>(s_voices.size());
    std::lock_guard<std::mutex> lock(s_mutex);
    s_voices.assign(std::max(1, numchans), Voice{});
    return static_cast<int>(s_voices.size());
}
Mix_Chunk *Mix_LoadWAV_RW(SDL_RWops *src, int freesrc) { return decode_chunk(src, freesrc); }
Mix_Music *Mix_LoadMUS(const char *file) {
    SDL_RWops *rw = file ? SDL_RWFromFile(file, "rb") : nullptr;
    return rw ? reinterpret_cast<Mix_Music *>(decode_chunk(rw, 1)) : nullptr;
}
Mix_Music *Mix_LoadMUS_RW(SDL_RWops *src, int freesrc) {
    return reinterpret_cast<Mix_Music *>(decode_chunk(src, freesrc));
}
void Mix_FreeChunk(Mix_Chunk *chunk) {
    if (chunk == nullptr) return;
    std::free(chunk->abuf);
    delete chunk;
}
void Mix_FreeMusic(Mix_Music *music) { Mix_FreeChunk(reinterpret_cast<Mix_Chunk *>(music)); }
int Mix_PlayChannel(int channel, Mix_Chunk *chunk, int loops) {
    if (chunk == nullptr) return -1;
    std::lock_guard<std::mutex> lock(s_mutex);
    if (channel < 0) {
        for (size_t i = 0; i < s_voices.size(); i++) {
            if (!s_voices[i].active) { channel = static_cast<int>(i); break; }
        }
    }
    if (channel < 0 || static_cast<size_t>(channel) >= s_voices.size()) return -1;
    s_voices[channel] = Voice{chunk, 0, loops, true};
    return channel;
}
int Mix_HaltChannel(int channel) {
    std::lock_guard<std::mutex> lock(s_mutex);
    if (channel < 0) {
        for (Voice &voice : s_voices) voice.active = false;
    } else if (static_cast<size_t>(channel) < s_voices.size()) {
        s_voices[channel].active = false;
    }
    return 0;
}
int Mix_Playing(int channel) {
    std::lock_guard<std::mutex> lock(s_mutex);
    if (channel < 0) {
        for (const Voice &voice : s_voices) if (voice.active) return 1;
        return 0;
    }
    return static_cast<size_t>(channel) < s_voices.size() && s_voices[channel].active;
}
int Mix_VolumeChunk(Mix_Chunk *chunk, int volume) {
    if (chunk == nullptr) return -1;
    const int previous = chunk->volume;
    if (volume >= 0) chunk->volume = static_cast<Uint8>(std::min(volume, MIX_MAX_VOLUME));
    return previous;
}
int Mix_PlayMusic(Mix_Music *music, int loops) {
    if (music == nullptr) return -1;
    std::lock_guard<std::mutex> lock(s_mutex);
    s_music = music;
    if (!s_voices.empty()) s_voices[0] = Voice{reinterpret_cast<Mix_Chunk *>(music), 0, loops, true};
    return 0;
}
int Mix_HaltMusic(void) {
    std::lock_guard<std::mutex> lock(s_mutex);
    s_music_hook = nullptr;
    s_music_hook_arg = nullptr;
    if (!s_voices.empty()) s_voices[0].active = false;
    s_music = nullptr;
    return 0;
}
int Mix_VolumeMusic(int volume) {
    const int previous = s_music_volume;
    if (volume >= 0) s_music_volume = std::clamp(volume, 0, MIX_MAX_VOLUME);
    return previous;
}
void Mix_HookMusic(void (*mix_func)(void *, Uint8 *, int), void *arg) {
    std::lock_guard<std::mutex> lock(s_mutex);
    s_music_hook = mix_func;
    s_music_hook_arg = arg;
}
int Mix_SetSoundFonts(const char *paths) { (void)paths; return 0; }
const char *Mix_GetSoundFonts(void) { return nullptr; }
const char *Mix_GetTimidityCfg(void) { return nullptr; }
} // extern "C"
