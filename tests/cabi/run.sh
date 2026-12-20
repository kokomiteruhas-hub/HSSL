#!/bin/sh
# Linux/macOS: kompilasi uji C terhadap library hasil build dan jalankan. Pemakaian: tests/cabi/run.sh [dir_library]
set -e
LIB=${1:-target/release}
OUT=$(mktemp -d)
gcc -Wall -Wextra -O1 -Iadapters/generic tests/cabi/cabi_test.c -L"$LIB" -lhsl_api -lpthread -o "$OUT/cabi_test"
cd "$OUT" && LD_LIBRARY_PATH="$OLDPWD/$LIB:$LD_LIBRARY_PATH" DYLD_LIBRARY_PATH="$OLDPWD/$LIB:$DYLD_LIBRARY_PATH" ./cabi_test
