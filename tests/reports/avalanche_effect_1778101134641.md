# RotorCipher - Avalanche effect report

## Method

- Tentativas (`trials`): `100` amostras pseudoaleatórias de password.
- Tamanho da password: `64` bytes (`512` bits).
- Perturbação: um único bit da password `A` é invertido antes do Argon2id para criar a password `B`.
- Seleção do bit: `(trial * 73 + 19) mod 512` com numeração MSB-first.
- Gerador de password: SHAKE256 com domínio `ROTORCIPHER-AVALANCHE-PASSWORD-V2`, seed aleatória do relatório e número da tentativa.
- Seed aleatória das passwords: `4f78802cdaa578497393bbe4ad9d86d17df4c8d304b6ee91f30b464f4ee9e36a`.
- Salt aleatório do relatório: `61f4a79c6e555e560d31047eca30bd32`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Nonce aleatório do relatório: `1e35e9adf4136104ad43c6af34ec0e0c`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Saída fixa comparada depois do SHAKE256 final: `1024` bytes (`8192` bits).
- Timestamp usado no nome do arquivo: `1778101134641`.
- Arquivo gerado: `tests/reports/avalanche_effect_1778101134641.md`.

## Global summary

Esta seção resume todas as tentativas do teste de avalanche. Em cada tentativa, a password `A` é comparada com a password `B`, que difere em apenas um bit antes do Argon2id. Valores próximos de 50% indicam que a mudança de um bit se espalhou de forma ampla pelo material derivado.

**Parâmetros avaliados:** `Seed diff` mede a diferença na seed de 512 bits gerada pelo Argon2id; `Rotor data diff` mede a diferença global nos bytes internos dos rotores; `Output diff` mede a diferença no bloco final de keystream de 1024 bytes.

**Colunas da tabela:** `Metric` é a métrica medida; `Mean` é a média entre as tentativas; `Stddev` é o desvio padrão; `Min` é o menor valor observado; `Max` é o maior valor observado.

<table border="1" cellspacing="0" cellpadding="4" style="border-collapse: collapse; border: 1px solid #555; width: 100%;">
<thead>
<tr>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; background-color: #f2f2f2; font-weight: 600;">Metric</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Mean</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Stddev</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Min</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Max</th>
</tr>
</thead>
<tbody>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Seed diff bits</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257.5800</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10.9756</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Seed diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.3086</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2.1437</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45.8984</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55.2734</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Rotor data diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0015</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.0293</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9327</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0916</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff bits</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4095.9800</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39.6348</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4006.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4182.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9998</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.4838</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48.9014</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51.0498</td>
</tr>
</tbody>
</table>

## Per-rotor aggregate

Esta seção agrega os resultados por rotor, considerando os cinco rotores separadamente. `A` é a máquina gerada com a password original da tentativa; `B` é a máquina gerada com a password de um bit invertido, usando o mesmo salt e o mesmo nonce daquela execução.

**Parâmetros avaliados:** diferença percentual dos bytes internos do rotor, quantidade de vetores/subrotores, tamanho total em bytes, mudanças de quantidade, mudanças de comprimento e mudanças de cursor.

**Colunas da tabela:** `Rotor` é o índice do rotor; `Data diff % mean` é a média da porcentagem de bits diferentes nos dados do rotor; `Data diff % min-max` mostra menor e maior porcentagem observada; `Avg vecs A->B` mostra a média de vetores em `A` e em `B`; `Avg bytes A->B` mostra a média de bytes internos em `A` e em `B`; `Vec count changed` conta em quantas tentativas a quantidade de vetores mudou; `Byte count changed` conta em quantas tentativas o tamanho em bytes mudou; `Avg changed vectors` é a média de vetores com alguma alteração; `Avg length changes` é a média de vetores cujo comprimento mudou; `Avg cursor changes` é a média de vetores cujo cursor mudou.

<table border="1" cellspacing="0" cellpadding="4" style="border-collapse: collapse; border: 1px solid #555; width: 100%;">
<thead>
<tr>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Rotor</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Data diff % mean</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Data diff % min-max</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Avg vecs A-&gt;B</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Avg bytes A-&gt;B</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Vec count changed</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Byte count changed</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Avg changed vectors</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Avg length changes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Avg cursor changes</th>
</tr>
</thead>
<tbody>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9951</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8464-50.2190</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25.82-&gt;24.72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67820.42-&gt;66247.84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.88</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0101</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8436-50.1570</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.25-&gt;23.84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65689.15-&gt;63905.92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0064</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7938-50.1552</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25.22-&gt;24.70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67857.92-&gt;66213.82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.75</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9983</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8179-50.1921</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.23-&gt;24.30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64116.77-&gt;66002.34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.02</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.00</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.01</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0035</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8584-50.2046</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.91-&gt;24.63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65568.67-&gt;66162.21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.38</td>
</tr>
</tbody>
</table>

## Output Hamming-distance histogram

Esta seção mostra a distribuição da distância de Hamming da saída final. A distância de Hamming é a quantidade de bits diferentes entre a saída de `A` e a saída de `B`; para uma saída de 8192 bits, o comportamento esperado em um bom efeito avalanche fica concentrado perto de 4096 bits.

**Parâmetros avaliados:** cada tentativa contribui com uma distância de Hamming da saída final, agrupada em faixas de 64 bits para facilitar a leitura.

**Colunas da tabela:** `Bits range` é a faixa inclusiva de bits diferentes observados; `Trials` é a quantidade de tentativas que caíram naquela faixa.

<table border="1" cellspacing="0" cellpadding="4" style="border-collapse: collapse; border: 1px solid #555; width: 100%;">
<thead>
<tr>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Bits range</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Trials</th>
</tr>
</thead>
<tbody>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3968-4031</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4032-4095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096-4159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160-4223</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
</tr>
</tbody>
</table>

## Per-trial summary

Esta seção lista cada tentativa individualmente para permitir auditoria dos valores agregados.

**Colunas da tabela:** `Trial` é o índice da tentativa; `Flipped bit` é o bit invertido na password; `Seed diff` é a distância de Hamming na seed Argon2id; `Rotor data diff` é a distância global nos dados dos rotores; `Output diff` é a distância no bloco final; `Total vecs A->B` compara o total de vetores de `A` e `B`; `Total bytes A->B` compara o total de bytes internos de `A` e `B`.

