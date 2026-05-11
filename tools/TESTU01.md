# RotorCipher com TestU01 via stream

Para `Crush` e `BigCrush`, gerar arquivos fisicos enormes fica caro em disco e pode se tornar
inviavel. A melhor alternativa e usar um pipe: o RotorCipher escreve bytes brutos em `stdout`,
e o harness C entrega esses bytes para a TestU01 como palavras de 32 bits.

## Compilar

```bash
cargo build --release --bin rotorcipher_testu01
gcc tools/testu01_stdin.c -o tools/testu01_stdin -ltestu01 -lprobdist -lmylib -lm
```

## Rodar

```bash
target/release/rotorcipher_testu01 --meta testu01-small.md --show-params --quiet | ./tools/testu01_stdin small
target/release/rotorcipher_testu01 --meta testu01-crush.md --show-params --quiet | ./tools/testu01_stdin crush
target/release/rotorcipher_testu01 --meta testu01-bigcrush.md --show-params --quiet | ./tools/testu01_stdin big
```

`--show-params` imprime password, nonce e salt em `stderr`, para voce ver os parametros usados
na avaliacao. `--quiet` evita o bloco completo de metadados em `stderr`; o `stdout` sempre contem
somente bytes brutos. Use `--meta` para gravar password, salt e nonce em um arquivo reproduzivel.

## Reproduzir uma execucao

Copie os valores do arquivo de metadados e rode:

```bash
target/release/rotorcipher_testu01 \
  --password-hex <PASSWORD_HEX> \
  --salt-hex <SALT_HEX> \
  --nonce-hex <NONCE_HEX> \
  --show-params \
  --quiet | ./tools/testu01_stdin crush
```

## Debug com tamanho finito

Para testar o gerador sem TestU01:

```bash
target/release/rotorcipher_testu01 --bytes 4096 --quiet | wc -c
```

Para gerar um arquivo pequeno ainda compativel com baterias baseadas em arquivo:

```bash
target/release/rotorcipher_testu01 --bytes 12582912 --meta stream-file.md --quiet > RC000000.BIN
```
