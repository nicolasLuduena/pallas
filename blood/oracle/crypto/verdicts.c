/* Reads `label message key signature` lines and appends the verdicts of the nodes' own verifiers, 1 or 0:
 * libsodium (cardano-base's DSIGN) and donna (cryptonite, later crypton 1.1: Byron witnesses).
 * Both Haskell wrappers refuse a key or signature of the wrong length before calling C. */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sodium.h>

int cryptonite_ed25519_sign_open(const unsigned char *m, size_t n, const unsigned char *pk, const unsigned char *rs);
int crypton_ed25519_sign_open(const unsigned char *m, size_t n, const unsigned char *pk, const unsigned char *rs);

static size_t unhex(const char *s, unsigned char *out) {
    size_t n = 0;
    if (strcmp(s, "-") == 0) return 0;
    for (; s[0] && s[1]; s += 2) {
        unsigned v;
        sscanf(s, "%2x", &v);
        out[n++] = (unsigned char) v;
    }
    return n;
}

int main(void) {
    static char label[256], message[8192], key[1024], sig[1024];
    static unsigned char m[4096], k[512], s[512];
    if (sodium_init() < 0) return 1;
    while (scanf("%255s %8191s %1023s %1023s", label, message, key, sig) == 4) {
        size_t n = unhex(message, m);
        int sized = unhex(key, k) == 32;
        sized &= unhex(sig, s) == 64;
        int sodium = sized && crypto_sign_ed25519_verify_detached(s, m, n, k) == 0;
        int old = sized && cryptonite_ed25519_sign_open(m, n, k, s) == 0;
        int new = sized && crypton_ed25519_sign_open(m, n, k, s) == 0;
        if (old != new) {
            fprintf(stderr, "cryptonite and crypton differ on %s\n", label);
            return 1;
        }
        printf("%s %s %s %s %d %d\n", label, message, key, sig, sodium, old);
    }
    return 0;
}
