#!/usr/bin/env bash

set -u
set -o pipefail

BIN="target/release/rotorcipher_testu01"
META="dieharder.md"

pids=()
outputs=()

for n in 00 01 02 03 04 05 06 07 08 09; do
    out="dieharder_${n}.txt"

    echo "Iniciando teste ${n} -> ${out}"

    "$BIN" --meta "$META" --show-params --quiet \
        | dieharder -a -g 200 > "$out" 2> "dieharder_${n}.err" &

    pids+=("$!")
    outputs+=("$out")
done

echo
echo "Todos os testes foram iniciados em paralelo."
echo "Aguardando finalização..."
echo

failed=0

for i in "${!pids[@]}"; do
    pid="${pids[$i]}"
    out="${outputs[$i]}"

    if wait "$pid"; then
        echo "OK: ${out}"
    else
        echo "ERRO: ${out}"
        failed=1
    fi
done

echo

if [ "$failed" -eq 0 ]; then
    echo "Todos os testes terminaram com sucesso."
else
    echo "Alguns testes falharam. Verifique os arquivos .err."
fi

exit "$failed"
