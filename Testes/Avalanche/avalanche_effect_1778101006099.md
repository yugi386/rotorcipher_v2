# RotorCipher - Avalanche effect report

## Method

- Tentativas (`trials`): `100` amostras pseudoaleatórias de password.
- Tamanho da password: `64` bytes (`512` bits).
- Perturbação: um único bit da password `A` é invertido antes do Argon2id para criar a password `B`.
- Seleção do bit: `(trial * 73 + 19) mod 512` com numeração MSB-first.
- Gerador de password: SHAKE256 com domínio `ROTORCIPHER-AVALANCHE-PASSWORD-V2`, seed aleatória do relatório e número da tentativa.
- Seed aleatória das passwords: `9cd650b5505f39dfcc3bc5991a689ca7fc47953469591f5429e819304a24445b`.
- Salt aleatório do relatório: `b52e91b5431bd22b14ab06989d19a1c7`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Nonce aleatório do relatório: `72b777e3626ab4ea16264c1e29de97c3`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Saída fixa comparada depois do SHAKE256 final: `1024` bytes (`8192` bits).
- Timestamp usado no nome do arquivo: `1778101006099`.
- Arquivo gerado: `tests/reports/avalanche_effect_1778101006099.md`.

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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254.5500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12.7070</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Seed diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7168</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2.4818</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42.5781</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57.0312</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Rotor data diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0036</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.0335</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.1124</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff bits</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4103.0100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47.9269</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4002.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4230.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0856</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.5850</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48.8525</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51.6357</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7928-50.2097</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.02-&gt;24.67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63543.22-&gt;64483.17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0043</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7425-50.2249</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.19-&gt;26.08</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65397.93-&gt;70621.90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.98</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0091</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8370-50.1692</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.61-&gt;24.44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64919.91-&gt;65462.48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.09</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.04</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.06</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9996</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8309-50.1593</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.76-&gt;24.67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65549.78-&gt;64788.33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.42</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9911</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7241-50.1763</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.65-&gt;24.92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65488.61-&gt;66899.72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.19</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4032-4095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096-4159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160-4223</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4224-4287</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1162076 (49.9479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4002 (48.8525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293041-&gt;368661</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1147300 (49.9878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4023 (49.1089%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310817-&gt;298689</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238 (46.4844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1246244 (50.0026%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325007-&gt;342245</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1401494 (49.9841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4166 (50.8545%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;144</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">360383-&gt;398558</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1284651 (50.0037%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4098 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">393152-&gt;347593</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1108532 (49.9885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4205 (51.3306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306251-&gt;354181</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">457</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1118546 (49.9901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4135 (50.4761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291903-&gt;367325</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1092843 (49.9871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4110 (50.1709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304504-&gt;325161</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1076070 (49.9574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4098 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286532-&gt;316658</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1182232 (50.0591%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4066 (49.6338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341244-&gt;326455</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1108993 (50.0031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4069 (49.6704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;146</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299865-&gt;359070</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1008836 (50.0107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4112 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304839-&gt;306093</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218 (42.5781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1024705 (50.0090%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273682-&gt;355994</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1096771 (49.9519%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4222 (51.5381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336457-&gt;311423</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1004999 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282138-&gt;335895</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1085119 (49.9736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4072 (49.7070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302575-&gt;311087</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1317302 (49.9581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4120 (50.2930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383590-&gt;329602</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1112937 (49.9873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4121 (50.3052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351690-&gt;299583</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1278877 (49.9508%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4073 (49.7192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336150-&gt;369851</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273 (53.3203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">987534 (49.9973%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4123 (50.3296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303515-&gt;347086</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1186757 (50.0051%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4114 (50.2197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307399-&gt;369507</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1125440 (50.1124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4084 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300118-&gt;320497</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1058141 (50.0093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4053 (49.4751%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280693-&gt;325873</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1099890 (50.0181%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4119 (50.2808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355261-&gt;283046</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1296612 (50.0014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4084 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">358543-&gt;372806</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1144281 (50.0049%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4084 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312851-&gt;312921</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1260537 (50.0396%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4164 (50.8301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336991-&gt;360511</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1174341 (50.0258%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4056 (49.5117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380094-&gt;305075</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281 (54.8828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1105739 (50.0117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4147 (50.6226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312833-&gt;288102</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1019461 (50.0450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4116 (50.2441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319893-&gt;315465</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">972013 (49.9842%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4130 (50.4150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269450-&gt;327434</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1016879 (50.0216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4120 (50.2930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">333180-&gt;286398</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">977118 (49.9371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4024 (49.1211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316746-&gt;336489</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1214549 (49.9788%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4126 (50.3662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">343080-&gt;365949</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230 (44.9219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1183459 (49.9483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4051 (49.4507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338346-&gt;299882</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1011903 (49.9845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4101 (50.0610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319727-&gt;305542</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1213275 (50.0105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4071 (49.6948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">357613-&gt;312764</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1182903 (50.0204%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4195 (51.2085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">369472-&gt;296404</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1120641 (49.9499%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4099 (50.0366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310044-&gt;335784</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269 (52.5391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1143351 (49.9989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4164 (50.8301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">368188-&gt;318867</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1091433 (49.9978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4118 (50.2686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">352265-&gt;274954</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1276268 (50.0099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4172 (50.9277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">366166-&gt;344387</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">936045 (50.0730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4097 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330933-&gt;278504</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1339245 (50.0260%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4028 (49.1699%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353258-&gt;372512</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274 (53.5156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1326511 (49.9868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4125 (50.3540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;145</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">367938-&gt;375307</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1161417 (49.9925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4121 (50.3052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">333950-&gt;328013</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1210320 (49.9907%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4038 (49.2920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355914-&gt;316359</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1092282 (50.0278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4010 (48.9502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324689-&gt;300651</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">451</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239 (46.6797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1127990 (49.9616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4075 (49.7437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286327-&gt;337965</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1313223 (49.9575%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4127 (50.3784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">356954-&gt;345120</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1052888 (50.0317%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4045 (49.3774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319852-&gt;299359</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1166174 (50.0385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">342763-&gt;310074</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1098179 (49.9736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">347039-&gt;318043</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1116711 (49.9949%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4041 (49.3286%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288340-&gt;317093</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1257736 (49.9951%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4104 (50.0977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344359-&gt;332942</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">966089 (50.0600%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4117 (50.2563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264852-&gt;331895</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1078449 (49.9511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4059 (49.5483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307283-&gt;311693</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1298933 (50.0558%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4102 (50.0732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344154-&gt;371283</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1230677 (50.0025%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4065 (49.6216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378970-&gt;322531</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1320063 (49.9571%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4085 (49.8657%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">368774-&gt;350014</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1222874 (49.9782%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4230 (51.6357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326750-&gt;356413</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1286346 (49.9729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4140 (50.5371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334994-&gt;384312</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1267432 (49.9957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4046 (49.3896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353527-&gt;356494</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1090675 (49.9829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4141 (50.5493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327611-&gt;285684</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1332677 (49.9892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4095 (49.9878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142-&gt;138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">358592-&gt;379196</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1118339 (50.0170%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4002 (48.8525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331133-&gt;330723</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1178554 (49.9845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4119 (50.2808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324163-&gt;323344</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1130149 (49.9999%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4086 (49.8779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318502-&gt;353283</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1164728 (50.0440%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4084 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355139-&gt;336587</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275 (53.7109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1018558 (50.0036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4114 (50.2197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288352-&gt;301816</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1082383 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4136 (50.4883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337499-&gt;320453</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1093914 (49.9796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4119 (50.2808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316776-&gt;298947</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1194484 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4116 (50.2441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">348714-&gt;324166</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1048590 (50.0264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4139 (50.5249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275381-&gt;325359</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1128045 (49.9444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4132 (50.4395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">345027-&gt;298666</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292 (57.0312%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">992907 (49.9963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4112 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323596-&gt;284376</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">447</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272 (53.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1078550 (50.0422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4142 (50.5615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102-&gt;142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281024-&gt;408500</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1109242 (50.0311%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4132 (50.4395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332041-&gt;357144</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1320208 (49.9791%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4110 (50.1709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">356742-&gt;360000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222 (43.3594%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1006399 (49.9998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4138 (50.5127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301392-&gt;321816</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1263582 (50.0495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4068 (49.6582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323346-&gt;374233</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1352839 (50.0050%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4187 (51.1108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346371-&gt;366399</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1064954 (50.0341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4176 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277982-&gt;347295</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1082235 (50.0245%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4084 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299140-&gt;300997</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1133914 (50.0108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4093 (49.9634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307981-&gt;366000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1062870 (50.0347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4032 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306859-&gt;331350</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1200332 (50.0172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308039-&gt;390088</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1146598 (50.0722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4069 (49.6704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310263-&gt;321221</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282 (55.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1228596 (50.0442%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4034 (49.2432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323627-&gt;322843</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1115191 (49.9948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4201 (51.2817%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306203-&gt;316353</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283 (55.2734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1096517 (50.0115%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4147 (50.6226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305511-&gt;332028</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1088429 (49.9560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4098 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302825-&gt;319368</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1139939 (50.0446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4127 (50.3784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">342951-&gt;314290</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1229932 (50.0041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4151 (50.6714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340859-&gt;336776</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276 (53.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1193346 (49.9922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4058 (49.5361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">390186-&gt;330524</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1058840 (49.9911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4026 (49.1455%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300339-&gt;328401</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1101286 (50.0712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4104 (50.0977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281379-&gt;356099</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240 (46.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">976224 (49.9957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4155 (50.7202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293391-&gt;328530</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1062625 (50.0226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4005 (48.8892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273857-&gt;340036</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1150207 (50.0696%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299244-&gt;346225</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55098-&gt;52879</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211681 / 423032 (50.0390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119821 / 239984 (49.9287%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63664-&gt;75624</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254241 / 509312 (49.9185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160296 / 319872 (50.1125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45778-&gt;82083</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182843 / 366224 (49.9265%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116793 / 232976 (50.1309%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61309-&gt;87722</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244834 / 490472 (49.9180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177594 / 354904 (50.0400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67192-&gt;70353</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268477 / 537536 (49.9459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182821 / 366384 (49.8987%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55568-&gt;64352</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221904 / 444544 (49.9172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152138 / 304272 (50.0007%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64385-&gt;54547</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218446 / 436376 (50.0591%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163697 / 327960 (49.9137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56427-&gt;59437</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225684 / 451416 (49.9947%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126685 / 253688 (49.9373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-8, 10-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70428-&gt;63895</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255439 / 511160 (49.9724%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170573 / 340504 (50.0943%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64009-&gt;56458</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225827 / 451664 (49.9989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165146 / 330064 (50.0345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64379-&gt;58915</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235772 / 471320 (50.0238%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128949 / 257416 (50.0936%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62874-&gt;86055</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252111 / 502992 (50.1223%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166356 / 331632 (50.1628%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53504-&gt;45506</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181453 / 364048 (49.8432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145174 / 290432 (49.9855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67898-&gt;72957</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271426 / 543184 (49.9694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201240 / 403160 (49.9157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76352-&gt;78812</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305482 / 610816 (50.0121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215379 / 430208 (50.0639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49445-&gt;80475</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197814 / 395560 (50.0086%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130775 / 261800 (49.9523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59041-&gt;63225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236049 / 472328 (49.9757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134845 / 268584 (50.2059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75586-&gt;84001</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302067 / 604688 (49.9542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231490 / 462240 (50.0800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25, 27-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82380-&gt;86824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329797 / 659040 (50.0420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222857 / 444848 (50.0973%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93931-&gt;84033</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335767 / 672264 (49.9457%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252042 / 504024 (50.0060%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47391-&gt;44730</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178911 / 357840 (49.9975%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81898 / 163824 (49.9915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83424-&gt;76937</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307550 / 615496 (49.9678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224003 / 448368 (49.9596%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96961-&gt;70157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280618 / 561256 (49.9982%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203483 / 407048 (49.9899%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92592-&gt;56531</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226443 / 452248 (50.0705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162916 / 325944 (49.9828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72784-&gt;99238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291129 / 582272 (49.9988%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242870 / 486352 (49.9371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22, 24-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48559-&gt;69296</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194117 / 388472 (49.9694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127376 / 254504 (50.0487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52913-&gt;73849</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211756 / 423304 (50.0246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146373 / 293224 (49.9185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81870-&gt;52816</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211436 / 422528 (50.0407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144379 / 288032 (50.1260%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17, 19-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66067-&gt;70248</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263897 / 528536 (49.9298%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170023 / 341088 (49.8473%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56842-&gt;87972</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227326 / 454736 (49.9908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182179 / 365264 (49.8760%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50876-&gt;84525</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203300 / 407008 (49.9499%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141968 / 283616 (50.0564%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55713-&gt;75745</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222766 / 445704 (49.9807%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147017 / 293992 (50.0071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58651-&gt;57937</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231712 / 463496 (49.9922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119740 / 239592 (49.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47171-&gt;81123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188332 / 377368 (49.9067%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92256 / 184760 (49.9329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79492-&gt;67995</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272436 / 543960 (50.0838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188106 / 376344 (49.9825%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55874-&gt;93757</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223725 / 446992 (50.0512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183842 / 367472 (50.0288%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44775-&gt;58772</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178639 / 358200 (49.8713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95710 / 192232 (49.7888%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96375-&gt;66786</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267109 / 534288 (49.9934%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194062 / 388032 (50.0119%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44341-&gt;43468</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173667 / 347744 (49.9410%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100689 / 201880 (49.8757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63139-&gt;62378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249703 / 499024 (50.0383%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195802 / 391264 (50.0434%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51350-&gt;64718</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204899 / 410800 (49.8780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135045 / 270368 (49.9486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65345-&gt;69502</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261233 / 522760 (49.9719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180968 / 362408 (49.9349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74508-&gt;57237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228853 / 457896 (49.9793%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162626 / 325888 (49.9024%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49564-&gt;49550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198237 / 396400 (50.0093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122518 / 244608 (50.0875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45765-&gt;75651</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182848 / 366120 (49.9421%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143042 / 286856 (49.8654%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72921-&gt;54157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216857 / 433256 (50.0529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160104 / 319864 (50.0538%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71277-&gt;49979</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200107 / 399832 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156479 / 313416 (49.9269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68841-&gt;62868</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252323 / 502944 (50.1692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175895 / 351296 (50.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65922-&gt;66402</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263950 / 527376 (50.0497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169835 / 339600 (50.0103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62283-&gt;93049</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248995 / 498264 (49.9725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212441 / 425128 (49.9711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57279-&gt;70459</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229279 / 458232 (50.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142846 / 286344 (49.8862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105909-&gt;83275</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332698 / 666200 (49.9397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269148 / 538504 (49.9807%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43333-&gt;67875</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173475 / 346664 (50.0413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116103 / 232472 (49.9428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43971-&gt;64411</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175600 / 351768 (49.9193%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111116 / 221928 (50.0685%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49373-&gt;73050</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197941 / 394984 (50.1137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142286 / 284920 (49.9389%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71140-&gt;41696</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167110 / 333568 (50.0977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112929 / 226912 (49.7678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56037-&gt;78979</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223857 / 448296 (49.9351%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172060 / 344520 (49.9419%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62115-&gt;84837</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248524 / 496920 (50.0129%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174149 / 348488 (49.9727%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41145-&gt;49419</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164341 / 329160 (49.9274%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121276 / 242344 (50.0429%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74402-&gt;51162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205004 / 409296 (50.0870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120860 / 241696 (50.0050%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51904-&gt;34453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137806 / 275624 (49.9978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93988 / 187944 (50.0085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38621-&gt;84781</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154753 / 308968 (50.0871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123559 / 246856 (50.0531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62895-&gt;77950</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251733 / 503160 (50.0304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142449 / 285064 (49.9709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54006-&gt;92655</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216042 / 432048 (50.0042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153848 / 308112 (49.9325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66256-&gt;66155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264371 / 529240 (49.9530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173803 / 348616 (49.8551%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90411-&gt;54430</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217948 / 435440 (50.0524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154926 / 309568 (50.0459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63363-&gt;45376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180718 / 363008 (49.7835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118698 / 236848 (50.1157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77155-&gt;83030</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308597 / 617240 (49.9963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216450 / 432712 (50.0217%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49462-&gt;80553</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197932 / 395696 (50.0212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152479 / 304208 (50.1233%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56066-&gt;48034</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191576 / 384272 (49.8543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159151 / 317856 (50.0702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67729-&gt;49190</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196886 / 393520 (50.0320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148772 / 297488 (50.0094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60090-&gt;83687</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240855 / 480720 (50.1030%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189039 / 377200 (50.1164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52944-&gt;70819</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211623 / 423552 (49.9639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179591 / 358976 (50.0287%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54102-&gt;41513</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166100 / 332104 (50.0145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109627 / 219312 (49.9868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47273-&gt;90686</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189535 / 378184 (50.1171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166246 / 332728 (49.9645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45981-&gt;62184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184082 / 367848 (50.0430%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116797 / 234232 (49.8638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52405-&gt;57451</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209073 / 419240 (49.8695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112851 / 225448 (50.0563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65017-&gt;42632</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170736 / 341056 (50.0610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132753 / 265728 (49.9582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57803-&gt;76218</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231047 / 462424 (49.9643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160286 / 320584 (49.9981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81369-&gt;72602</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290181 / 580816 (49.9609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198275 / 396416 (50.0169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87619-&gt;48296</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193519 / 386368 (50.0867%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154989 / 310304 (49.9475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60155-&gt;59654</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238289 / 477232 (49.9315%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145841 / 290216 (50.2526%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70465-&gt;68081</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271436 / 544648 (49.8370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152202 / 304440 (49.9941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85760-&gt;76755</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306601 / 614040 (49.9318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220464 / 440648 (50.0318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79591-&gt;76816</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307457 / 614528 (50.0314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179323 / 357984 (50.0925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50887-&gt;72165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203323 / 407096 (49.9447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130156 / 259992 (50.0615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92983-&gt;51265</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205168 / 410120 (50.0263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152772 / 305192 (50.0577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58826-&gt;47948</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191634 / 383584 (49.9588%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108477 / 217280 (49.9250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80099-&gt;64601</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258625 / 516808 (50.0428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158128 / 315608 (50.1027%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68895-&gt;63604</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254187 / 508832 (49.9550%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170026 / 341296 (49.8178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82128-&gt;69736</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279048 / 557888 (50.0186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174799 / 349104 (50.0708%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78366-&gt;88691</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312871 / 626928 (49.9054%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222247 / 445424 (49.8956%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56541-&gt;52817</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210829 / 422536 (49.8961%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139767 / 280824 (49.7703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57058-&gt;76758</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228220 / 456464 (49.9974%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132899 / 266096 (49.9440%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62057-&gt;81849</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247909 / 496456 (49.9357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162510 / 324344 (50.1042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83209-&gt;41538</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166539 / 332304 (50.1165%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108406 / 216992 (49.9585%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88213-&gt;73266</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292788 / 586128 (49.9529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232126 / 463600 (50.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45836-&gt;87127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183124 / 366688 (49.9400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129975 / 259488 (50.0890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52566-&gt;74877</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210357 / 420528 (50.0221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126259 / 251840 (50.1346%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33691-&gt;70278</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134726 / 269528 (49.9859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122046 / 244216 (49.9746%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65605-&gt;58453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234070 / 467624 (50.0552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142441 / 284792 (50.0158%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56880-&gt;88349</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227586 / 455040 (50.0145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189390 / 380224 (49.8101%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58752-&gt;79685</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234670 / 470016 (49.9281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147127 / 294304 (49.9915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54751-&gt;75197</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219066 / 438008 (50.0142%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167583 / 335352 (49.9723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71411-&gt;67823</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271365 / 542584 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171271 / 342280 (50.0383%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71655-&gt;76680</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287822 / 573240 (50.2097%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173125 / 345952 (50.0431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88529-&gt;69140</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277457 / 553120 (50.1622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184322 / 369136 (49.9334%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50836-&gt;67104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203713 / 406688 (50.0907%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112126 / 225168 (49.7966%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51623-&gt;62187</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206920 / 412984 (50.1036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91565 / 182872 (50.0705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37475-&gt;45386</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149528 / 299800 (49.8759%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107635 / 215272 (49.9995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43844-&gt;72503</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175780 / 350752 (50.1152%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120360 / 240912 (49.9602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72306-&gt;75400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289343 / 578448 (50.0206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214287 / 428144 (50.0502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73810-&gt;57603</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230511 / 460824 (50.0215%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159842 / 319288 (50.0620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48673-&gt;57445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194615 / 389384 (49.9802%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139615 / 279496 (49.9524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42060-&gt;62922</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167892 / 336480 (49.8966%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115906 / 231296 (50.1115%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64919-&gt;65125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259398 / 519352 (49.9465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191421 / 382344 (50.0651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69712-&gt;72638</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279266 / 557696 (50.0750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183384 / 366688 (50.0109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55424-&gt;60465</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221949 / 443392 (50.0571%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155633 / 312408 (49.8172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95070-&gt;31133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124624 / 249064 (50.0369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112355 / 224504 (50.0459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70136-&gt;53685</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214653 / 429480 (49.9797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174741 / 350024 (49.9226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-6, 8-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54494-&gt;83827</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218179 / 435952 (50.0466%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132071 / 265072 (49.8246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69606-&gt;80872</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278621 / 556848 (50.0354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202651 / 405536 (49.9711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83447-&gt;69543</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277670 / 556344 (49.9098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176826 / 353928 (49.9610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64993-&gt;73056</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259636 / 519944 (49.9354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176691 / 353288 (50.0133%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86003-&gt;65508</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262506 / 524064 (50.0904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194594 / 388976 (50.0273%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51387-&gt;61254</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205788 / 411096 (50.0584%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155760 / 311928 (49.9346%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68127-&gt;79661</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272804 / 545016 (50.0543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179414 / 358328 (50.0698%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61885-&gt;53490</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213614 / 427920 (49.9191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145930 / 291296 (50.0968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53634-&gt;59112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214027 / 429072 (49.8814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158537 / 317008 (50.0104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77818-&gt;59404</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238048 / 475232 (50.0909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194622 / 389360 (49.9851%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80073-&gt;81388</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320117 / 640584 (49.9727%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196226 / 392472 (49.9975%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75472-&gt;72381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289954 / 579048 (50.0743%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168048 / 336064 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43528-&gt;65915</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174222 / 348224 (50.0316%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116135 / 232176 (50.0202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54477-&gt;76401</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217772 / 435816 (49.9688%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151670 / 302872 (50.0773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83441-&gt;64426</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258472 / 515408 (50.1490%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160428 / 320512 (50.0537%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85392-&gt;69793</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278801 / 558344 (49.9336%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217664 / 435400 (49.9917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78799-&gt;90440</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315571 / 630392 (50.0595%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249165 / 498896 (49.9433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55364-&gt;52659</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210684 / 421272 (50.0114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168746 / 336632 (50.1277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81228-&gt;45364</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181392 / 362912 (49.9824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156748 / 313344 (50.0243%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79311-&gt;46819</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187893 / 374552 (50.1647%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130425 / 261000 (49.9713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60906-&gt;61611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243246 / 487248 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135682 / 271352 (50.0022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59145-&gt;66507</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236400 / 473160 (49.9620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137338 / 274328 (50.0634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51869-&gt;55534</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207656 / 414952 (50.0434%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144858 / 289552 (50.0283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58953-&gt;48427</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194325 / 387416 (50.1593%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121572 / 241864 (50.2646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81960-&gt;56023</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224112 / 448184 (50.0045%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158708 / 317704 (49.9547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95084-&gt;49994</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199800 / 399952 (49.9560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135314 / 269856 (50.1430%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43049-&gt;78489</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172072 / 344392 (49.9640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113891 / 228088 (49.9329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68603-&gt;62954</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252195 / 503632 (50.0753%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171025 / 342208 (49.9769%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61144-&gt;46626</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186996 / 373008 (50.1319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124986 / 249664 (50.0617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52013-&gt;77402</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208398 / 416104 (50.0832%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114598 / 228824 (50.0813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43238-&gt;62974</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172837 / 345904 (49.9668%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116549 / 233712 (49.8686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46606-&gt;81535</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186297 / 372848 (49.9659%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140505 / 280752 (50.0459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58825-&gt;72635</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235870 / 470600 (50.1211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125119 / 250424 (49.9629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69631-&gt;43261</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172814 / 346088 (49.9335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119465 / 239576 (49.8652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51150-&gt;67029</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204195 / 409200 (49.9010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155656 / 310784 (50.0849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77092-&gt;45711</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183151 / 365688 (50.0840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139597 / 280168 (49.8262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61206-&gt;93494</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244752 / 489648 (49.9853%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186339 / 372320 (50.0481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76226-&gt;63950</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256075 / 511600 (50.0538%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140020 / 279536 (50.0901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65794-&gt;34163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136610 / 273304 (49.9846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92604 / 184504 (50.1908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52862-&gt;49080</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196291 / 392640 (49.9926%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131780 / 263360 (50.0380%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65477-&gt;41747</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167103 / 333976 (50.0344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137538 / 274872 (50.0371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55235-&gt;105000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220798 / 441880 (49.9679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178732 / 357192 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-2, 4-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88929-&gt;55899</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222869 / 447192 (49.8374%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163032 / 326104 (49.9939%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41585-&gt;83722</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166127 / 332680 (49.9360%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129103 / 258200 (50.0012%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65520-&gt;50121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200221 / 400968 (49.9344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151849 / 303736 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60582-&gt;66574</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241528 / 484656 (49.8349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173966 / 348640 (49.8985%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68461-&gt;90715</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273998 / 547688 (50.0281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199162 / 398744 (49.9473%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48712-&gt;82649</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195126 / 389696 (50.0713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157466 / 314592 (50.0540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89033-&gt;55582</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222743 / 444656 (50.0933%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172680 / 345008 (50.0510%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76292-&gt;70429</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281154 / 563432 (49.9003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196410 / 393688 (49.8898%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59645-&gt;36233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144447 / 289864 (49.8327%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125963 / 252008 (49.9837%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69927-&gt;69926</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279743 / 559408 (50.0070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164131 / 327552 (50.1084%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75061-&gt;57865</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231209 / 462920 (49.9458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150166 / 300120 (50.0353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63417-&gt;61851</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247255 / 494808 (49.9699%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184958 / 369976 (49.9919%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70296-&gt;74007</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280805 / 562368 (49.9326%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188287 / 376416 (50.0210%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76358-&gt;40138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160511 / 321104 (49.9872%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89084 / 178752 (49.8366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61630-&gt;90477</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246055 / 493040 (49.9057%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191606 / 382000 (50.1586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69597-&gt;42040</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168435 / 336320 (50.0818%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96826 / 193904 (49.9350%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53148-&gt;50252</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201140 / 402016 (50.0328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129152 / 257952 (50.0682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58994-&gt;82635</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235762 / 471952 (49.9547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170009 / 339600 (50.0615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55213-&gt;64722</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221029 / 441704 (50.0401%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140573 / 280632 (50.0916%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72945-&gt;52489</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209700 / 419912 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176915 / 353128 (50.0994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56819-&gt;46509</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186199 / 372072 (50.0438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111422 / 222264 (50.1305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-10, 12-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79008-&gt;65454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262150 / 523632 (50.0638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178625 / 357248 (50.0003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93628-&gt;83590</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334197 / 668720 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257098 / 513968 (50.0222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19, 21-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56914-&gt;57713</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227844 / 455312 (50.0413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134666 / 269632 (49.9444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71944-&gt;61807</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246960 / 494456 (49.9458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193869 / 387368 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77237-&gt;60638</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243171 / 485104 (50.1276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175629 / 350352 (50.1293%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80280-&gt;46608</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186558 / 372864 (50.0338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129909 / 260144 (49.9373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83097-&gt;69638</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278370 / 557104 (49.9673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177978 / 356768 (49.8862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81326-&gt;66098</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264878 / 528784 (50.0919%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202008 / 404320 (49.9624%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45289-&gt;55802</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180223 / 362312 (49.7425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115581 / 231432 (49.9417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57388-&gt;57558</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229623 / 459104 (50.0155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157524 / 314304 (50.1184%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41159-&gt;85819</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164380 / 329272 (49.9223%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133991 / 268568 (49.8909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84882-&gt;70507</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281537 / 564056 (49.9130%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169913 / 340856 (49.8489%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54628-&gt;67514</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218541 / 437024 (50.0066%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143555 / 286992 (50.0206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78875-&gt;57989</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231256 / 463912 (49.8491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181970 / 364088 (49.9797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63210-&gt;83347</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253297 / 505680 (50.0904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194107 / 389216 (49.8713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80935-&gt;53098</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212180 / 424784 (49.9501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158892 / 317968 (49.9711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90540-&gt;56919</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228077 / 455352 (50.0881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211780 / 423768 (49.9755%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79397-&gt;51070</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204078 / 408560 (49.9506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144633 / 288608 (50.1140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67573-&gt;44995</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179710 / 359960 (49.9250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136978 / 273464 (50.0900%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65171-&gt;49169</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196993 / 393352 (50.0806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134570 / 269576 (49.9191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60493-&gt;62577</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241524 / 483944 (49.9074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156064 / 312072 (50.0090%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79631-&gt;67143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269128 / 537144 (50.1035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194882 / 389848 (49.9892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63203-&gt;46002</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183952 / 368016 (49.9848%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119771 / 239008 (50.1117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39472-&gt;63711</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158216 / 315776 (50.1039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116330 / 232896 (49.9493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90007-&gt;77430</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310395 / 619440 (50.1090%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235212 / 470552 (49.9864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92460-&gt;75076</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299657 / 600608 (49.8923%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229935 / 460192 (49.9650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81024-&gt;82168</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324048 / 648192 (49.9926%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235338 / 470272 (50.0430%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86350-&gt;41886</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167792 / 335088 (50.0740%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118424 / 236160 (50.1457%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57161-&gt;70049</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228862 / 457288 (50.0477%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151458 / 302920 (49.9993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80498-&gt;43320</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173728 / 346560 (50.1293%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107198 / 215296 (49.7910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61075-&gt;45454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181962 / 363632 (50.0402%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126344 / 253216 (49.8957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-6, 8-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45849-&gt;77795</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183701 / 366792 (50.0832%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123988 / 247416 (50.1132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48784-&gt;52405</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195329 / 390272 (50.0495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123298 / 246744 (49.9700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82772-&gt;78811</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314760 / 630488 (49.9232%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218310 / 436640 (49.9977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65890-&gt;89399</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263852 / 527120 (50.0554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191576 / 383360 (49.9729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76858-&gt;87603</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308201 / 614864 (50.1251%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223321 / 446288 (50.0397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78954-&gt;64294</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257103 / 514352 (49.9858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146571 / 292704 (50.0748%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84826-&gt;66608</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266203 / 532864 (49.9570%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172766 / 345856 (49.9532%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67457-&gt;81403</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269671 / 539656 (49.9709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185308 / 370616 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66420-&gt;85309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265976 / 531360 (50.0557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194617 / 388768 (50.0599%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77050-&gt;59045</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236094 / 472360 (49.9818%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183641 / 367560 (49.9622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72185-&gt;82942</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288567 / 577480 (49.9700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204982 / 409672 (50.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70372-&gt;59175</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236716 / 473400 (50.0034%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186225 / 372616 (49.9777%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51126-&gt;71839</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204536 / 409008 (50.0078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125792 / 250832 (50.1499%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79245-&gt;68934</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275247 / 551472 (49.9113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171683 / 342576 (50.1153%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71328-&gt;49284</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197200 / 394272 (50.0162%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145901 / 292560 (49.8705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61879-&gt;78781</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247718 / 495032 (50.0408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187982 / 376440 (49.9368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79436-&gt;72264</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289268 / 578112 (50.0367%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198721 / 397008 (50.0547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73458-&gt;74109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293616 / 587664 (49.9632%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226789 / 452768 (50.0894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58886-&gt;71958</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235807 / 471088 (50.0558%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147909 / 296176 (49.9396%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71630-&gt;50901</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203478 / 407208 (49.9691%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144826 / 290184 (49.9083%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72504-&gt;47127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188151 / 377016 (49.9053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136907 / 274056 (49.9558%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66356-&gt;48102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192838 / 384816 (50.1117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133532 / 266864 (50.0375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81737-&gt;59493</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238819 / 475944 (50.1780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166838 / 334008 (49.9503%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48000-&gt;75732</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191848 / 384000 (49.9604%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149051 / 297072 (50.1734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18, 20-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66881-&gt;63280</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253117 / 506240 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193930 / 388336 (49.9387%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61715-&gt;54044</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215660 / 432352 (49.8807%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164609 / 329472 (49.9615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60093-&gt;73210</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240073 / 480744 (49.9378%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169743 / 339224 (50.0386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56600-&gt;53081</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212457 / 424648 (50.0313%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160596 / 321288 (49.9851%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61685-&gt;83539</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246337 / 493480 (49.9183%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168710 / 338056 (49.9059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54712-&gt;54118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216342 / 432944 (49.9700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136612 / 273184 (50.0073%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53237-&gt;74017</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212781 / 425896 (49.9608%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129168 / 257800 (50.1040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65873-&gt;74545</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263315 / 526984 (49.9664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167334 / 334904 (49.9648%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75316-&gt;72151</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288031 / 577208 (49.9007%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204033 / 407720 (50.0424%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63802-&gt;56922</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227165 / 455376 (49.8851%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136675 / 273552 (49.9631%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63195-&gt;71058</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252809 / 505560 (50.0057%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171616 / 343248 (49.9977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88768-&gt;70444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281903 / 563552 (50.0225%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210218 / 420848 (49.9511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35081-&gt;58501</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140321 / 280648 (49.9989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91358 / 182920 (49.9442%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83964-&gt;53635</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214585 / 429080 (50.0105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133258 / 266104 (50.0774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61185-&gt;45319</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181699 / 362552 (50.1167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113752 / 227704 (49.9561%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85497-&gt;74895</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299955 / 599160 (50.0626%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213282 / 426664 (49.9883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54125-&gt;67009</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216328 / 433000 (49.9603%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134680 / 269656 (49.9451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46271-&gt;48957</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185240 / 370168 (50.0421%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137672 / 274952 (50.0713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78879-&gt;72350</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289776 / 578800 (50.0650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175818 / 351536 (50.0142%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79961-&gt;69919</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279481 / 559352 (49.9651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195560 / 390984 (50.0174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64971-&gt;81040</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260104 / 519768 (50.0423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175100 / 349504 (50.0996%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72681-&gt;37808</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151573 / 302464 (50.1127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95093 / 190112 (50.0195%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72186-&gt;80912</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288933 / 577488 (50.0327%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173887 / 348944 (49.8324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74862-&gt;47175</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188966 / 377400 (50.0705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166899 / 333192 (50.0909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66142-&gt;46932</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187632 / 375456 (49.9744%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120869 / 241008 (50.1514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86382-&gt;60930</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243271 / 487440 (49.9079%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167575 / 335744 (49.9115%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47467-&gt;82094</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189377 / 379736 (49.8707%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144407 / 289096 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68209-&gt;80180</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272464 / 545672 (49.9318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194794 / 390072 (49.9380%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54141-&gt;75981</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216681 / 433128 (50.0270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143070 / 286728 (49.8975%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45005-&gt;47521</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180088 / 360040 (50.0189%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115500 / 231224 (49.9516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57867-&gt;48733</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195150 / 389864 (50.0559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137657 / 274584 (50.1329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63118-&gt;64678</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252328 / 504944 (49.9715%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164368 / 328384 (50.0536%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56243-&gt;51259</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205093 / 410072 (50.0139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141217 / 282904 (49.9169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57749-&gt;70963</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231399 / 461992 (50.0872%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154542 / 308280 (50.1304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83552-&gt;77053</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307817 / 616424 (49.9359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242613 / 485008 (50.0225%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64683-&gt;69946</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258672 / 517464 (49.9884%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141519 / 282584 (50.0803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82132-&gt;63721</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254755 / 509768 (49.9747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174436 / 348888 (49.9977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53633-&gt;73328</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215145 / 429064 (50.1429%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160881 / 321208 (50.0862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53270-&gt;88156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213144 / 426160 (50.0150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152026 / 304768 (49.8825%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44367-&gt;50712</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177837 / 354936 (50.1040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125538 / 250952 (50.0247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65598-&gt;41979</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168016 / 335832 (50.0298%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124198 / 248120 (50.0556%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47984-&gt;77720</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191947 / 383872 (50.0029%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133900 / 266448 (50.2537%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58121-&gt;45743</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183331 / 365944 (50.0981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126539 / 252232 (50.1677%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63628-&gt;46239</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184464 / 369912 (49.8670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134692 / 270168 (49.8549%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52681-&gt;89894</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210054 / 421448 (49.8410%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166699 / 333688 (49.9565%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67421-&gt;72025</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269835 / 539368 (50.0280%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175022 / 350376 (49.9526%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65432-&gt;57792</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230765 / 462336 (49.9128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187089 / 373376 (50.1074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75691-&gt;69524</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278029 / 556192 (49.9880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225832 / 451632 (50.0035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79194-&gt;88426</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317604 / 633552 (50.1307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254667 / 508832 (50.0493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53861-&gt;64064</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215916 / 430888 (50.1095%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158302 / 316376 (50.0360%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80943-&gt;67327</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269324 / 538616 (50.0030%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188827 / 377192 (50.0612%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54465-&gt;81942</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218060 / 435720 (50.0459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143359 / 285992 (50.1269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77792-&gt;65670</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262675 / 525360 (49.9990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173167 / 347456 (49.8385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80606-&gt;49718</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198919 / 397744 (50.0118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151226 / 301536 (50.1519%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89572-&gt;70475</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281734 / 563800 (49.9706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208848 / 418456 (49.9092%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71602-&gt;62393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249815 / 499144 (50.0487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173207 / 346424 (49.9986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59398-&gt;74275</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237534 / 475184 (49.9878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151880 / 303536 (50.0369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69260-&gt;75236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276717 / 554080 (49.9417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187928 / 374688 (50.1559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86172-&gt;62394</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248861 / 499152 (49.8568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213710 / 425616 (50.2119%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60613-&gt;66354</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242627 / 484904 (50.0361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173803 / 346664 (50.1359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">2-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74795-&gt;82793</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299273 / 598360 (50.0155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222602 / 445016 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77934-&gt;63237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252585 / 505896 (49.9282%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182610 / 365320 (49.9863%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57580-&gt;70543</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230452 / 460640 (50.0287%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133042 / 266032 (50.0098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66411-&gt;74845</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265712 / 531288 (50.0128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143367 / 286456 (50.0485%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73780-&gt;69104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276182 / 552832 (49.9577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192030 / 384736 (49.9121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76474-&gt;60252</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240540 / 482016 (49.9029%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152231 / 305584 (49.8164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20, 22-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52505-&gt;81669</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209988 / 420040 (49.9924%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145963 / 292040 (49.9805%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69221-&gt;86297</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276702 / 553768 (49.9671%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209309 / 418712 (49.9888%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64003-&gt;73277</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255656 / 512024 (49.9305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167784 / 336472 (49.8657%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100553-&gt;87320</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349078 / 698560 (49.9711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259681 / 518120 (50.1199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-6, 8-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58679-&gt;65098</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234679 / 469432 (49.9921%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145835 / 290312 (50.2339%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42538-&gt;72320</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170231 / 340304 (50.0232%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110666 / 221760 (49.9035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67286-&gt;81398</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269299 / 538288 (50.0288%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174143 / 347824 (50.0664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63998-&gt;38708</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155259 / 309664 (50.1379%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117904 / 235968 (49.9661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74652-&gt;78459</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298493 / 597216 (49.9807%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181117 / 362800 (49.9220%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67154-&gt;88844</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268479 / 537232 (49.9745%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166728 / 333744 (49.9569%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80437-&gt;69085</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275902 / 552680 (49.9207%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184510 / 369000 (50.0027%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54193-&gt;65498</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216860 / 433544 (50.0203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154214 / 308360 (50.0110%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52229-&gt;37057</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148395 / 296456 (50.0563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99682 / 199576 (49.9469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75189-&gt;61474</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245379 / 491792 (49.8949%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184479 / 369216 (49.9651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">2-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91788-&gt;65826</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263039 / 526608 (49.9497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204977 / 410496 (49.9340%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54212-&gt;55829</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217002 / 433696 (50.0355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125253 / 249672 (50.1670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62082-&gt;83202</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248531 / 496656 (50.0409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186231 / 372800 (49.9547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76853-&gt;67060</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268465 / 536480 (50.0419%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183704 / 367056 (50.0479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60387-&gt;71897</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241340 / 483096 (49.9569%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174143 / 348312 (49.9963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83560-&gt;68002</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271823 / 544016 (49.9660%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198463 / 398112 (49.8510%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75710-&gt;89035</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302518 / 605680 (49.9468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213778 / 426856 (50.0820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65484-&gt;64083</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256242 / 512664 (49.9824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165103 / 331504 (49.8042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74078-&gt;56391</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225657 / 451128 (50.0206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152298 / 305784 (49.8057%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69387-&gt;77303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277240 / 555096 (49.9445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191478 / 383448 (49.9358%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81135-&gt;48580</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194819 / 388640 (50.1284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131293 / 262688 (49.9806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41049-&gt;84366</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164381 / 328392 (50.0563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108311 / 215704 (50.2128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55365-&gt;61048</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221176 / 442920 (49.9359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151437 / 302544 (50.0545%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85764-&gt;56331</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225358 / 450648 (50.0075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151266 / 302904 (49.9386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59100-&gt;74829</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236580 / 472800 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156540 / 313232 (49.9757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64989-&gt;65069</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259842 / 519912 (49.9781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173694 / 348296 (49.8697%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58945-&gt;66067</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235598 / 471560 (49.9614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145443 / 290456 (50.0740%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48996-&gt;79152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195590 / 391968 (49.8995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135305 / 271024 (49.9236%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83292-&gt;65772</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262954 / 526176 (49.9745%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183695 / 366976 (50.0564%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68425-&gt;49981</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200374 / 399848 (50.1125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163899 / 327784 (50.0021%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53527-&gt;77677</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214240 / 428216 (50.0308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159444 / 318552 (50.0527%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64262-&gt;80701</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256991 / 514096 (49.9889%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166304 / 332960 (49.9471%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68532-&gt;64619</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258607 / 516952 (50.0253%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167595 / 335808 (49.9080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60670-&gt;91272</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243683 / 485360 (50.2067%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187626 / 375088 (50.0219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89126-&gt;58102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232060 / 464816 (49.9251%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172800 / 344944 (50.0951%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43921-&gt;58980</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175774 / 351368 (50.0256%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113362 / 226744 (49.9956%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92890-&gt;63614</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254604 / 508912 (50.0291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187775 / 375424 (50.0168%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70665-&gt;66114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264953 / 528912 (50.0940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160357 / 320576 (50.0215%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58218-&gt;45660</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182370 / 365280 (49.9261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138593 / 276576 (50.1103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52513-&gt;53353</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209640 / 420104 (49.9019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119014 / 238392 (49.9237%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44294-&gt;90649</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177173 / 354352 (49.9992%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146102 / 291536 (50.1146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62662-&gt;46040</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184422 / 368320 (50.0711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132507 / 265520 (49.9047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86334-&gt;51342</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204883 / 410736 (49.8819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162257 / 325216 (49.8921%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77189-&gt;52678</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210555 / 421424 (49.9627%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146114 / 292144 (50.0144%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62484-&gt;55352</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220950 / 442816 (49.8966%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156745 / 312832 (50.1052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66082-&gt;81466</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264532 / 528656 (50.0386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170955 / 341040 (50.1276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45410-&gt;79615</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181463 / 363280 (49.9513%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119216 / 238304 (50.0269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64882-&gt;54445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217556 / 435560 (49.9486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151951 / 303464 (50.0722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46041-&gt;71398</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184068 / 368328 (49.9739%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148816 / 297336 (50.0498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84159-&gt;76186</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305177 / 609488 (50.0710%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220026 / 440368 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66683-&gt;54592</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218123 / 436736 (49.9439%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147383 / 295104 (49.9427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55011-&gt;42326</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168990 / 338608 (49.9073%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126310 / 252800 (49.9644%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78856-&gt;77762</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311406 / 622096 (50.0575%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214298 / 428768 (49.9799%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65737-&gt;46556</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186493 / 372448 (50.0722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108699 / 217760 (49.9169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70195-&gt;55849</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223471 / 446792 (50.0168%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156568 / 312616 (50.0832%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76382-&gt;60837</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243187 / 486696 (49.9669%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170053 / 340152 (49.9932%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57544-&gt;83162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229927 / 460352 (49.9459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133292 / 265968 (50.1158%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54627-&gt;41255</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164974 / 330040 (49.9861%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105553 / 211864 (49.8211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66089-&gt;66226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264685 / 528712 (50.0622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169509 / 339080 (49.9909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49550-&gt;76706</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198730 / 396400 (50.1337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141197 / 283472 (49.8099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68006-&gt;73182</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272050 / 544048 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189236 / 378640 (49.9778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37109-&gt;67990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148151 / 296872 (49.9040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107587 / 216088 (49.7885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75516-&gt;54550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217763 / 436400 (49.8999%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157243 / 314224 (50.0417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66248-&gt;71893</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265030 / 529984 (50.0072%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147463 / 293488 (50.2450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84870-&gt;47805</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190844 / 382440 (49.9017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136303 / 272520 (50.0158%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74157-&gt;69486</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277865 / 555888 (49.9858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181152 / 362400 (49.9868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44236-&gt;54932</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176543 / 353888 (49.8867%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124585 / 249040 (50.0261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49040-&gt;85171</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196097 / 392320 (49.9839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159951 / 317840 (50.3244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78326-&gt;56101</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224474 / 448808 (50.0156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175294 / 351080 (49.9299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50760-&gt;46673</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186702 / 373384 (50.0027%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135540 / 271016 (50.0118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58601-&gt;51881</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207749 / 415048 (50.0542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149886 / 300136 (49.9394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86869-&gt;44550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177885 / 356400 (49.9116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129616 / 258624 (50.1175%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53156-&gt;88794</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212932 / 425248 (50.0724%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152432 / 305376 (49.9162%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49116-&gt;96203</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196562 / 392928 (50.0249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150526 / 300960 (50.0153%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46523-&gt;76676</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185945 / 372184 (49.9605%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121140 / 242008 (50.0562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65934-&gt;92146</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264040 / 527472 (50.0576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188672 / 376992 (50.0467%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66295-&gt;54681</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219071 / 437448 (50.0793%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182986 / 366200 (49.9689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53696-&gt;49120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196620 / 392960 (50.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131482 / 262656 (50.0586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54770-&gt;100242</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219048 / 438160 (49.9927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181569 / 362112 (50.1417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60969-&gt;95503</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244219 / 487752 (50.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184169 / 368696 (49.9515%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73304-&gt;55289</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221605 / 442312 (50.1015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138568 / 277144 (49.9986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89302-&gt;56990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227750 / 455920 (49.9539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150045 / 300256 (49.9724%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84443-&gt;65292</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261559 / 522336 (50.0749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223010 / 445648 (50.0417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59768-&gt;86035</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238810 / 478144 (49.9452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182507 / 366080 (49.8544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64238-&gt;59213</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237190 / 473704 (50.0714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112235 / 224920 (49.9000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73756-&gt;77299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294267 / 590048 (49.8717%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161448 / 322608 (50.0446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74537-&gt;72161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288382 / 577288 (49.9546%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178105 / 357304 (49.8469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44560-&gt;39453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158174 / 315624 (50.1147%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106284 / 212728 (49.9624%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68706-&gt;111568</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274330 / 549648 (49.9101%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222413 / 444416 (50.0461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71756-&gt;50912</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204020 / 407296 (50.0913%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165358 / 330464 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61854-&gt;38014</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152142 / 304112 (50.0283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131454 / 262656 (50.0480%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54516-&gt;81869</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217733 / 436128 (49.9241%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164827 / 330304 (49.9016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-11, 13-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57896-&gt;83981</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231955 / 463168 (50.0801%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184880 / 369536 (50.0303%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55370-&gt;86966</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221776 / 442960 (50.0668%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158921 / 317520 (50.0507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46908-&gt;47877</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187497 / 375264 (49.9640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117307 / 235344 (49.8449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83039-&gt;80859</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323274 / 646872 (49.9750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244736 / 490744 (49.8704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80133-&gt;74550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299080 / 596400 (50.1476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202773 / 406776 (49.8488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70389-&gt;65357</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261328 / 522856 (49.9809%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168416 / 336248 (50.0868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90834-&gt;87671</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351023 / 701368 (50.0483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235194 / 469456 (50.0993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79892-&gt;93406</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319823 / 639136 (50.0399%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242977 / 486592 (49.9344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44659-&gt;54165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178629 / 357272 (49.9980%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124538 / 248728 (50.0700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60597-&gt;65800</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242036 / 484776 (49.9274%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130607 / 261120 (50.0180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61840-&gt;73446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247503 / 494720 (50.0289%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161808 / 323232 (50.0594%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37505-&gt;71557</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150022 / 300040 (50.0007%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82850 / 165272 (50.1295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58553-&gt;61619</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234105 / 468424 (49.9772%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149000 / 297976 (50.0040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56303-&gt;88817</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225190 / 450424 (49.9951%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135895 / 271384 (50.0748%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63781-&gt;51856</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208134 / 414848 (50.1711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134188 / 268992 (49.8855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63921-&gt;65559</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256119 / 511368 (50.0851%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169446 / 337800 (50.1616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74121-&gt;45407</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181757 / 363256 (50.0355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123882 / 247800 (49.9927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57468-&gt;63622</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229820 / 459744 (49.9887%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155187 / 310640 (49.9572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50523-&gt;59723</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202379 / 404184 (50.0710%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128669 / 257224 (50.0222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53107-&gt;66686</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212160 / 424856 (49.9369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157230 / 314744 (49.9549%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57240-&gt;88542</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229307 / 457920 (50.0758%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169790 / 338736 (50.1246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50483-&gt;89148</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201692 / 403864 (49.9406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176076 / 353208 (49.8505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69649-&gt;56308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225185 / 450464 (49.9896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147824 / 296592 (49.8409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76995-&gt;65772</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263406 / 526176 (50.0604%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192976 / 386568 (49.9203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53614-&gt;66230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214324 / 428912 (49.9692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154834 / 310656 (49.8410%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44991-&gt;80199</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180067 / 359928 (50.0286%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117913 / 236328 (49.8938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68567-&gt;39434</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157557 / 315472 (49.9433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114231 / 228544 (49.9821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53343-&gt;83952</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213523 / 426744 (50.0354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176418 / 353112 (49.9609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72534-&gt;62082</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248832 / 496656 (50.1015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183067 / 365760 (50.0511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67424-&gt;65683</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262891 / 525464 (50.0303%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176082 / 352096 (50.0097%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70288-&gt;84336</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281231 / 562304 (50.0140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217308 / 436416 (49.7938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60106-&gt;78088</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240722 / 480848 (50.0620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163693 / 326880 (50.0774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72475-&gt;64416</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257841 / 515328 (50.0343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170745 / 341088 (50.0589%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40567-&gt;94063</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162120 / 324536 (49.9544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144573 / 288888 (50.0447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64603-&gt;69185</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258418 / 516824 (50.0012%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168778 / 338504 (49.8600%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77460-&gt;53433</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213779 / 427464 (50.0110%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149717 / 299528 (49.9843%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63267-&gt;67201</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253514 / 506136 (50.0881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146187 / 292328 (50.0079%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63842-&gt;78239</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255425 / 510736 (50.0112%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189919 / 380104 (49.9650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51529-&gt;54113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206456 / 412232 (50.0825%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149244 / 299176 (49.8850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54165-&gt;68235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217424 / 433320 (50.1763%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143431 / 287096 (49.9592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56689-&gt;66179</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227095 / 453512 (50.0747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152623 / 304728 (50.0850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75703-&gt;66303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265678 / 530424 (50.0879%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190556 / 380888 (50.0294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51309-&gt;43960</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175979 / 351680 (50.0395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127457 / 254464 (50.0884%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77798-&gt;80884</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311102 / 622384 (49.9855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196026 / 391616 (50.0557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62128-&gt;65517</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248742 / 497024 (50.0463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168974 / 338064 (49.9828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71971-&gt;89708</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288089 / 575768 (50.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222252 / 444872 (49.9586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42620-&gt;49858</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170555 / 340960 (50.0220%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113363 / 227648 (49.7975%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80267-&gt;52891</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211289 / 423128 (49.9350%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162109 / 323944 (50.0423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59189-&gt;70130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236747 / 473512 (49.9981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164056 / 327744 (50.0561%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52156-&gt;53766</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208511 / 417248 (49.9729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172807 / 346144 (49.9234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72236-&gt;67574</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270690 / 540592 (50.0729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166399 / 332480 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76249-&gt;59393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237347 / 475144 (49.9526%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141889 / 283496 (50.0497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54584-&gt;44657</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178986 / 357256 (50.1002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126292 / 252048 (50.1063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46726-&gt;73514</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186272 / 373808 (49.8309%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121243 / 242576 (49.9814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55716-&gt;86890</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223222 / 445728 (50.0803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142803 / 285600 (50.0011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52416-&gt;75580</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209020 / 419328 (49.8464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132758 / 267056 (49.7117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60134-&gt;81189</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240607 / 481072 (50.0148%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174661 / 349568 (49.9648%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57504-&gt;57799</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230473 / 460032 (50.0993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155387 / 310192 (50.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82231-&gt;51753</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206576 / 414024 (49.8947%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120988 / 241928 (50.0099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50540-&gt;53047</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201753 / 404320 (49.8993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109373 / 218856 (49.9749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55255-&gt;54685</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219102 / 437480 (50.0827%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110029 / 219928 (50.0296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74391-&gt;93169</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297982 / 595128 (50.0702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210135 / 419432 (50.0999%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71121-&gt;81902</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284195 / 568968 (49.9492%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178440 / 356056 (50.1157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84922-&gt;44375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177621 / 355000 (50.0341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135546 / 271368 (49.9491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57262-&gt;40159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161039 / 321272 (50.1254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122331 / 245112 (49.9082%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59682-&gt;49202</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196958 / 393616 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106905 / 214032 (49.9481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60571-&gt;84504</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243374 / 484568 (50.2249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157681 / 315032 (50.0524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73600-&gt;78985</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294869 / 588800 (50.0797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221160 / 442832 (49.9422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85651-&gt;76783</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306567 / 614264 (49.9080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223783 / 447768 (49.9774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61355-&gt;47302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188164 / 378416 (49.7241%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127117 / 254000 (50.0461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54237-&gt;86378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216049 / 433896 (49.7928%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123223 / 246568 (49.9753%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81149-&gt;72529</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290427 / 580232 (50.0536%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202244 / 404600 (49.9862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79376-&gt;52979</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212442 / 423832 (50.1241%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142485 / 285336 (49.9359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71254-&gt;41329</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165573 / 330632 (50.0777%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127592 / 255576 (49.9233%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104170-&gt;77309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308855 / 618472 (49.9384%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254000 / 508952 (49.9065%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82410-&gt;55755</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223177 / 446040 (50.0352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170224 / 339784 (50.0977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57684-&gt;74621</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230111 / 461472 (49.8646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201217 / 402024 (50.0510%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46594-&gt;68086</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186743 / 372752 (50.0985%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121036 / 242912 (49.8271%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64163-&gt;89378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256829 / 513304 (50.0345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166469 / 333032 (49.9859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49488-&gt;40561</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161980 / 324488 (49.9186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124422 / 248936 (49.9815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60952-&gt;64810</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244298 / 487616 (50.1005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151042 / 302016 (50.0113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41115-&gt;94668</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164561 / 328920 (50.0307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140870 / 281288 (50.0803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70404-&gt;76731</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282424 / 563232 (50.1435%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186127 / 372368 (49.9847%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52302-&gt;69733</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209227 / 418416 (50.0045%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164478 / 328848 (50.0164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56606-&gt;50157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200776 / 401256 (50.0369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170463 / 339432 (50.2201%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44101-&gt;71990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176677 / 352808 (50.0774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128525 / 256696 (50.0690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54355-&gt;78033</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217321 / 434840 (49.9772%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136808 / 273864 (49.9547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43773-&gt;76659</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174975 / 350184 (49.9666%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156735 / 313608 (49.9780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67317-&gt;47982</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192202 / 383856 (50.0714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115316 / 230400 (50.0503%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83845-&gt;53866</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215049 / 430928 (49.9037%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159283 / 319232 (49.8957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57640-&gt;83640</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230603 / 461120 (50.0093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145185 / 290352 (50.0031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54764-&gt;70683</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219216 / 438112 (50.0365%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140770 / 281552 (49.9979%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49787-&gt;82368</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199326 / 398296 (50.0447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120051 / 239560 (50.1131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44945-&gt;42919</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171758 / 343352 (50.0239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99383 / 198952 (49.9533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66721-&gt;60426</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241722 / 483408 (50.0037%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170582 / 340960 (50.0299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57437-&gt;82245</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229722 / 459496 (49.9943%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177166 / 354312 (50.0028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44866-&gt;58045</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180203 / 358928 (50.2059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143711 / 286352 (50.1868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47233-&gt;57154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189140 / 377864 (50.0550%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135434 / 271400 (49.9020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64430-&gt;75595</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257737 / 515440 (50.0033%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157117 / 314560 (49.9482%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85278-&gt;73186</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293405 / 585488 (50.1129%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209341 / 419216 (49.9363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
</tbody>
</table>