<table border="1" cellspacing="0" cellpadding="4" style="border-collapse: collapse; border: 1px solid #555; width: 100%;">
<thead>
<tr>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Trial</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Flipped bit</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Seed diff</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Rotor data diff</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Output diff</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Total vecs A-&gt;B</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Total bytes A-&gt;B</th>
</tr>
</thead>
<tbody>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">976659 (50.0375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4126 (50.3662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252194-&gt;305451</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1360645 (50.0006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4058 (49.5361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">386588-&gt;340157</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1082499 (50.0175%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4065 (49.6216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283070-&gt;342919</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1095402 (49.9461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;103</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344501-&gt;279361</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1265936 (50.0128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4130 (50.4150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339251-&gt;363577</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">981654 (49.9767%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4100 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286092-&gt;267180</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">457</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1077750 (50.0161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4134 (50.4639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316152-&gt;355302</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1076356 (49.9820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4043 (49.3530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304157-&gt;309843</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1227560 (50.0181%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4065 (49.6216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">366399-&gt;332025</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1092853 (49.9655%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307718-&gt;298908</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1085236 (49.9663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4158 (50.7568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292548-&gt;351241</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1051736 (49.9977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4139 (50.5249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281516-&gt;299854</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1168600 (50.0916%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4123 (50.3296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">385323-&gt;292477</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237 (46.2891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1156519 (49.9960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4107 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">354242-&gt;318063</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1232796 (50.0026%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4063 (49.5972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">366734-&gt;308183</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1127458 (49.9540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4105 (50.1099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355761-&gt;305540</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278 (54.2969%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1254784 (50.0113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4082 (49.8291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;147</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">358564-&gt;384989</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1191359 (50.0835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4020 (49.0723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337973-&gt;310168</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1080525 (49.9938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4065 (49.6216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315058-&gt;322846</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275 (53.7109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1139967 (50.0012%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4151 (50.6714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284985-&gt;375076</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1121100 (50.0221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4073 (49.7192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322507-&gt;347015</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1031444 (49.9551%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4120 (50.2930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268432-&gt;335326</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1281654 (49.9820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4153 (50.6958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326830-&gt;342292</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1248456 (49.9893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4149 (50.6470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">388198-&gt;312181</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1226992 (49.9852%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4137 (50.5005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">328556-&gt;330486</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1166993 (49.9886%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4142 (50.5615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311602-&gt;334873</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1172671 (50.0145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4006 (48.9014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294159-&gt;355634</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275 (53.7109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1214428 (49.9653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4040 (49.3164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">352201-&gt;391946</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1274006 (49.9946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4100 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377744-&gt;333300</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1051329 (49.9841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4162 (50.8057%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275635-&gt;294456</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1165047 (49.9970%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4064 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340520-&gt;328268</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1177103 (49.9730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4126 (50.3662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329969-&gt;333537</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1220887 (50.0347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4075 (49.7437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327582-&gt;318228</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">993893 (50.0377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4100 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314810-&gt;303182</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276 (53.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">990927 (49.9564%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4107 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290211-&gt;296661</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1027387 (50.0155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4125 (50.3540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279088-&gt;309210</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1033044 (49.9747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295952-&gt;270113</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1234050 (49.9981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4121 (50.3052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318151-&gt;336819</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1348057 (49.9883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4039 (49.3042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375429-&gt;353216</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1097994 (50.0001%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4057 (49.5239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288651-&gt;374729</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272 (53.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1155162 (49.9989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">333512-&gt;353201</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1170086 (50.0346%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">356273-&gt;313082</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1234563 (49.9953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4109 (50.1587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341034-&gt;329437</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1144513 (50.0394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4073 (49.7192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332841-&gt;301103</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238 (46.4844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1033165 (49.9826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4054 (49.4873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293140-&gt;347994</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1274454 (50.0020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4072 (49.7070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">362645-&gt;333849</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1273193 (50.0143%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4106 (50.1221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332896-&gt;388999</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1133927 (50.0141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4127 (50.3784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351122-&gt;312758</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">451</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1157268 (50.0003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4134 (50.4639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327746-&gt;341521</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1339706 (49.9892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4063 (49.5972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380538-&gt;366259</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1257947 (49.9876%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4128 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344482-&gt;370674</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1344174 (50.0154%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4072 (49.7070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">388408-&gt;343910</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1207241 (49.9719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4137 (50.5005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337718-&gt;328187</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240 (46.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1141707 (49.9593%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4113 (50.2075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339654-&gt;330612</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238 (46.4844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1162049 (49.9734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315313-&gt;368906</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1113372 (50.0086%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4146 (50.6104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282482-&gt;346492</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1199746 (50.0254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4134 (50.4639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">352747-&gt;310965</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1265677 (50.0060%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4036 (49.2676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;140</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316381-&gt;394898</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1291553 (50.0086%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4157 (50.7446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">401790-&gt;322833</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1002402 (50.0149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4051 (49.4507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324176-&gt;312183</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1197711 (50.0137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4116 (50.2441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355936-&gt;328544</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1081996 (49.9976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4043 (49.3530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319305-&gt;314363</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1175360 (49.9862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4093 (49.9634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326261-&gt;353026</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237 (46.2891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1077870 (49.9969%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353408-&gt;289379</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1118299 (49.9916%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4125 (50.3540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286857-&gt;328946</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">929072 (50.0226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4104 (50.0977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253699-&gt;308010</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1220949 (50.0427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4057 (49.5239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319893-&gt;334265</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1015849 (50.0028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4072 (49.7070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336010-&gt;307804</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1032882 (50.0005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4113 (50.2075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291489-&gt;309385</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275 (53.7109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1162598 (50.0331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4179 (51.0132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327514-&gt;337422</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1360053 (49.9878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4172 (50.9277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">365881-&gt;368246</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1301116 (50.0177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4118 (50.2686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330494-&gt;369015</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274 (53.5156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1203588 (50.0376%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4125 (50.3540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">363270-&gt;302849</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235 (45.8984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1124140 (50.0109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4136 (50.4883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327154-&gt;291014</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1322155 (50.0171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4067 (49.6460%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335707-&gt;374525</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1190467 (49.9471%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4094 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331154-&gt;330288</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">447</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283 (55.2734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1310682 (49.9841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4103 (50.0854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">362149-&gt;333928</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">956076 (49.9407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4042 (49.3408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290789-&gt;313846</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1335971 (49.9775%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">368182-&gt;359356</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269 (52.5391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1346197 (50.0168%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4060 (49.5605%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140-&gt;141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353278-&gt;357489</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1165369 (50.0347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4034 (49.2432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">366223-&gt;319081</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279 (54.4922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1006846 (49.9394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4094 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340483-&gt;280866</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1257422 (49.9920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4072 (49.7070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">352607-&gt;357454</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1145484 (50.0108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4034 (49.2432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359922-&gt;317067</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1280026 (49.9327%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4113 (50.2075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361774-&gt;353329</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1228618 (50.0208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4065 (49.6216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">364300-&gt;337374</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281 (54.8828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1178451 (50.0088%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4128 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">405577-&gt;322472</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1050790 (50.0169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4182 (51.0498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271758-&gt;307114</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276 (53.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1164430 (49.9936%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4051 (49.4507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317265-&gt;320367</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">955380 (50.0029%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326730-&gt;268576</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1135796 (50.0197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4069 (49.6704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311855-&gt;294295</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1128266 (49.9861%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;103</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330810-&gt;290387</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1294853 (50.0630%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323306-&gt;395599</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1223696 (50.0263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4125 (50.3540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324887-&gt;319195</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1021139 (50.0810%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4090 (49.9268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361266-&gt;275826</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1137009 (50.0136%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4056 (49.5117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330564-&gt;311978</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1148710 (50.0281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4139 (50.5249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">352799-&gt;287016</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1238743 (50.0046%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4017 (49.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330788-&gt;320803</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1227120 (49.9513%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4154 (50.7080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334936-&gt;358432</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1139261 (50.0324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4053 (49.4751%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299062-&gt;321787</td>
</tr>
</tbody>
</table>

## Per-trial rotor details

Esta seção detalha cada rotor dentro de cada tentativa, útil para verificar onde a mudança apareceu na estrutura interna.

**Colunas da tabela:** `Trial` é a tentativa; `Rotor` é o índice do rotor; `Vecs A->B` compara a quantidade de vetores; `Bytes A->B` compara o tamanho interno; `Data diff` mostra bits diferentes sobre bits comparados nos dados do rotor; `Subrotor diff` mostra bits diferentes nos segmentos comuns dos vetores; `Changed vectors` lista os vetores alterados; `Len changes` lista vetores com mudança de comprimento; `Cursor changes` lista vetores com mudança de cursor.

<table border="1" cellspacing="0" cellpadding="4" style="border-collapse: collapse; border: 1px solid #555; width: 100%;">
<thead>
<tr>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Trial</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Rotor</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Vecs A-&gt;B</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Bytes A-&gt;B</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Data diff</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: right; background-color: #f2f2f2; font-weight: 600;">Subrotor diff</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; background-color: #f2f2f2; font-weight: 600;">Changed vectors</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; background-color: #f2f2f2; font-weight: 600;">Len changes</th>
<th style="border: 1px solid #555; padding: 4px 8px; text-align: left; background-color: #f2f2f2; font-weight: 600;">Cursor changes</th>
</tr>
</thead>
<tbody>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48835-&gt;40623</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162759 / 324984 (50.0822%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121275 / 242408 (50.0293%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53935-&gt;61308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215286 / 431480 (49.8948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148691 / 296904 (50.0805%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52859-&gt;87167</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211437 / 422872 (50.0002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137307 / 275416 (49.8544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50650-&gt;57237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203052 / 405200 (50.1115%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141424 / 282720 (50.0226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45915-&gt;59116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184125 / 367320 (50.1266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139742 / 280216 (49.8694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83389-&gt;63169</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252387 / 505352 (49.9428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172656 / 344760 (50.0801%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76955-&gt;61467</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246272 / 491736 (50.0822%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168082 / 336536 (49.9447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72989-&gt;68317</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273571 / 546536 (50.0554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174563 / 348952 (50.0249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69097-&gt;66951</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268060 / 535608 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199333 / 398248 (50.0525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84158-&gt;80253</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320355 / 642024 (49.8977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209859 / 418792 (50.1106%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51921-&gt;92358</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207751 / 415368 (50.0161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170269 / 340888 (49.9487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67178-&gt;78092</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268472 / 537424 (49.9553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191551 / 384240 (49.8519%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47831-&gt;53308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191415 / 382648 (50.0238%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135480 / 271208 (49.9543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75180-&gt;62640</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250715 / 501120 (50.0309%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131992 / 263504 (50.0911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40960-&gt;56521</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164146 / 327680 (50.0934%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123049 / 245328 (50.1569%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85059-&gt;60795</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242769 / 486360 (49.9155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149195 / 298680 (49.9515%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57173-&gt;62388</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228524 / 457384 (49.9633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150037 / 299960 (50.0190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63475-&gt;48745</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194835 / 389960 (49.9628%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141818 / 283528 (50.0190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72227-&gt;52751</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210456 / 422008 (49.8701%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146265 / 292600 (49.9880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66567-&gt;54682</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218818 / 437456 (50.0206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146298 / 292288 (50.0527%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49188-&gt;62539</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197065 / 393504 (50.0795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147605 / 295168 (50.0071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77820-&gt;61422</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245399 / 491376 (49.9412%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168421 / 336496 (50.0514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63780-&gt;86263</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254866 / 510240 (49.9502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188657 / 376480 (50.1108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71164-&gt;82504</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284914 / 569312 (50.0453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189716 / 379568 (49.9821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77299-&gt;70849</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283692 / 566792 (50.0522%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195784 / 392344 (49.9011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61092-&gt;76264</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244478 / 488736 (50.0225%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173316 / 346720 (49.9873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50058-&gt;39441</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157693 / 315528 (49.9775%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108566 / 216696 (50.1006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46392-&gt;52872</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185477 / 371136 (49.9755%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147620 / 294912 (50.0556%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53094-&gt;51930</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207367 / 415440 (49.9150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133378 / 267008 (49.9528%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75456-&gt;46673</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186639 / 373384 (49.9858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111675 / 223048 (50.0677%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-6, 8-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68554-&gt;61698</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247397 / 493584 (50.1226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177084 / 355328 (49.8368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85868-&gt;45923</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184046 / 367384 (50.0964%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151216 / 301832 (50.0994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53004-&gt;102110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212375 / 424032 (50.0847%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164466 / 328448 (50.0737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64664-&gt;80144</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257867 / 517312 (49.8475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212159 / 422736 (50.1871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44062-&gt;65427</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176065 / 352496 (49.9481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142218 / 284520 (49.9852%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91328-&gt;73361</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293204 / 586888 (49.9591%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232947 / 466392 (49.9466%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44767-&gt;67786</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178771 / 358136 (49.9171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136679 / 273304 (50.0099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70911-&gt;58517</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234072 / 468136 (50.0009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162692 / 325176 (50.0320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58293-&gt;53683</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214909 / 429464 (50.0412%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133414 / 266728 (50.0187%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38858-&gt;56496</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155400 / 310864 (49.9897%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113290 / 225904 (50.1496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69968-&gt;72597</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279490 / 559744 (49.9318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201162 / 403280 (49.8815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54857-&gt;74181</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219676 / 438856 (50.0565%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151879 / 304088 (49.9457%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80297-&gt;83590</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321355 / 642376 (50.0260%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223356 / 446936 (49.9749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71891-&gt;63013</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252418 / 504104 (50.0726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160834 / 321864 (49.9696%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89386-&gt;38644</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154621 / 309152 (50.0146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122503 / 244976 (50.0061%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59603-&gt;56115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224063 / 448920 (49.9116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141542 / 283112 (49.9951%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58710-&gt;52826</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211634 / 422608 (50.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129601 / 259328 (49.9757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82705-&gt;57761</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230091 / 462088 (49.7938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184439 / 369960 (49.8538%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59981-&gt;85404</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240184 / 479848 (50.0542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207113 / 414168 (50.0070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46719-&gt;46802</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186881 / 373752 (50.0013%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105560 / 211256 (49.9678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78298-&gt;65985</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263366 / 527880 (49.8913%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163199 / 327432 (49.8421%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52973-&gt;44230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177085 / 353840 (50.0466%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144886 / 289424 (50.0601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51359-&gt;94270</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205018 / 410872 (49.8983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160800 / 321128 (50.0735%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56417-&gt;62900</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226185 / 451336 (50.1145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148716 / 297048 (50.0646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53501-&gt;83856</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213582 / 428008 (49.9014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162767 / 326408 (49.8661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72310-&gt;77689</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289426 / 578480 (50.0322%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188117 / 376288 (49.9928%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-10, 12-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49788-&gt;81317</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198627 / 398304 (49.8682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135629 / 271584 (49.9400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50026-&gt;47642</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190433 / 381136 (49.9646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120882 / 242320 (49.8853%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52492-&gt;43446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174132 / 347568 (50.1001%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142042 / 284368 (49.9501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56900-&gt;49760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199118 / 398080 (50.0196%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114215 / 228144 (50.0627%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93460-&gt;62752</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250998 / 502016 (49.9980%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195669 / 393312 (49.7491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61152-&gt;42678</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170874 / 341424 (50.0474%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126684 / 253248 (50.0237%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89386-&gt;63135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252804 / 505080 (50.0523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189654 / 379224 (50.0111%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77829-&gt;78690</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312512 / 622632 (50.1921%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203090 / 405592 (50.0725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63496-&gt;45222</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181412 / 361776 (50.1448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107826 / 215552 (50.0232%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77320-&gt;73066</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291817 / 584528 (49.9235%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185760 / 371536 (49.9978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44791-&gt;73701</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179691 / 358328 (50.1471%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95743 / 191672 (49.9515%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70114-&gt;47522</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190499 / 380176 (50.1081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134855 / 269504 (50.0382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88220-&gt;67484</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269326 / 539872 (49.8870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179025 / 359200 (49.8399%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73797-&gt;56290</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225186 / 450320 (50.0058%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136525 / 273200 (49.9725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77086-&gt;62192</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248649 / 497536 (49.9761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166651 / 333744 (49.9338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73606-&gt;71480</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285917 / 571840 (49.9995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166763 / 332864 (50.0994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70980-&gt;51834</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207582 / 414672 (50.0593%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137376 / 274240 (50.0933%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79831-&gt;64174</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256342 / 513392 (49.9310%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200737 / 400432 (50.1301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65231-&gt;58503</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234306 / 468024 (50.0628%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133795 / 268024 (49.9190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79719-&gt;38268</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152891 / 306144 (49.9409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76004 / 151904 (50.0342%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67661-&gt;46605</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186358 / 372840 (49.9834%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149950 / 299608 (50.0487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65938-&gt;84674</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263774 / 527504 (50.0042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174167 / 348144 (50.0273%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63656-&gt;52526</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210090 / 420208 (49.9967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144193 / 288128 (50.0448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78787-&gt;83467</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314345 / 630296 (49.8726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221111 / 442152 (50.0079%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18, 20-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62064-&gt;75675</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248269 / 496512 (50.0026%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153930 / 307568 (50.0475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100012-&gt;55073</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220324 / 440584 (50.0073%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159336 / 318776 (49.9837%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78722-&gt;103776</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314787 / 629776 (49.9840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258769 / 518208 (49.9354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52242-&gt;79554</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209674 / 417936 (50.1689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150005 / 300144 (49.9777%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65524-&gt;70911</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261730 / 524192 (49.9302%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154701 / 309936 (49.9139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54391-&gt;54365</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217900 / 434920 (50.1012%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136550 / 273032 (50.0125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52491-&gt;65316</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209815 / 419928 (49.9645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150110 / 299608 (50.1021%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78306-&gt;54976</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220246 / 439808 (50.0778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170380 / 340256 (50.0741%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76564-&gt;72559</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291076 / 580472 (50.1447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198713 / 397184 (50.0305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76221-&gt;62952</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252322 / 503616 (50.1021%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158215 / 316800 (49.9416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43862-&gt;92188</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175567 / 350896 (50.0339%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164469 / 329568 (49.9044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72945-&gt;63569</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254828 / 508552 (50.1085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173333 / 346632 (50.0049%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75476-&gt;67961</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271355 / 543688 (49.9101%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201653 / 402984 (50.0400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38739-&gt;43094</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154417 / 309912 (49.8261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110798 / 221784 (49.9576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84036-&gt;56034</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224358 / 448272 (50.0495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193802 / 387680 (49.9902%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66380-&gt;78458</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265321 / 531040 (49.9625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181557 / 363376 (49.9639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61544-&gt;72750</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246391 / 492352 (50.0437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160886 / 321808 (49.9944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55472-&gt;94065</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222208 / 443776 (50.0721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157089 / 314848 (49.8936%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49475-&gt;64332</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197485 / 395800 (49.8951%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151316 / 302648 (49.9974%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52114-&gt;65471</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208562 / 416912 (50.0254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126766 / 253472 (50.0118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86400-&gt;58291</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233429 / 466328 (50.0568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162948 / 325128 (50.1181%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57654-&gt;54380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217926 / 435040 (50.0933%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138693 / 277504 (49.9787%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90537-&gt;79564</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318188 / 636512 (49.9893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221358 / 442760 (49.9950%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35053-&gt;86913</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140223 / 280424 (50.0039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109979 / 219336 (50.1418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52863-&gt;67867</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211334 / 422904 (49.9721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148190 / 296584 (49.9656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72850-&gt;62511</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249381 / 500088 (49.8674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179718 / 359832 (49.9450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34207-&gt;65106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136737 / 273656 (49.9667%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103900 / 208440 (49.8465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55425-&gt;65067</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221426 / 443400 (49.9382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139891 / 279016 (50.1373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41919-&gt;70999</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168208 / 335352 (50.1586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110155 / 220584 (49.9379%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64031-&gt;71643</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255692 / 512248 (49.9157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168570 / 336872 (50.0398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66451-&gt;66964</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265858 / 531608 (50.0102%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176066 / 352120 (50.0017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57147-&gt;65579</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228747 / 457176 (50.0348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134503 / 267880 (50.2102%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77488-&gt;77679</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309815 / 619904 (49.9779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208032 / 414936 (50.1359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71337-&gt;65036</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259595 / 520288 (49.8945%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169918 / 340112 (49.9594%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54407-&gt;67034</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217639 / 435256 (50.0025%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141346 / 282152 (50.0957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82242-&gt;69608</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278513 / 556864 (50.0145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194595 / 389712 (49.9330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61024-&gt;43952</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176115 / 351616 (50.0873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140763 / 281936 (49.9273%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83975-&gt;75743</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302636 / 605944 (49.9445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190640 / 381144 (50.0178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103003-&gt;83753</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334625 / 670024 (49.9422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280286 / 561128 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57954-&gt;39125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156567 / 313000 (50.0214%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81538 / 162328 (50.2304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88568-&gt;78541</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314160 / 628328 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235132 / 470760 (49.9473%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50612-&gt;58161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202640 / 404896 (50.0474%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116081 / 231808 (50.0764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71125-&gt;70274</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280622 / 562192 (49.9157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172694 / 346472 (49.8436%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52227-&gt;68325</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209008 / 417816 (50.0239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148075 / 296232 (49.9862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66024-&gt;55185</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220562 / 441480 (49.9597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163386 / 326008 (50.1172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65094-&gt;73587</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260035 / 520752 (49.9345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164558 / 328736 (50.0578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59337-&gt;69403</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237746 / 474696 (50.0838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166733 / 333064 (50.0603%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44146-&gt;68645</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176700 / 353168 (50.0328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136853 / 273744 (49.9931%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68479-&gt;65566</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262035 / 524528 (49.9563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192260 / 384960 (49.9429%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74546-&gt;57672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230477 / 461376 (49.9543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158594 / 316928 (50.0410%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47247-&gt;57347</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189092 / 377976 (50.0275%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133915 / 267800 (50.0056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60473-&gt;59397</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237863 / 475176 (50.0579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145791 / 291016 (50.0972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78792-&gt;89975</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315073 / 630336 (49.9849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239477 / 479432 (49.9501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53228-&gt;82853</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212742 / 425824 (49.9601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174235 / 348304 (50.0238%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54419-&gt;66062</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217901 / 435352 (50.0517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150423 / 299336 (50.2522%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91278-&gt;59657</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238656 / 477256 (50.0059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170237 / 340472 (50.0003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93165-&gt;76403</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304768 / 611224 (49.8619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228803 / 457256 (50.0383%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57385-&gt;75542</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230011 / 459080 (50.1026%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123436 / 246856 (50.0032%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52863-&gt;96070</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211015 / 422904 (49.8967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167401 / 335480 (49.8990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57510-&gt;84274</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229978 / 460080 (49.9865%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166086 / 331648 (50.0790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76026-&gt;43747</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175054 / 349976 (50.0189%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143993 / 287512 (50.0824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73235-&gt;71951</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287771 / 575608 (49.9943%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217970 / 436792 (49.9025%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80195-&gt;60827</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243897 / 486616 (50.1210%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161985 / 323832 (50.0213%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65895-&gt;80659</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263096 / 527160 (49.9082%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186909 / 373512 (50.0410%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82393-&gt;76116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304188 / 608928 (49.9547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205807 / 411712 (49.9881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60060-&gt;61045</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240315 / 480480 (50.0156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145085 / 290880 (49.8780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57280-&gt;46551</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185999 / 372408 (49.9450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112204 / 224328 (50.0178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44720-&gt;68448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179109 / 357760 (50.0640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129815 / 260128 (49.9043%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66402-&gt;64412</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256849 / 515296 (49.8449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177011 / 353936 (50.0121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47173-&gt;54000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189057 / 377384 (50.0967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150403 / 299888 (50.1531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65303-&gt;88472</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260641 / 522424 (49.8907%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195796 / 392104 (49.9347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66417-&gt;50394</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201157 / 403152 (49.8961%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132761 / 264272 (50.2365%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62172-&gt;75992</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248376 / 497376 (49.9373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143685 / 287712 (49.9406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61804-&gt;48676</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195065 / 389408 (50.0927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133357 / 266928 (49.9599%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84824-&gt;64734</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259808 / 517872 (50.1684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187762 / 375584 (49.9920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57827-&gt;93462</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230989 / 462616 (49.9310%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169393 / 340072 (49.8109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66826-&gt;65891</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263722 / 527128 (50.0300%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146671 / 293112 (50.0392%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82488-&gt;85955</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329833 / 659904 (49.9820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261596 / 523304 (49.9893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-14, 16-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61379-&gt;53763</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214984 / 430104 (49.9842%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154886 / 310536 (49.8770%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61449-&gt;34466</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137575 / 275728 (49.8952%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113751 / 226400 (50.2434%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69358-&gt;79738</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278253 / 554864 (50.1480%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203160 / 406512 (49.9764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68928-&gt;53536</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213896 / 428288 (49.9421%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151778 / 303968 (49.9322%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66934-&gt;61363</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245567 / 490904 (50.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183572 / 367808 (49.9097%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58055-&gt;60893</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232677 / 464440 (50.0984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169732 / 338168 (50.1916%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64307-&gt;62698</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250494 / 501584 (49.9406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169070 / 338400 (49.9616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81838-&gt;51513</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206150 / 412104 (50.0238%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149758 / 300408 (49.8515%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58955-&gt;50725</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202972 / 405800 (50.0177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157209 / 313544 (50.1394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66778-&gt;38809</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155718 / 310472 (50.1552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127369 / 253928 (50.1595%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50037-&gt;71467</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199909 / 400296 (49.9403%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127397 / 255384 (49.8845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57202-&gt;90668</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229144 / 457616 (50.0734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182468 / 365424 (49.9332%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42853-&gt;69483</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171154 / 342824 (49.9247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105781 / 211688 (49.9702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50048-&gt;57543</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200535 / 400384 (50.0857%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142370 / 284920 (49.9684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82936-&gt;45748</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182779 / 365984 (49.9418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153792 / 308272 (49.8884%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48777-&gt;63365</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194650 / 390216 (49.8826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169683 / 339368 (49.9997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65597-&gt;60522</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241809 / 484176 (49.9424%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144616 / 289680 (49.9227%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56250-&gt;83259</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225024 / 450000 (50.0053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172658 / 345008 (50.0446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42295-&gt;50310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169216 / 338360 (50.0106%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136847 / 273800 (49.9806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67018-&gt;59529</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238127 / 476232 (50.0023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155824 / 312248 (49.9039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60690-&gt;78109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242956 / 485520 (50.0404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167178 / 335056 (49.8955%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52835-&gt;38003</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152064 / 304024 (50.0171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118893 / 237608 (50.0375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48566-&gt;52027</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194076 / 388528 (49.9516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119428 / 239160 (49.9364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49801-&gt;50943</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199008 / 398408 (49.9508%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141048 / 281816 (50.0497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65466-&gt;52646</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210512 / 421168 (49.9829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124183 / 248320 (50.0093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76244-&gt;51504</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206052 / 412032 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120909 / 241872 (49.9888%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55875-&gt;62993</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223396 / 447000 (49.9767%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177317 / 354440 (50.0274%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44604-&gt;66032</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177873 / 356832 (49.8478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121173 / 241920 (50.0880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61154-&gt;66579</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244795 / 489232 (50.0366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174022 / 347264 (50.1123%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85563-&gt;77850</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311334 / 622800 (49.9894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218014 / 435728 (50.0344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62468-&gt;60554</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242115 / 484432 (49.9792%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161502 / 323616 (49.9054%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64362-&gt;65804</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257933 / 514896 (50.0942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148699 / 297552 (49.9741%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69883-&gt;47926</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191655 / 383408 (49.9872%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126665 / 252720 (50.1207%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62416-&gt;46037</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183826 / 368296 (49.9126%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122630 / 245672 (49.9161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87813-&gt;91984</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351254 / 702504 (50.0003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259633 / 517960 (50.1261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74862-&gt;77978</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299521 / 598896 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190247 / 381936 (49.8112%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80455-&gt;89291</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321801 / 643640 (49.9970%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237766 / 476360 (49.9131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58676-&gt;103114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234750 / 469408 (50.0098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197397 / 394368 (50.0540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55304-&gt;60340</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220920 / 442432 (49.9331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142995 / 285808 (50.0318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71653-&gt;83614</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286553 / 573224 (49.9897%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212844 / 424888 (50.0941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45092-&gt;83888</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180603 / 360736 (50.0651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132173 / 264528 (49.9656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57926-&gt;43773</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175168 / 350184 (50.0217%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115979 / 232248 (49.9376%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70979-&gt;58287</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233517 / 466296 (50.0791%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155036 / 309816 (50.0413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66155-&gt;84486</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264718 / 529240 (50.0185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205500 / 411912 (49.8893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87970-&gt;55947</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223784 / 447576 (49.9991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158474 / 317528 (49.9087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44721-&gt;82592</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178640 / 357768 (49.9318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158225 / 316232 (50.0345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63687-&gt;71889</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254503 / 509496 (49.9519%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186746 / 373576 (49.9888%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66207-&gt;85443</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264940 / 529656 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190946 / 381480 (50.0540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57993-&gt;59520</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232209 / 463944 (50.0511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141987 / 283800 (50.0307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89137-&gt;51402</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205888 / 411216 (50.0681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163705 / 327104 (50.0468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81081-&gt;69309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277590 / 554472 (50.0638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194963 / 390472 (49.9301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61855-&gt;47408</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189459 / 379264 (49.9544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141534 / 282992 (50.0134%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41338-&gt;52087</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165405 / 330704 (50.0160%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117750 / 235160 (50.0723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82993-&gt;64107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256253 / 512856 (49.9659%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209855 / 419208 (50.0599%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87929-&gt;85759</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">342274 / 686072 (49.8889%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223569 / 445928 (50.1357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26, 28-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63497-&gt;52189</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209380 / 417512 (50.1495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140409 / 281688 (49.8456%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65277-&gt;75295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261251 / 522216 (50.0274%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177409 / 354888 (49.9901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60143-&gt;69809</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240632 / 481144 (50.0125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142824 / 286120 (49.9175%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60524-&gt;41015</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164296 / 328120 (50.0719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121982 / 243960 (50.0008%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71734-&gt;66975</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268063 / 535800 (50.0304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186871 / 375192 (49.8068%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46496-&gt;52030</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186306 / 371968 (50.0866%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116728 / 233600 (49.9692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93944-&gt;71274</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285216 / 570192 (50.0210%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216953 / 434144 (49.9726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46368-&gt;71906</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185365 / 370944 (49.9712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121051 / 241472 (50.1304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79138-&gt;66102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264198 / 528816 (49.9603%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207811 / 414384 (50.1494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47748-&gt;71599</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190821 / 381984 (49.9552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126921 / 254320 (49.9060%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70691-&gt;48968</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196112 / 391744 (50.0613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132353 / 264624 (50.0155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49195-&gt;89419</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196669 / 393560 (49.9718%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152319 / 304376 (50.0430%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57448-&gt;57584</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230147 / 459584 (50.0772%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137703 / 276096 (49.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94975-&gt;71648</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286488 / 573184 (49.9819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195215 / 389744 (50.0880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46738-&gt;61850</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186962 / 373904 (50.0027%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124401 / 249168 (49.9266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76261-&gt;57731</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231217 / 461848 (50.0634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160817 / 321208 (50.0663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87223-&gt;85036</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339640 / 680288 (49.9259%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229950 / 459776 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55242-&gt;85380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221365 / 441936 (50.0898%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154511 / 309632 (49.9015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81228-&gt;72000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287401 / 576000 (49.8960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209078 / 418896 (49.9117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17, 19-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62802-&gt;101588</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251284 / 502416 (50.0151%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188540 / 376144 (50.1244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65989-&gt;60528</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242707 / 484224 (50.1229%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176285 / 353016 (49.9368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67635-&gt;69503</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270436 / 541080 (49.9808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175801 / 352856 (49.8223%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83068-&gt;49039</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195808 / 392312 (49.9113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156759 / 314280 (49.8788%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76127-&gt;61389</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245828 / 491112 (50.0554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193274 / 387432 (49.8859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56888-&gt;37935</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151863 / 303480 (50.0405%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105469 / 211384 (49.8945%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72360-&gt;84550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289329 / 578880 (49.9808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205145 / 410464 (49.9788%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62679-&gt;79845</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251099 / 501432 (50.0764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203296 / 406328 (50.0325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70609-&gt;51783</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206654 / 414264 (49.8846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111625 / 223288 (49.9915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52681-&gt;71823</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211245 / 421448 (50.1236%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147577 / 296056 (49.8477%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51004-&gt;84068</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203911 / 408032 (49.9743%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152447 / 305904 (49.8349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76919-&gt;59596</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238161 / 476768 (49.9532%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147875 / 296176 (49.9281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76533-&gt;74251</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297297 / 594008 (50.0493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201876 / 402568 (50.1471%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66698-&gt;42420</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169937 / 339360 (50.0757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116822 / 233296 (50.0746%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84073-&gt;88895</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335595 / 672584 (49.8964%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209480 / 418520 (50.0526%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51410-&gt;72142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205921 / 411280 (50.0683%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155292 / 310496 (50.0142%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78050-&gt;83756</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312073 / 624400 (49.9797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228814 / 457552 (50.0083%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100307-&gt;79046</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316180 / 632368 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225914 / 451936 (49.9881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73452-&gt;101052</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293038 / 587616 (49.8690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223633 / 446496 (50.0862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71020-&gt;68373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273670 / 546984 (50.0325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176168 / 351744 (50.0842%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76730-&gt;88947</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306664 / 613840 (49.9583%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190090 / 379264 (50.1208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73020-&gt;45750</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182897 / 366000 (49.9719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124392 / 247680 (50.2229%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50260-&gt;66552</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201678 / 402080 (50.1587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144958 / 288816 (50.1904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90131-&gt;78086</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312088 / 624688 (49.9590%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215786 / 431968 (49.9542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100736-&gt;72294</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289605 / 578352 (50.0742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225554 / 450496 (50.0679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68525-&gt;56544</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225749 / 452352 (49.9056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123885 / 247216 (50.1120%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56304-&gt;63843</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225522 / 450432 (50.0679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152759 / 304704 (50.1336%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72712-&gt;73143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291210 / 581696 (50.0622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191064 / 382408 (49.9634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53923-&gt;72568</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215434 / 431384 (49.9402%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142305 / 284344 (50.0468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69640-&gt;63971</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255557 / 511768 (49.9361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180976 / 360936 (50.1407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53455-&gt;61017</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213768 / 427640 (49.9878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150213 / 300056 (50.0617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96085-&gt;73878</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295322 / 591024 (49.9679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215137 / 430768 (49.9427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64615-&gt;56753</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227160 / 454024 (50.0326%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152081 / 304312 (49.9754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71495-&gt;85329</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286241 / 571960 (50.0456%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180558 / 361240 (49.9828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61809-&gt;45458</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181713 / 363664 (49.9673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128280 / 256096 (50.0906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83673-&gt;55999</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223650 / 447992 (49.9228%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163308 / 326728 (49.9829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50707-&gt;81826</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202209 / 405656 (49.8474%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137882 / 275560 (50.0370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71970-&gt;62000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247894 / 496000 (49.9786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139284 / 278848 (49.9498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59537-&gt;93130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238291 / 476296 (50.0300%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185215 / 369272 (50.1568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51477-&gt;78523</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205484 / 411816 (49.8970%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146180 / 292936 (49.9017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79154-&gt;84230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316701 / 633232 (50.0134%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229556 / 457392 (50.1880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74760-&gt;50114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200236 / 400912 (49.9451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139385 / 279152 (49.9316%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50385-&gt;62909</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201337 / 403080 (49.9496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146956 / 294840 (49.8426%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60575-&gt;91371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242655 / 484600 (50.0733%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195205 / 390312 (50.0126%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51434-&gt;72796</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205951 / 411472 (50.0523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156600 / 312560 (50.1024%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58838-&gt;54680</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218944 / 437440 (50.0512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126555 / 252832 (50.0550%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55984-&gt;55955</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223451 / 447640 (49.9176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131844 / 263856 (49.9682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55651-&gt;71690</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222371 / 445208 (49.9477%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135230 / 271928 (49.7301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82079-&gt;49908</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199136 / 399264 (49.8758%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153030 / 306320 (49.9576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64410-&gt;62327</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249716 / 498616 (50.0818%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150306 / 300192 (50.0700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68963-&gt;58924</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235927 / 471392 (50.0490%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160687 / 322112 (49.8854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71417-&gt;82598</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285677 / 571336 (50.0016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170660 / 341568 (49.9637%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65878-&gt;57208</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229290 / 457664 (50.1001%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173906 / 348000 (49.9730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67348-&gt;87352</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269957 / 538784 (50.1049%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189028 / 378928 (49.8849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51538-&gt;66955</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205982 / 412304 (49.9588%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143658 / 287248 (50.0118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86998-&gt;93697</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">347101 / 695984 (49.8720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265916 / 531272 (50.0527%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55759-&gt;74425</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223564 / 446072 (50.1184%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155402 / 310056 (50.1206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54738-&gt;72469</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219073 / 437904 (50.0276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150576 / 301536 (49.9363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70443-&gt;43795</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174802 / 350360 (49.8921%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133230 / 267128 (49.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86304-&gt;63365</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253351 / 506920 (49.9785%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191918 / 384136 (49.9610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73015-&gt;56311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225271 / 450488 (50.0060%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122608 / 245160 (50.0114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78918-&gt;74391</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298146 / 595128 (50.0978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169869 / 340232 (49.9274%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93110-&gt;84971</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339983 / 679768 (50.0146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252029 / 502824 (50.1227%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73445-&gt;49665</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198385 / 397320 (49.9308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138839 / 277864 (49.9665%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72805-&gt;46335</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185582 / 370680 (50.0653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134495 / 268792 (50.0368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85570-&gt;62170</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248919 / 497360 (50.0481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172370 / 343968 (50.1122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40706-&gt;75600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162961 / 325648 (50.0421%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126242 / 252272 (50.0420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51650-&gt;78413</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206555 / 413200 (49.9891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156495 / 312848 (50.0227%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56164-&gt;57550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224073 / 449312 (49.8702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153060 / 306080 (50.0065%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76359-&gt;41212</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164532 / 329696 (49.9042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129479 / 259808 (49.8364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70828-&gt;89211</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284026 / 566624 (50.1260%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212967 / 426528 (49.9304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81870-&gt;60427</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241694 / 483416 (49.9971%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174010 / 346744 (50.1840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70715-&gt;80144</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283386 / 565720 (50.0930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207217 / 414264 (50.0205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63054-&gt;56107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224862 / 448856 (50.0967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156462 / 312248 (50.1082%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59805-&gt;54121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216414 / 432968 (49.9838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145848 / 291320 (50.0645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48045-&gt;74750</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192151 / 384360 (49.9925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128719 / 257720 (49.9453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89042-&gt;52880</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211513 / 423040 (49.9983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154640 / 308752 (50.0855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59359-&gt;76505</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237056 / 474872 (49.9200%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133677 / 267496 (49.9735%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56972-&gt;63963</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227895 / 455776 (50.0015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174260 / 348472 (50.0069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93231-&gt;81274</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325424 / 650192 (50.0504%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217804 / 435656 (49.9945%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51941-&gt;86550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207336 / 415528 (49.8970%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171287 / 342040 (50.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71428-&gt;51045</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204157 / 408360 (49.9944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147401 / 293976 (50.1405%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52689-&gt;70194</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210548 / 421512 (49.9507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154605 / 309000 (50.0340%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62032-&gt;40472</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162141 / 323776 (50.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84657 / 169472 (49.9534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78084-&gt;94864</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312694 / 624672 (50.0573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259706 / 518464 (50.0914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75406-&gt;35071</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140392 / 280568 (50.0385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87734 / 175272 (50.0559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78936-&gt;56907</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227366 / 455256 (49.9424%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129363 / 259704 (49.8117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58950-&gt;62065</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235277 / 471600 (49.8891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171618 / 343992 (49.8901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60205-&gt;54167</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216549 / 433336 (49.9725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96160 / 193064 (49.8073%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71890-&gt;74307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287494 / 575120 (49.9885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182618 / 364760 (50.0652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59477-&gt;58280</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233530 / 466240 (50.0879%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153115 / 306896 (49.8915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53091-&gt;60465</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212185 / 424728 (49.9579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132081 / 263880 (50.0534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42194-&gt;81727</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168541 / 337552 (49.9304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129496 / 258816 (50.0340%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51651-&gt;88902</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206317 / 413208 (49.9305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161346 / 323400 (49.8905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37694-&gt;75062</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150763 / 301552 (49.9957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128334 / 256192 (50.0929%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53175-&gt;49595</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198943 / 396760 (50.1419%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142841 / 284728 (50.1675%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59950-&gt;41994</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167944 / 335952 (49.9905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110390 / 220432 (50.0789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51229-&gt;52457</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205105 / 409832 (50.0461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137197 / 274584 (49.9654%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76593-&gt;67356</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269926 / 538848 (50.0932%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210895 / 422312 (49.9382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50051-&gt;44372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177655 / 354976 (50.0470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121502 / 243056 (49.9893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62231-&gt;68331</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249521 / 497848 (50.1199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167198 / 334744 (49.9480%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64115-&gt;72462</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256360 / 512920 (49.9805%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203566 / 407672 (49.9338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66903-&gt;81744</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267487 / 535224 (49.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191282 / 382488 (50.0099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71956-&gt;41784</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167109 / 334272 (49.9919%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120146 / 240464 (49.9642%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82090-&gt;54114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216019 / 432912 (49.8991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151184 / 301728 (50.1061%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73558-&gt;49644</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198580 / 397152 (50.0010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131474 / 263296 (49.9339%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43977-&gt;84831</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176234 / 351816 (50.0927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123246 / 246248 (50.0495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64429-&gt;77431</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257907 / 515432 (50.0371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163747 / 327096 (50.0608%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68796-&gt;53274</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212782 / 426192 (49.9263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124651 / 250432 (49.7744%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44316-&gt;80950</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177423 / 354528 (50.0448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136451 / 272624 (50.0510%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63116-&gt;53501</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213742 / 428008 (49.9388%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147257 / 295000 (49.9176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58709-&gt;50575</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202372 / 404600 (50.0178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135085 / 269096 (50.1996%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19, 21-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56552-&gt;71085</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226563 / 452416 (50.0785%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155864 / 311536 (50.0308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75530-&gt;69281</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277363 / 554248 (50.0431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188129 / 376232 (50.0035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50332-&gt;83426</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201457 / 402656 (50.0320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144501 / 288784 (50.0377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62643-&gt;62176</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248757 / 497408 (50.0107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149197 / 298760 (49.9387%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57922-&gt;71793</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231668 / 463376 (49.9957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158166 / 316864 (49.9161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81087-&gt;50746</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203353 / 405968 (50.0909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153586 / 306592 (50.0946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74648-&gt;76017</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298198 / 597184 (49.9340%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195032 / 390288 (49.9713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22, 24-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71967-&gt;50734</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202812 / 405872 (49.9694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156008 / 310928 (50.1750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79563-&gt;93520</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318719 / 636504 (50.0734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250587 / 501184 (49.9990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74928-&gt;70376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281521 / 563008 (50.0030%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172364 / 345168 (49.9363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64775-&gt;77599</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258803 / 518200 (49.9427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205213 / 411320 (49.8913%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53570-&gt;67490</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214238 / 428560 (49.9902%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164122 / 328256 (49.9982%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65116-&gt;73619</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260750 / 520928 (50.0549%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184482 / 369488 (49.9291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58669-&gt;62610</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234743 / 469352 (50.0143%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162229 / 324352 (50.0163%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67116-&gt;84603</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268674 / 536928 (50.0391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174783 / 349952 (49.9448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86023-&gt;80693</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322711 / 645544 (49.9906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212486 / 424904 (50.0080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63114-&gt;65292</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253562 / 504912 (50.2190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163264 / 326800 (49.9584%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24, 26-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75573-&gt;68692</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274650 / 549536 (49.9785%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210750 / 420272 (50.1461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49049-&gt;48125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192852 / 385000 (50.0914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121683 / 243656 (49.9405%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85699-&gt;74592</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298025 / 596736 (49.9425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214246 / 427888 (50.0706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89835-&gt;46148</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184499 / 369184 (49.9748%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140847 / 282416 (49.8722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77052-&gt;85592</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308457 / 616416 (50.0404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216385 / 432768 (50.0002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44683-&gt;46183</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178810 / 357464 (50.0218%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113791 / 227928 (49.9241%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74394-&gt;48115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192314 / 384920 (49.9621%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144528 / 289624 (49.9019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70757-&gt;57688</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231078 / 461504 (50.0706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168326 / 337264 (49.9093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60268-&gt;53436</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213481 / 427488 (49.9385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163522 / 326480 (50.0864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49267-&gt;67287</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197573 / 394136 (50.1281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136553 / 273208 (49.9813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76844-&gt;86209</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308121 / 614752 (50.1212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198649 / 397128 (50.0214%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73725-&gt;69998</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279471 / 559984 (49.9070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192091 / 385104 (49.8803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76392-&gt;93106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305450 / 611136 (49.9807%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210499 / 421296 (49.9646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59479-&gt;57925</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231540 / 463400 (49.9655%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160312 / 320648 (49.9963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56140-&gt;46692</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186820 / 373536 (50.0139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112365 / 224464 (50.0593%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59977-&gt;70882</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239915 / 479816 (50.0015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186239 / 372104 (50.0503%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69762-&gt;80996</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278712 / 558096 (49.9398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210632 / 421728 (49.9450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61289-&gt;71506</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244726 / 490312 (49.9123%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179095 / 358712 (49.9272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83986-&gt;60212</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240294 / 481696 (49.8850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179120 / 357936 (50.0425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91814-&gt;83872</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336167 / 670976 (50.1012%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229446 / 458704 (50.0205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80663-&gt;80495</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321572 / 643960 (49.9366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219538 / 439368 (49.9668%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59582-&gt;44074</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176526 / 352592 (50.0652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130910 / 262080 (49.9504%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56772-&gt;62925</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226415 / 454176 (49.8518%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138956 / 277280 (50.1140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73318-&gt;62562</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250002 / 500496 (49.9508%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180294 / 359968 (50.0861%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90168-&gt;38682</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154496 / 309456 (49.9250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107387 / 214656 (50.0275%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44187-&gt;64303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176195 / 353496 (49.8436%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137661 / 275848 (49.9047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56057-&gt;70486</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223708 / 448456 (49.8840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175170 / 350760 (49.9401%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46398-&gt;61044</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185599 / 371184 (50.0019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129373 / 258912 (49.9679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53979-&gt;79331</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216078 / 431832 (50.0375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144508 / 289208 (49.9668%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75333-&gt;65384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261593 / 523072 (50.0109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136365 / 272448 (50.0518%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73417-&gt;86420</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293923 / 587336 (50.0434%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203572 / 407416 (49.9666%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70429-&gt;52277</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209110 / 418216 (50.0005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139801 / 279416 (50.0333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60171-&gt;72381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240417 / 481368 (49.9445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164041 / 327848 (50.0357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88832-&gt;82894</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330928 / 663152 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250055 / 499712 (50.0398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57414-&gt;66563</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229491 / 459312 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176578 / 351616 (50.2190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65896-&gt;56640</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227021 / 453120 (50.1017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163970 / 327632 (50.0470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64538-&gt;74734</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258481 / 516304 (50.0637%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177292 / 354464 (50.0169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81070-&gt;82778</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323820 / 648560 (49.9291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211631 / 424016 (49.9111%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84360-&gt;76774</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307384 / 614192 (50.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225206 / 450704 (49.9676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92742-&gt;48038</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192585 / 384304 (50.1127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127725 / 255744 (49.9425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80767-&gt;57087</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228799 / 456696 (50.0988%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171808 / 343848 (49.9663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63513-&gt;57176</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228185 / 457408 (49.8865%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124657 / 249392 (49.9844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59972-&gt;87913</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240170 / 479776 (50.0588%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192097 / 383488 (50.0920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69229-&gt;68867</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275630 / 550936 (50.0294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166855 / 333784 (49.9889%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60151-&gt;46234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184643 / 369872 (49.9208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123677 / 246672 (50.1382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83864-&gt;50320</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200961 / 402560 (49.9208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166202 / 332096 (50.0464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-3, 5-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88617-&gt;51074</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204635 / 408592 (50.0830%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151394 / 302192 (50.0986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46818-&gt;75667</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186590 / 374544 (49.8179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120041 / 240672 (49.8774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61033-&gt;57571</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230017 / 460568 (49.9420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161408 / 323560 (49.8850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59325-&gt;47385</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189535 / 379080 (49.9987%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156440 / 313496 (49.9018%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81035-&gt;92677</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324390 / 648280 (50.0386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231446 / 462472 (50.0454%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54124-&gt;78676</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216176 / 432992 (49.9261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158742 / 317584 (49.9843%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-10, 12-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84772-&gt;58511</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233948 / 468088 (49.9795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185861 / 371672 (50.0067%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73351-&gt;80205</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293373 / 586808 (49.9947%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192010 / 384744 (49.9059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64445-&gt;86195</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257782 / 515560 (50.0004%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181582 / 363320 (49.9785%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72619-&gt;79787</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290552 / 580952 (50.0131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208138 / 415608 (50.0804%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75444-&gt;38981</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156122 / 311848 (50.0635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129836 / 260056 (49.9262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80751-&gt;43601</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174247 / 348808 (49.9550%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124564 / 249768 (49.8719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66663-&gt;68503</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266781 / 533304 (50.0242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178420 / 356600 (50.0337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73375-&gt;82997</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293102 / 587000 (49.9322%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210194 / 421336 (49.8875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87575-&gt;66113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263842 / 528904 (49.8847%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184668 / 369528 (49.9740%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83936-&gt;64062</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255815 / 512496 (49.9155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182309 / 364464 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48825-&gt;55622</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195290 / 390600 (49.9974%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130131 / 260928 (49.8724%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68063-&gt;84535</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271977 / 544504 (49.9495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190167 / 380360 (49.9966%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84698-&gt;85769</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339405 / 677584 (50.0905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247745 / 495144 (50.0349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62697-&gt;68624</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250648 / 501576 (49.9721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149546 / 299320 (49.9619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76697-&gt;44043</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176628 / 352344 (50.1294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121221 / 241784 (50.1361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82923-&gt;58304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233446 / 466432 (50.0493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168698 / 337456 (49.9911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57285-&gt;80634</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228491 / 458280 (49.8584%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169298 / 338408 (50.0278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89458-&gt;63781</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255386 / 510248 (50.0513%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200306 / 400136 (50.0595%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96110-&gt;64713</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259504 / 517704 (50.1259%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212544 / 424936 (50.0179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88260-&gt;42597</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170105 / 340776 (49.9170%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125374 / 251624 (49.8259%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43650-&gt;71561</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174277 / 349200 (49.9075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121114 / 242064 (50.0339%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88099-&gt;79820</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319179 / 638560 (49.9842%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196883 / 394016 (49.9683%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52055-&gt;62970</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208185 / 416440 (49.9916%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147899 / 295592 (50.0348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-14, 16-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43659-&gt;48192</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174500 / 349272 (49.9611%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91288 / 182488 (50.0241%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68737-&gt;59588</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238488 / 476704 (50.0285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165371 / 331008 (49.9598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52266-&gt;78214</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209156 / 418128 (50.0220%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124907 / 250272 (49.9085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55041-&gt;58150</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220461 / 440328 (50.0674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151782 / 302896 (50.1103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90341-&gt;74283</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296967 / 594264 (49.9722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228332 / 457208 (49.9405%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57091-&gt;63975</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228369 / 456728 (50.0011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117071 / 235176 (49.7802%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60005-&gt;49943</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200006 / 399544 (50.0586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126598 / 253512 (49.9377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61500-&gt;63179</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246093 / 492000 (50.0189%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145118 / 289824 (50.0711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48328-&gt;68987</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192995 / 386624 (49.9180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165981 / 332480 (49.9221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84242-&gt;47740</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190792 / 381920 (49.9560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114260 / 228688 (49.9633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61996-&gt;51892</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207677 / 415136 (50.0263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122575 / 244224 (50.1896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40958-&gt;70703</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164253 / 327664 (50.1285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111344 / 222064 (50.1405%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69483-&gt;45179</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180287 / 361432 (49.8813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125942 / 251432 (50.0899%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70051-&gt;53062</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212371 / 424496 (50.0290%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116845 / 234352 (49.8588%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50346-&gt;54901</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201370 / 402768 (49.9965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138425 / 277184 (49.9398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53143-&gt;53572</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212864 / 425144 (50.0687%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132131 / 265016 (49.8577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70742-&gt;42724</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170968 / 341792 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119747 / 239760 (49.9445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58696-&gt;59067</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234647 / 469568 (49.9708%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141182 / 281984 (50.0674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78928-&gt;84031</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315947 / 631424 (50.0372%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232965 / 465536 (50.0423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29, 31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48251-&gt;50749</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192411 / 386008 (49.8464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136051 / 271704 (50.0732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87667-&gt;77436</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310064 / 619488 (50.0517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199849 / 400080 (49.9523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79577-&gt;58842</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235877 / 470736 (50.1081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133609 / 266880 (50.0633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60475-&gt;66219</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241559 / 483800 (49.9295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151507 / 304104 (49.8208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54840-&gt;37141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148355 / 297128 (49.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106611 / 213976 (49.8238%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71788-&gt;76285</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287139 / 574304 (49.9977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201265 / 402232 (50.0370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53780-&gt;71006</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215627 / 430240 (50.1178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140466 / 280784 (50.0264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77139-&gt;91672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308545 / 617112 (49.9982%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222820 / 445448 (50.0216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74655-&gt;79205</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299119 / 597240 (50.0836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216874 / 434584 (49.9038%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45944-&gt;77431</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184423 / 367552 (50.1760%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154196 / 308208 (50.0298%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54826-&gt;53300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213801 / 426400 (50.1409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121483 / 242048 (50.1896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95526-&gt;84885</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339292 / 679080 (49.9635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260175 / 520256 (50.0090%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45239-&gt;49423</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180918 / 361912 (49.9895%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120161 / 240424 (49.9788%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41662-&gt;50910</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166978 / 333296 (50.0990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96386 / 192400 (50.0967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87634-&gt;80677</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322707 / 645416 (49.9998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225276 / 449608 (50.1050%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82501-&gt;47316</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189673 / 378528 (50.1081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131606 / 263984 (49.8538%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62214-&gt;78416</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249321 / 497712 (50.0934%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174598 / 348384 (50.1165%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59925-&gt;64677</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239962 / 479400 (50.0547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121441 / 242664 (50.0449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82420-&gt;47519</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190235 / 380152 (50.0418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152304 / 303768 (50.1383%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74206-&gt;37898</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151948 / 303184 (50.1174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114846 / 229568 (50.0270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78625-&gt;73810</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295026 / 590480 (49.9638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204255 / 408912 (49.9508%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50506-&gt;59460</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202377 / 404048 (50.0874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135615 / 272048 (49.8497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81635-&gt;59879</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239063 / 479032 (49.9054%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184697 / 369464 (49.9905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75321-&gt;55503</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221907 / 444024 (49.9764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138307 / 276808 (49.9650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44477-&gt;63326</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178636 / 355816 (50.2046%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122327 / 244296 (50.0733%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67517-&gt;48541</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193981 / 388328 (49.9529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133913 / 267592 (50.0437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78889-&gt;74597</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298950 / 596776 (50.0942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207914 / 415880 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56813-&gt;52443</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209718 / 419544 (49.9871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132086 / 264312 (49.9735%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70924-&gt;60162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240779 / 481296 (50.0272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154838 / 310624 (49.8474%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-5, 7-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78656-&gt;51273</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205282 / 410184 (50.0463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143209 / 287336 (49.8403%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79567-&gt;83188</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317457 / 636536 (49.8726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209445 / 419304 (49.9506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62809-&gt;63881</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251511 / 502472 (50.0547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189175 / 378680 (49.9564%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63252-&gt;69705</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253514 / 506016 (50.1000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183244 / 366400 (50.0120%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48728-&gt;43277</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173011 / 346216 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117274 / 233544 (50.2149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76432-&gt;60752</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243250 / 486016 (50.0498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186869 / 374048 (49.9586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71807-&gt;77591</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287162 / 574456 (49.9885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188668 / 377544 (49.9725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83076-&gt;57280</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228994 / 458240 (49.9725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145805 / 291728 (49.9798%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64548-&gt;62487</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249836 / 499896 (49.9776%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185316 / 370096 (50.0724%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57383-&gt;69939</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229229 / 459064 (49.9340%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167377 / 334008 (50.1117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58122-&gt;91135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231899 / 464976 (49.8733%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157953 / 316448 (49.9144%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68780-&gt;75509</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274646 / 550240 (49.9139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193262 / 386104 (50.0544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44095-&gt;52684</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176934 / 352760 (50.1570%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133744 / 267352 (50.0254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79531-&gt;65100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260767 / 520800 (50.0705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207872 / 415088 (50.0790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49576-&gt;66876</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198731 / 396608 (50.1077%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131622 / 262928 (50.0601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57080-&gt;61618</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228183 / 456640 (49.9700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156403 / 312256 (50.0881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
</tbody>
</table>

