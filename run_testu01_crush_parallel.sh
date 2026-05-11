#!/usr/bin/env bash

set -u
set -o pipefail

BIN="target/release/rotorcipher_testu01"
TESTU01="./tools/testu01_stdin"

pids=()
outputs=()

for n in {00..09}; do
    meta="testu${n}-crush-new.md"
    out="Test_crush_${n}.txt"

    echo "Iniciando Crush ${n}"
    echo "  Meta:   ${meta}"
    echo "  Saída:  ${out}"
    echo

    (
        "$BIN" --meta "$meta" --quiet \
            | "$TESTU01" crush 2>&1 \
            | tee "$out"
    ) &

    pids+=("$!")
    outputs+=("$out")
done

echo
echo "Todos os testes Crush foram iniciados em paralelo."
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
    echo "Todos os testes Crush terminaram com sucesso."
else
    echo "Alguns testes falharam. Verifique os arquivos Test_crush_*.txt."
fi

exit "$failed"
