# ChaCha20-Poly1305 e AES-256-GCM - Benchmark de arquivos

## Metodo

Este benchmark mede cifragem e decifragem de arquivos usando `ChaCha20-Poly1305` e `AES-256-GCM`, para os mesmos tamanhos usados em `tests/full_cipher_benchmark.rs`.
Os arquivos sao processados em blocos de 1 MiB. Cada bloco usa um nonce unico de 96 bits formado por um prefixo aleatorio de 32 bits e pelo indice do bloco em 64 bits, e grava uma tag AEAD de 16 bytes logo apos o ciphertext do bloco.
O tempo de geracao do arquivo de entrada nao entra na medicao. O arquivo de entrada e gerado com o mesmo gerador deterministico usado pelo benchmark do RotorCipher e sincronizado com `sync_all` antes do cronometro.
Os tempos de cifragem e decifragem incluem a cifra/decifra e uma sincronizacao `sync_all` do respectivo arquivo de saida, para reduzir a transferencia de custo de escrita entre uma medicao e outra.
As unidades deste relatorio usam base binaria: `1 KB = 1024 bytes`, `1 MB = 1024 * 1024 bytes` e `1 GB = 1024 * 1024 * 1024 bytes`.

## Execucao

- Comando recomendado: `cargo test --release --test aead_cipher_benchmark -- --ignored --nocapture`.
- Perfil exigido: `release`.
- Diretorio temporario de trabalho: `target/rotorcipher_aead_cipher_benchmark/1778180585493`.
- Timestamp Unix do relatorio em milissegundos: `1778180611393`.
- Sistema operacional: `linux`.
- Arquitetura: `x86_64`.
- Paralelismo disponivel informado pelo sistema: `12` threads.
- Chave AES-256-GCM: `32` bytes.
- Chave AES-256-GCM em hexadecimal: `a6c1c153437027dbfdb48c80ec21b813eeac58c77222179cac99f58d32dc592e`.
- Prefixo de nonce AES-256-GCM em hexadecimal: `6d24415a`.
- Chave ChaCha20-Poly1305: `32` bytes.
- Chave ChaCha20-Poly1305 em hexadecimal: `4a710ffe6260b6de8a9724e96ec865124bcc770f28585df811d79e1d1dfbe025`.
- Prefixo de nonce ChaCha20-Poly1305 em hexadecimal: `093eba23`.

## Resultados

A Tabela 1 agrupa os dois algoritmos para comparacao direta. `Ciphertext` inclui uma tag de 16 bytes por bloco de ate 1 MiB. As taxas sao calculadas sobre o tamanho do plaintext, em MiB/s.

<table border="1" cellspacing="0" cellpadding="4" style="border-collapse: collapse; border: 1px solid #555; width: 100%;">
<thead>
<tr>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Algoritmo</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Tamanho</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Plaintext bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Ciphertext bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Decrypted bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Blocos</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Tempo cif. (s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Taxa cif. (MiB/s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Tempo dec. (s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Taxa dec. (MiB/s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Arquivo de entrada</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Arquivo cifrado</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Arquivo decifrado</th>
</tr>
</thead>
<tbody>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">100 KB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102416</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.004217</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">23.16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.004640</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">21.05</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">100 KB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102416</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.004909</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">19.89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.005022</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">19.45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">500 KB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512016</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007543</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">64.74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007916</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">61.68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">500 KB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512016</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007167</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">68.13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.008675</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">56.29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">1 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048592</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007691</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">130.02</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.009536</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104.86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">1 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048592</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007877</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">126.95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007705</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">129.79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">10 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485920</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.033331</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">300.02</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.034611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">288.93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">10 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485920</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.033995</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">294.16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.036012</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">277.69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">100 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104859200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.295423</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">338.50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.299066</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">334.37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">100 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104859200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.294896</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">339.10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.301608</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">331.56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">500 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524296000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.503896</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">332.47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.477320</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">338.45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">500 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524296000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.423219</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">351.32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.411124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">354.33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">1 GB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073758208</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1024</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">2.597393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">394.24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">3.529766</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">290.10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">1 GB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073758208</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1024</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">3.266653</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">313.47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">3.090943</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">331.29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin.aes256gcm.enc.dec</td>
</tr>
</tbody>
</table>

### ChaCha20-Poly1305

Tabela com os tempos de cifragem e decifragem para `ChaCha20-Poly1305` nos mesmos tamanhos de arquivo.

<table border="1" cellspacing="0" cellpadding="4" style="border-collapse: collapse; border: 1px solid #555; width: 100%;">
<thead>
<tr>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Algoritmo</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Tamanho</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Plaintext bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Ciphertext bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Decrypted bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Blocos</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Tempo cif. (s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Taxa cif. (MiB/s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Tempo dec. (s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Taxa dec. (MiB/s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Arquivo de entrada</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Arquivo cifrado</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Arquivo decifrado</th>
</tr>
</thead>
<tbody>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">100 KB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102416</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.004217</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">23.16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.004640</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">21.05</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">500 KB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512016</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007543</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">64.74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007916</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">61.68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">1 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048592</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007691</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">130.02</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.009536</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104.86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">10 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485920</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.033331</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">300.02</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.034611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">288.93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">100 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104859200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.295423</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">338.50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.299066</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">334.37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">500 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524296000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.503896</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">332.47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.477320</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">338.45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin.chacha20poly1305.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">ChaCha20-Poly1305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">1 GB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073758208</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1024</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">2.597393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">394.24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">3.529766</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">290.10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin.chacha20poly1305.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin.chacha20poly1305.enc.dec</td>
</tr>
</tbody>
</table>

### AES-256-GCM

Tabela com os tempos de cifragem e decifragem para `AES-256-GCM` nos mesmos tamanhos de arquivo.

<table border="1" cellspacing="0" cellpadding="4" style="border-collapse: collapse; border: 1px solid #555; width: 100%;">
<thead>
<tr>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Algoritmo</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Tamanho</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Plaintext bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Ciphertext bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Decrypted bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Blocos</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Tempo cif. (s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Taxa cif. (MiB/s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Tempo dec. (s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Taxa dec. (MiB/s)</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Arquivo de entrada</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Arquivo cifrado</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Arquivo decifrado</th>
</tr>
</thead>
<tbody>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">100 KB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102416</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.004909</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">19.89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.005022</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">19.45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_00.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">500 KB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512016</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007167</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">68.13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.008675</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">56.29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_01.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">1 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048592</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007877</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">126.95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.007705</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">129.79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_02.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">10 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485920</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.033995</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">294.16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.036012</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">277.69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_03.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">100 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104859200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.294896</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">339.10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.301608</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">331.56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_04.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">500 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524296000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.423219</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">351.32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.411124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">354.33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_05.bin.aes256gcm.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">AES-256-GCM</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">1 GB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073758208</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1024</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">3.266653</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">313.47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">3.090943</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">331.29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin.aes256gcm.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_aead_cipher_benchmark/1778180585493/plain_06.bin.aes256gcm.enc.dec</td>
</tr>
</tbody>
</table>
