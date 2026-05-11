#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "bbattery.h"
#include "unif01.h"

/*
 * TestU01 stdin harness for RotorCipher.
 *
 * Compile:
 *   gcc tools/testu01_stdin.c -o tools/testu01_stdin -ltestu01 -lprobdist -lmylib -lm
 *
 * Run:
 *   cargo run --release --bin rotorcipher_testu01 -- --meta testu01-run.md --quiet | ./tools/testu01_stdin crush
 *
 * The Rust process writes raw bytes to stdout. This harness consumes those bytes
 * from stdin and exposes them to TestU01 as 32-bit words. No giant intermediate
 * file is written to disk.
 */

static unsigned int rotorcipher_stdin_bits(void) {
    unsigned char bytes[4];
    size_t nread = fread(bytes, 1, sizeof(bytes), stdin);

    if (nread != sizeof(bytes)) {
        fprintf(stderr, "\nError: stdin ended before TestU01 finished consuming data.\n");
        exit(EXIT_FAILURE);
    }

    return ((unsigned int)bytes[0]) |
           ((unsigned int)bytes[1] << 8) |
           ((unsigned int)bytes[2] << 16) |
           ((unsigned int)bytes[3] << 24);
}

static void print_usage(const char *program) {
    fprintf(stderr, "Usage: generator | %s <small|crush|big>\n", program);
    fprintf(stderr, "Examples:\n");
    fprintf(stderr, "  cargo run --release --bin rotorcipher_testu01 -- --quiet | %s small\n", program);
    fprintf(stderr, "  cargo run --release --bin rotorcipher_testu01 -- --meta testu01-run.md --quiet | %s crush\n", program);
}

int main(int argc, char *argv[]) {
    unif01_Gen *gen;

    if (argc != 2) {
        print_usage(argv[0]);
        return EXIT_FAILURE;
    }

    gen = unif01_CreateExternGenBits("RotorCipher stdin stream", rotorcipher_stdin_bits);

    if (strcmp(argv[1], "small") == 0 || strcmp(argv[1], "smallcrush") == 0) {
        fprintf(stderr, "Starting TestU01 SmallCrush from stdin stream...\n");
        bbattery_SmallCrush(gen);
    } else if (strcmp(argv[1], "crush") == 0) {
        fprintf(stderr, "Starting TestU01 Crush from stdin stream...\n");
        bbattery_Crush(gen);
    } else if (strcmp(argv[1], "big") == 0 || strcmp(argv[1], "bigcrush") == 0) {
        fprintf(stderr, "Starting TestU01 BigCrush from stdin stream...\n");
        bbattery_BigCrush(gen);
    } else {
        fprintf(stderr, "Unknown battery: %s\n", argv[1]);
        print_usage(argv[0]);
        unif01_DeleteExternGenBits(gen);
        return EXIT_FAILURE;
    }

    unif01_DeleteExternGenBits(gen);
    return EXIT_SUCCESS;
}
