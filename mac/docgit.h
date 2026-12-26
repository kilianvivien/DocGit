// The desktop host, as built by `cargo build -p docgit-desktop`. See desktop/src/abi.rs.
#include <stddef.h>
#include <stdint.h>

typedef struct Desk Desk;

Desk *_Nullable docgit_open(const uint8_t *_Nonnull folder, size_t length);
uint8_t *_Nonnull docgit_call(Desk *_Nonnull desk, uint64_t window,
                              const uint8_t *_Nonnull message, size_t length,
                              const uint8_t *_Nullable path, size_t path_length,
                              size_t *_Nonnull out);
uint8_t *_Nonnull docgit_arrivals(Desk *_Nonnull desk, size_t *_Nonnull out);
void docgit_restart(const Desk *_Nonnull desk);
void docgit_update(const uint8_t *_Nonnull folder, size_t length);
void docgit_leave(Desk *_Nonnull desk, uint64_t window);
void docgit_free(uint8_t *_Nonnull data, size_t length);
