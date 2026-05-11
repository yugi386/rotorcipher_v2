# RotorCipher - Benchmark da cifra completa

## Método

Este benchmark mede a cifra completa de arquivos usando `RotorCipher::cifrar_arquivo`, incluindo inicialização da cifra, reserva da chave de HMAC, leitura do plaintext, XOR com o keystream, cálculo de HMAC-SHA3-512 sobre metadados autenticados e ciphertext, e gravação do arquivo `.enc` com tag de 64 bytes.
O tempo de geração do arquivo de entrada não entra na medição. O arquivo de entrada é gerado com o mesmo gerador determinístico usado pelo benchmark de ChaCha20-Poly1305/AES-256-GCM e sincronizado com `sync_all` antes do cronômetro.
Os tempos de cifragem e decifragem incluem a chamada de cifra/decifra e uma sincronização `sync_all` do respectivo arquivo de saída, para reduzir a transferência de custo de escrita entre uma medição e outra.
As unidades deste relatório usam base binária: `1 KB = 1024 bytes`, `1 MB = 1024 * 1024 bytes` e `1 GB = 1024 * 1024 * 1024 bytes`.

## Execução

- Comando recomendado: `cargo test --release --test full_cipher_benchmark -- --ignored --nocapture`.
- Perfil exigido: `release`.
- Diretório temporário de trabalho: `target/rotorcipher_full_cipher_benchmark/1778180614967`.
- Timestamp Unix do relatório em milissegundos: `1778180667035`.
- Sistema operacional: `linux`.
- Arquitetura: `x86_64`.
- Paralelismo disponível informado pelo sistema: `12` threads.
- Password aleatória usada no benchmark: `64` bytes.
- Password em hexadecimal: `ceeb68651db0d6c98f2e52be7d4a6eae07d8aaef395374c8aab60f753e1f982e801886be92aefad4d2c8113cea79f9502f6994dee9bcc295bf1b4d9c9489f2e0`.
- Salt aleatório usado no benchmark: `16` bytes.
- Salt em hexadecimal: `6344156289260f2051a37490f1bd357c`.
- Nonce aleatório usado no benchmark: `16` bytes.
- Nonce em hexadecimal: `2aa0116cf667a559a3e9c0876b12a88a`.

## Resultados

A Tabela 1 mostra o desempenho de cifragem e decifragem por tamanho de arquivo. `Plaintext` é o tamanho original do arquivo. `Ciphertext` inclui os 64 bytes iniciais da tag HMAC. `Decrypted` é o arquivo recuperado por `RotorCipher::decifrar_arquivo`. Os tempos medem separadamente `RotorCipher::cifrar_arquivo` e `RotorCipher::decifrar_arquivo`. As taxas são calculadas sobre o tamanho do plaintext, em MiB/s.
As colunas de caminho registram os nomes dos arquivos temporários usados durante a medição; por padrão, eles são removidos ao fim de cada linha do benchmark.

<table border="1" cellspacing="0" cellpadding="4" style="border-collapse: collapse; border: 1px solid #555; width: 100%;">
<thead>
<tr>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Tamanho</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Plaintext bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Ciphertext bytes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top; background-color: #f2f2f2; font-weight: 600;">Decrypted bytes</th>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">100 KB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102464</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">102400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.101213</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.095843</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.02</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_00.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_00.bin.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_00.bin.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">500 KB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512064</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">512000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.100974</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">4.84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.100799</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">4.84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_01.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_01.bin.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_01.bin.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">1 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048640</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1048576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.106537</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">9.39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.106900</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">9.35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_02.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_02.bin.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_02.bin.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">10 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">10485760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.232110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">43.08</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">0.241232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">41.45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_03.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_03.bin.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_03.bin.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">100 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857664</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">104857600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.490354</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">67.10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1.515477</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">65.99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_04.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_04.bin.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_04.bin.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">500 MB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288064</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">524288000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">7.943379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">62.95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">7.098284</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">70.44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_05.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_05.bin.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_05.bin.enc.dec</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">1 GB</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741888</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">1073741824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">13.349876</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">76.70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">13.602439</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right; vertical-align: top;">75.28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_06.bin</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_06.bin.enc</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left; vertical-align: top;">target/rotorcipher_full_cipher_benchmark/1778180614967/plain_06.bin.enc.dec</td>
</tr>
</tbody>
</table>
