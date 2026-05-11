# RotorCipher - Avalanche effect report

## Method

- Tentativas (`trials`): `100` amostras pseudoaleatórias de password.
- Tamanho da password: `64` bytes (`512` bits).
- Perturbação: um único bit da password `A` é invertido antes do Argon2id para criar a password `B`.
- Seleção do bit: `(trial * 73 + 19) mod 512` com numeração MSB-first.
- Gerador de password: SHAKE256 com domínio `ROTORCIPHER-AVALANCHE-PASSWORD-V2`, seed aleatória do relatório e número da tentativa.
- Seed aleatória das passwords: `eeaf109b36245d4609308622bb0f9cf2ecf0da15d0675d334f9823e4fee18d5b`.
- Salt aleatório do relatório: `ace475cf6200d54b05067543a6abc35c`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Nonce aleatório do relatório: `4121a84245fd68813f5bf3165be834e9`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Saída fixa comparada depois do SHAKE256 final: `1024` bytes (`8192` bits).
- Timestamp usado no nome do arquivo: `1778101230046`.
- Arquivo gerado: `tests/reports/avalanche_effect_1778101230046.md`.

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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253.6200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10.5847</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Seed diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.5352</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2.0673</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43.7500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55.2734</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Rotor data diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9978</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.0311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9345</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0721</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff bits</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096.3100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48.2327</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3980.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4203.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0038</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.5888</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48.5840</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51.3062</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0051</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7641-50.1676</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23.76-&gt;24.61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63769.88-&gt;64866.99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.88</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9942</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7894-50.1624</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.95-&gt;24.26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67417.21-&gt;65444.38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.99</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0010</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8652-50.1663</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.98-&gt;24.15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66437.96-&gt;64669.01</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9892</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7797-50.1897</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23.80-&gt;24.33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63871.92-&gt;64937.81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.51</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9974</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7897-50.1669</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.61-&gt;24.79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65670.15-&gt;65461.15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.08</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.04</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.06</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096-4159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160-4223</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1339427 (50.0109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4075 (49.7437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377755-&gt;373879</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237 (46.2891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1211727 (50.0188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4107 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355183-&gt;322563</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1147882 (49.9842%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3992 (48.7305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;140</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291175-&gt;389750</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1245876 (49.9713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4076 (49.7559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330190-&gt;330033</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1388569 (50.0277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;146</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">385736-&gt;366628</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1227549 (49.9559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4078 (49.7803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">384656-&gt;332446</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">457</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1282828 (49.9802%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4073 (49.7192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">357431-&gt;326496</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1090949 (49.9552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3985 (48.6450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297387-&gt;301772</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1071339 (50.0598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4127 (50.3784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286830-&gt;326644</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1229530 (49.9721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4008 (48.9258%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">358175-&gt;322205</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">993668 (49.9831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4062 (49.5850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304192-&gt;328967</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283 (55.2734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1087705 (50.0052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4086 (49.8779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275201-&gt;344699</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1143672 (49.9794%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4045 (49.3774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315202-&gt;318265</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1146050 (49.9771%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4105 (50.1099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378857-&gt;286644</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1045073 (49.9846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4038 (49.2920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263731-&gt;307794</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269 (52.5391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1176434 (49.9647%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4043 (49.3530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298109-&gt;328090</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1076552 (49.9755%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324516-&gt;269270</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1126413 (50.0157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4114 (50.2197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323225-&gt;284646</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233 (45.5078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1124096 (49.9954%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4079 (49.7925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355412-&gt;316107</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1117265 (49.9523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4061 (49.5728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338260-&gt;289021</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1264305 (49.9345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4059 (49.5483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">362208-&gt;319179</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1089699 (50.0091%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305553-&gt;291400</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1239618 (50.0035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4024 (49.1211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">403594-&gt;309883</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1131620 (49.9617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4128 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306921-&gt;318297</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1186244 (50.0140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4002 (48.8525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306997-&gt;364817</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235 (45.8984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1120746 (50.0078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337607-&gt;310196</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1114774 (50.0558%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4100 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">364839-&gt;296441</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240 (46.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1318570 (49.9504%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4052 (49.4629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331661-&gt;368233</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1126441 (50.0242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4061 (49.5728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334652-&gt;299732</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281 (54.8828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1095075 (49.9954%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4109 (50.1587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">370707-&gt;274177</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1128918 (50.0198%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4022 (49.0967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300112-&gt;346475</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1231098 (50.0448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4034 (49.2432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323653-&gt;363610</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1172514 (50.0566%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4124 (50.3418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322465-&gt;345168</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1151060 (50.0129%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4167 (50.8667%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307592-&gt;367127</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224 (43.7500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1169792 (49.9614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4080 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">354105-&gt;293261</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240 (46.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">963110 (49.9393%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4059 (49.5483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308828-&gt;292057</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1040823 (50.0124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274065-&gt;341878</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1184716 (50.0017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4113 (50.2075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361425-&gt;330713</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1168844 (50.0033%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308076-&gt;336192</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1158673 (50.0092%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4130 (50.4150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322002-&gt;297759</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1127011 (50.0188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4156 (50.7324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303883-&gt;319700</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1074182 (50.0042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4163 (50.8179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332138-&gt;277362</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1009126 (49.9904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4086 (49.8779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327003-&gt;299324</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1189587 (50.0388%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4049 (49.4263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">405252-&gt;297166</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1402372 (50.0223%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">411043-&gt;352132</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1136439 (49.9477%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4060 (49.5605%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336253-&gt;344995</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1141006 (49.9675%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4038 (49.2920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317656-&gt;301663</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1058137 (49.9502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4148 (50.6348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303925-&gt;366564</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">451</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1167838 (49.9888%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4167 (50.8667%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315135-&gt;320150</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1164594 (49.9845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291239-&gt;324859</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">970301 (49.9980%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4116 (50.2441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296115-&gt;267111</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1085001 (49.9835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4125 (50.3540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277825-&gt;299069</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1157032 (49.9749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4171 (50.9155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316351-&gt;349133</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1142044 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4103 (50.0854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321387-&gt;303991</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1031067 (49.9968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4178 (51.0010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321293-&gt;313503</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1007283 (50.0174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4111 (50.1831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270103-&gt;349853</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1076282 (49.9695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4135 (50.4761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307051-&gt;275217</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1148291 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4140 (50.5371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320702-&gt;360396</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1100985 (49.9955%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4024 (49.1211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277292-&gt;361511</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">981834 (49.9948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4067 (49.6460%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245484-&gt;359525</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1280935 (49.9790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4052 (49.4629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">333741-&gt;384841</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1257111 (50.0310%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4203 (51.3062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">365013-&gt;356525</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1260117 (49.9753%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4161 (50.7935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349690-&gt;335706</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239 (46.6797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1290721 (49.9895%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4161 (50.7935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">333367-&gt;343442</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1067597 (50.0143%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4180 (51.0254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273592-&gt;333705</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235 (45.8984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1087244 (50.0039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4088 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306894-&gt;332403</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1278548 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4048 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">425982-&gt;319677</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272 (53.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1364252 (50.0279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4179 (51.0132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;146</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344968-&gt;380708</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1352183 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4164 (50.8301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">358926-&gt;358258</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1022168 (50.0221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4110 (50.1709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300745-&gt;326518</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1076687 (50.0613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4085 (49.8657%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361096-&gt;268842</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1121419 (49.9424%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4182 (51.0498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315192-&gt;347686</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1233969 (49.9793%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4131 (50.4272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351617-&gt;351807</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1144304 (49.9883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4084 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326580-&gt;298179</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1018751 (50.0721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4054 (49.4873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313321-&gt;322918</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1140395 (50.0417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4072 (49.7070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303698-&gt;313913</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">447</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1074337 (50.0218%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4098 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314733-&gt;292582</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1105923 (50.0079%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4122 (50.3174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">345969-&gt;289477</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1172183 (49.9349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4105 (50.1099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349944-&gt;294015</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1107258 (50.0567%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4097 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341847-&gt;290339</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">989691 (49.9997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4044 (49.3652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305668-&gt;276918</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1080481 (50.0410%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269899-&gt;345586</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1232466 (49.9881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4176 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321893-&gt;394566</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">942373 (49.9693%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4111 (50.1831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327528-&gt;248243</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1103631 (49.9835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276913-&gt;351692</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1224368 (49.9984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4127 (50.3784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346171-&gt;325895</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">974899 (50.0377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4119 (50.2808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">343180-&gt;243541</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1284107 (49.9520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4102 (50.0732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338934-&gt;338449</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1220668 (50.0357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4137 (50.5005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319489-&gt;354361</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1380544 (50.0006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4128 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376495-&gt;380293</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1078875 (50.0358%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4086 (49.8779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297588-&gt;329763</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1272061 (50.0228%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4181 (51.0376%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">367585-&gt;328522</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1121046 (50.0238%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4140 (50.5371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">362505-&gt;289713</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1026649 (49.9640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4140 (50.5371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291878-&gt;309985</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229 (44.7266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1280598 (50.0276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4055 (49.4995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349567-&gt;335616</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1239928 (49.9744%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4118 (50.2686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313877-&gt;387167</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1093329 (49.9964%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4065 (49.6216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288289-&gt;340083</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1158534 (49.9713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3980 (48.5840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336548-&gt;357083</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1196549 (49.9778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4135 (50.4761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307959-&gt;344427</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1195056 (49.9467%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4039 (49.3042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">352416-&gt;338752</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75361-&gt;85011</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300637 / 602888 (49.8661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229016 / 459480 (49.8424%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90853-&gt;80224</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321361 / 641792 (50.0725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222346 / 444112 (50.0653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78888-&gt;46546</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186490 / 372368 (50.0822%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124682 / 248800 (50.1133%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72034-&gt;72892</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288256 / 576272 (50.0208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197407 / 394560 (50.0322%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60619-&gt;89206</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242683 / 484952 (50.0427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166197 / 332984 (49.9114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87167-&gt;68650</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274755 / 549200 (50.0282%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217177 / 434240 (50.0131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46451-&gt;60802</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185680 / 371608 (49.9666%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80898 / 162488 (49.7871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68874-&gt;50904</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203552 / 407232 (49.9843%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158196 / 316816 (49.9331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80570-&gt;64692</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258818 / 517536 (50.0097%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206416 / 413136 (49.9632%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72121-&gt;77515</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288922 / 576968 (50.0759%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186690 / 373832 (49.9395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54043-&gt;82858</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215956 / 432344 (49.9500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157965 / 315880 (50.0079%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67483-&gt;98848</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269782 / 539864 (49.9722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198168 / 395720 (50.0778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55357-&gt;82437</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221338 / 442856 (49.9797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134639 / 269512 (49.9566%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50575-&gt;66004</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202409 / 404600 (50.0269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136139 / 271720 (50.1027%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63717-&gt;59603</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238397 / 476824 (49.9969%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130139 / 260840 (49.8923%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71676-&gt;76033</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286604 / 573408 (49.9826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183548 / 367856 (49.8967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67146-&gt;71500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268190 / 537168 (49.9267%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164293 / 328912 (49.9504%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72148-&gt;81822</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288587 / 577184 (49.9991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208218 / 416192 (50.0293%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51551-&gt;46715</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186952 / 373720 (50.0246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124918 / 250440 (49.8794%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67669-&gt;53963</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215543 / 431704 (49.9284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158188 / 316024 (50.0557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53410-&gt;68820</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214074 / 427280 (50.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134450 / 267936 (50.1799%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90937-&gt;83953</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335744 / 671624 (49.9899%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241566 / 483528 (49.9591%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87189-&gt;62985</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251570 / 503880 (49.9266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209196 / 417992 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70537-&gt;74805</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282393 / 564296 (50.0434%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195821 / 390712 (50.1190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83663-&gt;76065</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304788 / 608520 (50.0868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222118 / 443544 (50.0780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81737-&gt;57515</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230193 / 460120 (50.0289%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153762 / 307224 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71932-&gt;59578</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237960 / 476624 (49.9261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160163 / 320096 (50.0359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74468-&gt;99756</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297321 / 595744 (49.9075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228822 / 456496 (50.1257%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80395-&gt;52035</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207618 / 416280 (49.8746%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150047 / 299400 (50.1159%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76124-&gt;63562</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254457 / 508496 (50.0411%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192611 / 385696 (49.9386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70904-&gt;75714</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283432 / 567232 (49.9676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201572 / 403872 (49.9099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67208-&gt;62956</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251656 / 503648 (49.9666%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156310 / 313136 (49.9176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84350-&gt;60302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241320 / 482416 (50.0232%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173985 / 348608 (49.9085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59899-&gt;60751</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238911 / 479192 (49.8571%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144961 / 289992 (49.9879%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75070-&gt;66773</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267509 / 534184 (50.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194896 / 389016 (50.0997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48850-&gt;66855</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195434 / 390800 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148878 / 297968 (49.9644%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42919-&gt;53704</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171236 / 343352 (49.8719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122889 / 245992 (49.9565%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68304-&gt;57857</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231246 / 462856 (49.9607%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138280 / 277240 (49.8774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88991-&gt;81552</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326049 / 652416 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219328 / 438456 (50.0228%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48323-&gt;41804</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166984 / 334432 (49.9306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129128 / 257864 (50.0760%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51210-&gt;58218</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205178 / 409680 (50.0825%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144578 / 288992 (50.0284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67101-&gt;82080</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269276 / 536808 (50.1624%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165168 / 330360 (49.9964%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56385-&gt;67855</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225263 / 451080 (49.9386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112041 / 223944 (50.0308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67553-&gt;48238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193050 / 385904 (50.0254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117987 / 234896 (50.2295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44581-&gt;70253</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178572 / 356648 (50.0695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124903 / 249192 (50.1232%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78924-&gt;69997</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280212 / 559976 (50.0400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194917 / 389120 (50.0917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77699-&gt;50024</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199677 / 400192 (49.8953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147904 / 295808 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62971-&gt;55149</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220223 / 441192 (49.9155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125400 / 250664 (50.0271%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79414-&gt;73217</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292566 / 585736 (49.9484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182338 / 365608 (49.8725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59167-&gt;73818</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236852 / 473336 (50.0389%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185124 / 369616 (50.0855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92113-&gt;38489</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153836 / 307912 (49.9610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127488 / 254888 (50.0173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46052-&gt;86868</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184198 / 368416 (49.9973%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141753 / 283648 (49.9750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50870-&gt;55378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203865 / 406960 (50.0946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122615 / 243984 (50.2553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48785-&gt;83927</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194528 / 390280 (49.8432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152917 / 305528 (50.0501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66372-&gt;64305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257241 / 514440 (50.0041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196908 / 393064 (50.0957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36835-&gt;55202</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146958 / 294680 (49.8704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128122 / 256920 (49.8684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73581-&gt;70278</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281413 / 562224 (50.0535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192826 / 384952 (50.0909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45450-&gt;65586</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182022 / 363600 (50.0611%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137945 / 276512 (49.8875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66447-&gt;88523</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266058 / 531576 (50.0508%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189140 / 378680 (49.9472%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52888-&gt;65110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211254 / 423104 (49.9296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135214 / 269792 (50.1179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67685-&gt;67348</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269491 / 538784 (50.0184%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193195 / 386336 (50.0070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20, 22-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81806-&gt;72392</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289877 / 579136 (50.0534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218245 / 435600 (50.1022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52549-&gt;39191</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156822 / 313528 (50.0185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108097 / 215736 (50.1061%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71755-&gt;65698</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262314 / 525584 (49.9091%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190030 / 380648 (49.9228%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41407-&gt;73636</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165168 / 331256 (49.8611%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149897 / 298584 (50.2026%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68116-&gt;61967</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247668 / 495736 (49.9597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143785 / 287224 (50.0602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94218-&gt;50845</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203251 / 406760 (49.9683%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163465 / 326680 (50.0383%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93946-&gt;67346</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269634 / 538768 (50.0464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200999 / 403152 (49.8569%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56871-&gt;54103</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216170 / 432824 (49.9441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165874 / 332680 (49.8599%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65706-&gt;52383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209327 / 419064 (49.9511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169107 / 338184 (50.0044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43176-&gt;43860</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172757 / 345408 (50.0153%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109552 / 219232 (49.9708%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52522-&gt;77001</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209483 / 420176 (49.8560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123462 / 246720 (50.0413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69503-&gt;88295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277914 / 556024 (49.9824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212401 / 424040 (50.0899%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52439-&gt;50057</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200460 / 400456 (50.0579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142914 / 285320 (50.0890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46091-&gt;48581</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184459 / 368728 (50.0258%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139160 / 278328 (49.9986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55704-&gt;56389</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222633 / 445632 (49.9589%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135737 / 271736 (49.9518%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45247-&gt;42959</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171745 / 343672 (49.9735%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120929 / 241992 (49.9723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51682-&gt;83576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206789 / 413456 (50.0148%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141827 / 284704 (49.8156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63181-&gt;64376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252703 / 505448 (49.9958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164530 / 328424 (50.0968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82295-&gt;80790</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322564 / 646320 (49.9078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213229 / 426704 (49.9712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65628-&gt;57857</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231338 / 462856 (49.9806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166284 / 332264 (50.0457%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83616-&gt;52632</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210513 / 421056 (49.9964%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158180 / 315472 (50.1407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61724-&gt;47827</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190887 / 382616 (49.8900%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145449 / 292040 (49.8045%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55900-&gt;54737</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219226 / 437896 (50.0635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142406 / 285144 (49.9418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57648-&gt;56217</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224588 / 449736 (49.9377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139645 / 278864 (50.0764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50971-&gt;49255</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196933 / 394040 (49.9779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130106 / 260216 (49.9992%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73459-&gt;51715</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206794 / 413720 (49.9840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153330 / 306008 (50.1065%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68807-&gt;60915</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244425 / 487320 (50.1570%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178061 / 355224 (50.1264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68130-&gt;71261</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272284 / 545040 (49.9567%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183921 / 368720 (49.8809%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61858-&gt;51500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205977 / 412000 (49.9944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136665 / 273600 (49.9507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79498-&gt;50279</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201501 / 402232 (50.0957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147525 / 295032 (50.0031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92067-&gt;69442</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277611 / 555536 (49.9717%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202873 / 405840 (49.9884%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70830-&gt;52740</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210882 / 421920 (49.9815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158679 / 317472 (49.9820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35443-&gt;70500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141732 / 283544 (49.9859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90908 / 181624 (50.0529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77574-&gt;73146</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292370 / 585168 (49.9634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202341 / 403984 (50.0864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56626-&gt;64958</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226287 / 453008 (49.9521%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170791 / 342864 (49.8130%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80516-&gt;45720</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182722 / 365760 (49.9568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132137 / 264704 (49.9188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51469-&gt;52575</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206138 / 411752 (50.0636%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131859 / 264072 (49.9330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61077-&gt;59521</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237319 / 476168 (49.8393%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167998 / 335320 (50.1008%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88572-&gt;66247</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264799 / 529976 (49.9643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170014 / 340024 (50.0006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68562-&gt;68491</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273508 / 547928 (49.9168%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161584 / 323424 (49.9604%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64268-&gt;43869</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174737 / 350952 (49.7894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126689 / 252856 (50.1032%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93668-&gt;85625</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">342328 / 685000 (49.9749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240848 / 482216 (49.9461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65499-&gt;48295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192865 / 386360 (49.9185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157459 / 315576 (49.8957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70211-&gt;72899</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280867 / 561688 (50.0041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192802 / 386152 (49.9290%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66281-&gt;66043</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264278 / 528344 (50.0201%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153682 / 307256 (50.0176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72418-&gt;46458</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185548 / 371664 (49.9236%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128598 / 256656 (50.1052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44720-&gt;48512</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178659 / 357760 (49.9382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110936 / 222608 (49.8347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53321-&gt;68554</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214093 / 426568 (50.1897%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159152 / 319000 (49.8909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68813-&gt;61833</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247121 / 494664 (49.9573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178778 / 357528 (50.0039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80623-&gt;73088</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292121 / 584704 (49.9605%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197814 / 395488 (50.0177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89660-&gt;60694</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242616 / 485552 (49.9670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198094 / 396032 (50.0197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66067-&gt;55044</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220256 / 440352 (50.0182%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142140 / 283208 (50.1893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87206-&gt;59744</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239169 / 477952 (50.0404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165415 / 330800 (50.0045%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80038-&gt;61313</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245456 / 490504 (50.0416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166732 / 333352 (50.0168%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70475-&gt;73981</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281781 / 563800 (49.9789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193827 / 387192 (50.0597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65483-&gt;63408</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253480 / 507264 (49.9700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173965 / 349072 (49.8364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63056-&gt;52359</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209648 / 418872 (50.0506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158612 / 317112 (50.0177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61512-&gt;50485</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201420 / 403880 (49.8712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140295 / 280536 (50.0096%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46395-&gt;78064</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185291 / 371160 (49.9221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154490 / 308856 (50.0201%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56585-&gt;71440</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227073 / 452680 (50.1619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130075 / 259720 (50.0828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41095-&gt;68435</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164171 / 328760 (49.9364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122189 / 244744 (49.9252%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49290-&gt;70821</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196790 / 394320 (49.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117423 / 235360 (49.8908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82377-&gt;86990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329546 / 659016 (50.0058%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243735 / 487320 (50.0154%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77650-&gt;67131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268664 / 537048 (50.0261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194592 / 388240 (50.1216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50868-&gt;62978</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203701 / 406944 (50.0563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112169 / 224240 (50.0219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79991-&gt;61376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245555 / 491008 (50.0104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165654 / 331424 (49.9825%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63752-&gt;51067</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204089 / 408536 (49.9562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166307 / 332696 (49.9877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66768-&gt;84711</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267225 / 534144 (50.0286%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181476 / 362864 (50.0121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76228-&gt;50064</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200176 / 400512 (49.9800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110910 / 222240 (49.9055%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17, 19-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68229-&gt;60057</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240028 / 480456 (49.9584%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166277 / 333512 (49.8564%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80418-&gt;40803</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163205 / 326424 (49.9979%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140893 / 281016 (50.1370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68160-&gt;71738</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273325 / 545280 (50.1256%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130867 / 262160 (49.9188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69590-&gt;84070</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279206 / 556720 (50.1520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207034 / 414384 (49.9619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78442-&gt;39773</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159010 / 318184 (49.9742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109386 / 219112 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74308-&gt;79200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296931 / 594464 (49.9494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196059 / 392528 (49.9478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49402-&gt;54933</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197841 / 395216 (50.0590%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139741 / 279608 (49.9775%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59036-&gt;70951</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235599 / 472288 (49.8846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152178 / 304192 (50.0270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56589-&gt;72514</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226481 / 452712 (50.0276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145927 / 291544 (50.0532%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92326-&gt;90635</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361718 / 725080 (49.8866%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271220 / 543200 (49.9300%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82570-&gt;49990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199675 / 399920 (49.9287%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139416 / 278752 (50.0143%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55128-&gt;59435</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221167 / 441024 (50.1485%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154416 / 309192 (49.9418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72367-&gt;58364</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233569 / 466912 (50.0242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154194 / 308608 (49.9644%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49780-&gt;63731</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199105 / 398240 (49.9962%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148356 / 296384 (50.0553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74807-&gt;68212</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272925 / 545696 (50.0141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160473 / 321096 (49.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69631-&gt;69128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276286 / 553024 (49.9591%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166702 / 333712 (49.9539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63611-&gt;63994</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254571 / 508888 (50.0250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124567 / 247768 (50.2757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61355-&gt;44771</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178838 / 358168 (49.9313%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121831 / 243592 (50.0144%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83448-&gt;51035</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204209 / 408280 (50.0169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151910 / 303512 (50.0507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92662-&gt;45249</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181171 / 361992 (50.0483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127060 / 254584 (49.9089%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43975-&gt;65790</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176120 / 351800 (50.0625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108814 / 218088 (49.8945%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71503-&gt;78755</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286183 / 572024 (50.0299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199593 / 399816 (49.9212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68752-&gt;50758</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203222 / 406064 (50.0468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158242 / 317216 (49.8846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46590-&gt;71476</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186531 / 372720 (50.0459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142438 / 284432 (50.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69292-&gt;79696</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276862 / 554336 (49.9448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172511 / 344368 (50.0950%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79835-&gt;92974</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319830 / 638680 (50.0767%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220084 / 440040 (50.0145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49881-&gt;73994</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199452 / 399048 (49.9820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135968 / 271592 (50.0633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60581-&gt;69859</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242033 / 484648 (49.9400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152501 / 305448 (49.9270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54779-&gt;64360</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219280 / 438232 (50.0374%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148820 / 297224 (50.0700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78577-&gt;62423</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250503 / 499384 (50.1624%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184740 / 369848 (49.9502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79318-&gt;56948</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228165 / 455584 (50.0819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137109 / 273536 (50.1247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62398-&gt;68752</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250197 / 499184 (50.1212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163857 / 327136 (50.0883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53501-&gt;91242</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214279 / 428008 (50.0643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161747 / 323416 (50.0121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79145-&gt;71847</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287075 / 574776 (49.9455%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203986 / 408088 (49.9858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48103-&gt;56379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192798 / 384824 (50.1003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133412 / 266936 (49.9790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76070-&gt;56169</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224812 / 449352 (50.0303%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166282 / 332552 (50.0018%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65102-&gt;94173</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260402 / 520816 (49.9988%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221606 / 443024 (50.0212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55092-&gt;56802</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220452 / 440736 (50.0191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180425 / 360192 (50.0913%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45419-&gt;84295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182096 / 363352 (50.1156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144088 / 288440 (49.9542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65909-&gt;75688</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263298 / 527272 (49.9359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203667 / 406304 (50.1268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66257-&gt;50298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201100 / 402384 (49.9771%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156469 / 312624 (50.0502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68670-&gt;54934</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218936 / 439472 (49.8180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150387 / 301056 (49.9532%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65983-&gt;54532</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218271 / 436256 (50.0328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155960 / 311992 (49.9885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73977-&gt;53692</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214460 / 429536 (49.9283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151811 / 303840 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79218-&gt;79805</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317025 / 633744 (50.0241%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191439 / 383408 (49.9309%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59950-&gt;83614</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239586 / 479600 (49.9554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172568 / 345616 (49.9306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57186-&gt;36793</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146686 / 294344 (49.8349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105085 / 209896 (50.0653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67443-&gt;60938</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243495 / 487504 (49.9473%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165592 / 331248 (49.9903%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-13, 15-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83572-&gt;42712</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170729 / 341696 (49.9652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131688 / 263264 (50.0213%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40677-&gt;68000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162614 / 325416 (49.9711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109861 / 220328 (49.8625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40656-&gt;63581</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163169 / 325248 (50.1676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111706 / 222992 (50.0942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70970-&gt;73720</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284161 / 567760 (50.0495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182097 / 363744 (50.0619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42309-&gt;61745</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169171 / 338472 (49.9808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110348 / 220536 (50.0363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67526-&gt;53602</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214791 / 428816 (50.0893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133530 / 267040 (50.0037%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52604-&gt;89230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209531 / 420832 (49.7897%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138375 / 277312 (49.8987%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82262-&gt;80896</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322960 / 647168 (49.9036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210921 / 421408 (50.0515%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65079-&gt;68386</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260361 / 520632 (50.0086%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166331 / 331584 (50.1626%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53192-&gt;84429</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212913 / 425536 (50.0341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155651 / 310864 (50.0704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69828-&gt;40939</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163962 / 327512 (50.0629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110216 / 221048 (49.8607%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91064-&gt;56063</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224520 / 448504 (50.0598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159865 / 319720 (50.0016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44189-&gt;80762</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176469 / 353512 (49.9188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104335 / 208552 (50.0283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78619-&gt;68801</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275560 / 550408 (50.0647%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198666 / 397480 (49.9814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82445-&gt;89872</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329953 / 659560 (50.0262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217316 / 433672 (50.1107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57524-&gt;56869</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227065 / 454952 (49.9097%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161926 / 323320 (50.0823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45299-&gt;39888</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159797 / 319104 (50.0768%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117353 / 234616 (50.0192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66873-&gt;57158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228755 / 457264 (50.0269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141971 / 283352 (50.1041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59004-&gt;50869</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203261 / 406952 (49.9472%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167683 / 334888 (50.0714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76699-&gt;84843</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307439 / 613592 (50.1048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205017 / 411176 (49.8611%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66948-&gt;57623</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230231 / 460984 (49.9434%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169649 / 339384 (49.9873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52478-&gt;47266</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188987 / 378128 (49.9796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115614 / 231104 (50.0268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-11, 13-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52639-&gt;50491</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201899 / 403928 (49.9839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115867 / 231352 (50.0826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45246-&gt;83299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181438 / 361968 (50.1254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125098 / 249168 (50.2063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64940-&gt;63237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253125 / 505896 (50.0350%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173947 / 346528 (50.1971%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89994-&gt;80316</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321103 / 642528 (49.9749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246287 / 492736 (49.9836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51064-&gt;42357</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169446 / 338856 (50.0053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112046 / 224184 (49.9795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42898-&gt;41373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165144 / 330984 (49.8949%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107757 / 216256 (49.8284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110814-&gt;60409</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241958 / 483272 (50.0666%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185610 / 370600 (50.0836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58242-&gt;52671</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210809 / 421368 (50.0297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134658 / 268712 (50.1124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64760-&gt;73599</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258884 / 518080 (49.9699%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171451 / 343200 (49.9566%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55424-&gt;49310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197387 / 394480 (50.0373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123562 / 247264 (49.9717%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82071-&gt;53286</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213318 / 426288 (50.0408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160688 / 321472 (49.9851%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61182-&gt;39163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156286 / 313304 (49.8832%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129011 / 257240 (50.1520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80222-&gt;56353</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225877 / 450824 (50.1031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153525 / 307368 (49.9483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46021-&gt;80472</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183703 / 368168 (49.8965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146135 / 291576 (50.1190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57507-&gt;70050</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229942 / 460056 (49.9813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149901 / 299096 (50.1180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72467-&gt;53464</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214151 / 427712 (50.0690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152293 / 305504 (49.8498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80910-&gt;68618</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274475 / 548944 (50.0005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202550 / 405344 (49.9699%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94012-&gt;49018</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196314 / 392144 (50.0617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167044 / 334448 (49.9462%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64515-&gt;61950</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247765 / 495600 (49.9929%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159572 / 319360 (49.9662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93348-&gt;64116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256882 / 512928 (50.0815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218511 / 435824 (50.1374%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93114-&gt;94809</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372860 / 744912 (50.0542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262770 / 526568 (49.9024%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79517-&gt;48147</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192741 / 385176 (50.0397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123419 / 246616 (50.0450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83462-&gt;79293</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316905 / 634344 (49.9579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228906 / 457664 (50.0162%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70499-&gt;66826</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267400 / 534608 (50.0180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198823 / 397504 (50.0179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84451-&gt;63057</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252466 / 504456 (50.0472%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216301 / 433192 (49.9319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93038-&gt;78787</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314321 / 630296 (49.8688%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229299 / 457768 (50.0907%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68781-&gt;81064</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275453 / 550248 (50.0598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192277 / 385064 (49.9338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50542-&gt;78048</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202198 / 404336 (50.0074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146998 / 294016 (49.9966%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46660-&gt;67459</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186236 / 373280 (49.8918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139309 / 278464 (50.0277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77232-&gt;39637</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158231 / 317096 (49.9000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113303 / 227400 (49.8254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48509-&gt;50045</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194681 / 388072 (50.1662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131829 / 263400 (50.0490%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71021-&gt;60240</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240612 / 481920 (49.9278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176289 / 353296 (49.8984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58153-&gt;53072</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212156 / 424576 (49.9689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145660 / 291312 (50.0014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77762-&gt;92452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310678 / 622096 (49.9405%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250867 / 500960 (50.0773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62211-&gt;45854</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182879 / 366832 (49.8536%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130175 / 260496 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46098-&gt;75078</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184543 / 368784 (50.0409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128978 / 258144 (49.9636%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67032-&gt;89155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268072 / 536256 (49.9896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220255 / 441240 (49.9173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91011-&gt;51884</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207472 / 415072 (49.9846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139002 / 278160 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39827-&gt;70814</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158606 / 318616 (49.7797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109833 / 219096 (50.1301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59957-&gt;79633</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239444 / 479656 (49.9199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183884 / 368280 (49.9305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46712-&gt;69170</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187014 / 373696 (50.0444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140338 / 280688 (49.9979%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55528-&gt;46304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185438 / 370432 (50.0599%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139739 / 279232 (50.0440%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76293-&gt;71417</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285387 / 571336 (49.9508%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209355 / 418664 (50.0055%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54090-&gt;59757</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216345 / 432720 (49.9965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160940 / 322240 (49.9441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82512-&gt;73502</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293654 / 588016 (49.9398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195738 / 390640 (50.1070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51877-&gt;60388</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206529 / 415016 (49.7641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134788 / 270040 (49.9141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52542-&gt;56004</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210479 / 420336 (50.0740%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151825 / 302960 (50.1139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57934-&gt;62765</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231880 / 463472 (50.0311%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161916 / 323024 (50.1251%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58393-&gt;72729</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233383 / 467144 (49.9595%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199822 / 399064 (50.0727%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70493-&gt;72973</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282323 / 563944 (50.0622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206304 / 412520 (50.0107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51025-&gt;51824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204419 / 408200 (50.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124757 / 249992 (49.9044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45326-&gt;69053</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181219 / 362608 (49.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117678 / 234736 (50.1321%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76790-&gt;48947</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195956 / 391576 (50.0429%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148139 / 297400 (49.8114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50180-&gt;47633</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190317 / 381064 (49.9436%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135423 / 271200 (49.9347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72794-&gt;49654</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198390 / 397232 (49.9431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155508 / 311008 (50.0013%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47354-&gt;64970</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189603 / 378832 (50.0494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134232 / 269024 (49.8959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57876-&gt;51391</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205251 / 411128 (49.9239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139453 / 278760 (50.0262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56509-&gt;59776</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226115 / 452072 (50.0175%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161087 / 322712 (49.9166%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55448-&gt;61766</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222016 / 443584 (50.0505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173756 / 347504 (50.0012%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60638-&gt;61166</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242016 / 485104 (49.8895%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155144 / 310896 (49.9022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61568-&gt;70942</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246086 / 492544 (49.9622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185897 / 371936 (49.9809%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83445-&gt;56497</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225831 / 451976 (49.9653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156011 / 312296 (49.9561%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44212-&gt;70862</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176566 / 353696 (49.9203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119198 / 238816 (49.9121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55150-&gt;67948</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220425 / 441200 (49.9603%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150054 / 300544 (49.9275%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71976-&gt;82884</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288124 / 575808 (50.0382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202870 / 405424 (50.0390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47580-&gt;53267</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190211 / 380640 (49.9714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110370 / 220288 (50.1026%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73223-&gt;55755</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223103 / 446040 (50.0186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173036 / 346168 (49.9861%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53488-&gt;46706</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186846 / 373648 (50.0059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132807 / 265696 (49.9846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71809-&gt;60219</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241033 / 481752 (50.0326%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186875 / 374232 (49.9356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75287-&gt;88044</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300851 / 602296 (49.9507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212298 / 425080 (49.9431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62059-&gt;59738</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239002 / 477904 (50.0105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160678 / 321216 (50.0218%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45585-&gt;92172</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182319 / 364680 (49.9942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173301 / 346280 (50.0465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69493-&gt;78626</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278078 / 555944 (50.0191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177510 / 354992 (50.0039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66311-&gt;45001</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179830 / 360008 (49.9517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146184 / 291832 (50.0918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77845-&gt;37966</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151838 / 303728 (49.9914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137732 / 276512 (49.8105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42348-&gt;77425</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169521 / 338784 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134200 / 267792 (50.1135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55779-&gt;79114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223200 / 446232 (50.0188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154774 / 309320 (50.0369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60370-&gt;90437</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241670 / 482960 (50.0393%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155839 / 311360 (50.0511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46589-&gt;56230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186266 / 372712 (49.9759%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119626 / 238632 (50.1299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65017-&gt;46647</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186626 / 373176 (50.0102%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130142 / 260200 (50.0161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47485-&gt;46234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184667 / 369872 (49.9273%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135363 / 271200 (49.9126%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64772-&gt;45565</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182016 / 364520 (49.9331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125280 / 249224 (50.2680%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61306-&gt;63549</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244770 / 490448 (49.9074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179307 / 358584 (50.0042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65625-&gt;48267</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192759 / 386136 (49.9200%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166843 / 333592 (50.0141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67863-&gt;71602</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272070 / 542904 (50.1138%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190719 / 381752 (49.9589%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49922-&gt;66158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199358 / 399376 (49.9174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164966 / 330496 (49.9147%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88442-&gt;54594</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218770 / 436752 (50.0902%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155555 / 311600 (49.9214%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68811-&gt;91940</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275219 / 550488 (49.9955%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198495 / 396712 (50.0350%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54766-&gt;56906</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219640 / 438128 (50.1315%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140293 / 280144 (50.0789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58761-&gt;90798</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235304 / 470088 (50.0553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175932 / 352936 (49.8481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46588-&gt;69141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186758 / 372704 (50.1089%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106634 / 213456 (49.9560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66745-&gt;83974</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266719 / 533960 (49.9511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199720 / 400248 (49.8991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37112-&gt;79625</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148921 / 296896 (50.1593%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101192 / 202416 (49.9921%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71630-&gt;75575</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285754 / 573040 (49.8663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179162 / 357952 (50.0520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55217-&gt;53196</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212833 / 425568 (50.0115%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133872 / 268152 (49.9239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58138-&gt;76167</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232708 / 465104 (50.0335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145564 / 291760 (49.8917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54198-&gt;64785</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216580 / 433584 (49.9511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159235 / 319872 (49.7808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45852-&gt;83866</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183212 / 366816 (49.9466%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121992 / 243664 (50.0657%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-6, 8-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40896-&gt;47245</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163594 / 327168 (50.0031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106969 / 214104 (49.9612%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46400-&gt;87462</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185740 / 371200 (50.0377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132418 / 265024 (49.9645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53678-&gt;72061</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214397 / 429424 (49.9266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145608 / 291440 (49.9616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-5, 7-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83954-&gt;75607</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302441 / 604856 (50.0021%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222146 / 443464 (50.0934%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55161-&gt;81796</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220272 / 441288 (49.9157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169914 / 339112 (50.1056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69594-&gt;89049</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278114 / 556752 (49.9529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207837 / 414960 (50.0860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71354-&gt;66328</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265711 / 530624 (50.0752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156799 / 313392 (50.0329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49850-&gt;92292</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199990 / 398800 (50.1479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148563 / 296672 (50.0765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77062-&gt;63360</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253051 / 506880 (49.9233%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182696 / 366144 (49.8973%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96417-&gt;85822</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">343210 / 686576 (49.9886%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263559 / 525816 (50.1238%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-2, 4-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83564-&gt;69702</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279348 / 557616 (50.0968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194473 / 389984 (49.8669%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58120-&gt;45349</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181512 / 362792 (50.0320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117952 / 236520 (49.8698%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72858-&gt;73641</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290829 / 582864 (49.8965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211257 / 423944 (49.8313%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51928-&gt;71666</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207548 / 415424 (49.9605%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149655 / 300032 (49.8797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86322-&gt;80979</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323680 / 647832 (49.9636%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209198 / 418552 (49.9814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51334-&gt;44680</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178991 / 357440 (50.0758%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115813 / 232080 (49.9022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87248-&gt;64740</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259069 / 517920 (50.0210%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192995 / 385904 (50.0111%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49509-&gt;43127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172655 / 345016 (50.0426%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114956 / 229256 (50.1431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77774-&gt;76310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305719 / 610480 (50.0785%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225797 / 450080 (50.1682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68054-&gt;65281</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260692 / 522248 (49.9173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167522 / 334728 (50.0472%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53205-&gt;66446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211966 / 425640 (49.7994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138290 / 277376 (49.8565%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84825-&gt;92278</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339689 / 678600 (50.0573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226694 / 453120 (50.0296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45390-&gt;59329</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181431 / 363120 (49.9645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132103 / 263936 (50.0511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59746-&gt;56486</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226101 / 451888 (50.0347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171036 / 342608 (49.9218%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67332-&gt;96238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269326 / 538656 (49.9996%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201427 / 402976 (49.9849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53118-&gt;49609</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198837 / 396872 (50.1010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144743 / 289528 (49.9927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48006-&gt;72043</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191902 / 384048 (49.9682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123011 / 245808 (50.0435%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69367-&gt;50555</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202066 / 404440 (49.9619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130178 / 259752 (50.1163%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43843-&gt;73479</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175644 / 350744 (50.0775%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146870 / 293576 (50.0279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67810-&gt;55369</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221589 / 442952 (50.0255%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165943 / 331080 (50.1217%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80804-&gt;76953</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307815 / 615624 (50.0005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196862 / 394840 (49.8587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45070-&gt;76047</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180130 / 360560 (49.9584%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112460 / 225008 (49.9804%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-16, 18-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100877-&gt;69495</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278192 / 555960 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212944 / 426328 (49.9484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66416-&gt;54612</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218702 / 436896 (50.0581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158428 / 316480 (50.0594%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89581-&gt;70726</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282544 / 565808 (49.9364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203565 / 406384 (50.0918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78358-&gt;55232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220635 / 441856 (49.9337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170286 / 340960 (49.9431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90750-&gt;69612</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278475 / 556896 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214490 / 428768 (50.0247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91068-&gt;86973</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">348131 / 695784 (50.0343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257066 / 513688 (50.0432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77965-&gt;87994</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311496 / 623720 (49.9416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217633 / 434664 (50.0692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59815-&gt;70949</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239857 / 478520 (50.1248%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183540 / 367048 (50.0044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60589-&gt;71130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242845 / 484712 (50.1009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153573 / 306904 (50.0394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55531-&gt;63662</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221923 / 444248 (49.9548%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143376 / 287776 (49.8221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55624-&gt;50672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202463 / 405376 (49.9445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147635 / 295888 (49.8956%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81144-&gt;96446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324933 / 649152 (50.0550%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270263 / 539408 (50.1036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66596-&gt;50503</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202125 / 404024 (50.0280%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148573 / 297256 (49.9815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69074-&gt;69087</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276561 / 552592 (50.0480%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177802 / 355096 (50.0715%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86488-&gt;91550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346101 / 691904 (50.0215%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240289 / 480832 (49.9736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59329-&gt;46196</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184813 / 369568 (50.0078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131810 / 263424 (50.0372%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60123-&gt;79906</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240746 / 480984 (50.0528%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138583 / 277048 (50.0213%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72478-&gt;40295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160904 / 322360 (49.9144%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122855 / 245720 (49.9980%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52485-&gt;82768</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209633 / 419880 (49.9269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198512 / 395848 (50.1485%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56330-&gt;77353</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226072 / 450640 (50.1669%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166557 / 332800 (50.0472%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72542-&gt;42806</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171289 / 342448 (50.0190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125535 / 250736 (50.0666%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54993-&gt;45553</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182249 / 364424 (50.0102%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130727 / 260568 (50.1700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99752-&gt;76405</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306384 / 611240 (50.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230186 / 460904 (49.9423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56318-&gt;52735</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211216 / 421880 (50.0654%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136643 / 273216 (50.0128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77491-&gt;51343</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205549 / 410744 (50.0431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164818 / 329368 (50.0407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78216-&gt;43702</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174665 / 349616 (49.9591%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120058 / 239760 (50.0742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57670-&gt;58732</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230664 / 461360 (49.9965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178455 / 356592 (50.0446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48745-&gt;76916</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194509 / 389960 (49.8792%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111432 / 222792 (50.0162%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72292-&gt;87493</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288623 / 578336 (49.9058%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238210 / 476832 (49.9568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58269-&gt;80843</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232958 / 466152 (49.9747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162850 / 325512 (50.0289%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80816-&gt;68402</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273470 / 547216 (49.9748%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220170 / 439728 (50.0696%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82723-&gt;73281</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292653 / 586248 (49.9197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194783 / 389288 (50.0357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42677-&gt;85864</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171170 / 341416 (50.1353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125265 / 250632 (49.9797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70710-&gt;61496</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245802 / 491968 (49.9630%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175139 / 350320 (49.9940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74691-&gt;62764</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250874 / 502112 (49.9638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174632 / 349984 (49.8971%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56748-&gt;60022</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227351 / 453984 (50.0791%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145753 / 291952 (49.9236%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64793-&gt;55805</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223455 / 446440 (50.0526%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160477 / 321544 (49.9083%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77064-&gt;73255</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292406 / 586040 (49.8952%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191480 / 384344 (49.8200%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76268-&gt;48628</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194412 / 389024 (49.9743%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133980 / 267936 (50.0045%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51707-&gt;60469</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206680 / 413656 (49.9642%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155801 / 311992 (49.9375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59145-&gt;82042</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237217 / 473160 (50.1346%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154705 / 309512 (49.9835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75174-&gt;59971</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239943 / 479768 (50.0123%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188881 / 376120 (50.2183%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89578-&gt;45781</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183733 / 366248 (50.1663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138510 / 277592 (49.8970%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46129-&gt;65896</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184717 / 369032 (50.0545%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111198 / 222232 (50.0369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43295-&gt;69228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173141 / 346360 (49.9887%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119400 / 238072 (50.1529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62198-&gt;71367</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248984 / 497584 (50.0386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166270 / 332016 (50.0789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57553-&gt;77063</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230564 / 460424 (50.0765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182659 / 365688 (49.9494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64781-&gt;62393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250191 / 499144 (50.1240%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177553 / 355848 (49.8957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65575-&gt;65948</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262214 / 524600 (49.9836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187441 / 375232 (49.9534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53591-&gt;37142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148442 / 297136 (49.9576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111201 / 222592 (49.9573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-8, 10-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67368-&gt;58450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234137 / 467600 (50.0721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171854 / 343600 (50.0157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55417-&gt;66319</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222132 / 443336 (50.1047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142452 / 285208 (49.9467%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82569-&gt;55648</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222650 / 445184 (50.0130%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154867 / 309184 (50.0889%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48954-&gt;38527</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153835 / 308216 (49.9114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120654 / 241416 (49.9776%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60425-&gt;73638</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241583 / 483400 (49.9758%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164546 / 329480 (49.9411%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62909-&gt;46077</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184083 / 368616 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125917 / 251896 (49.9877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82222-&gt;64238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257393 / 513904 (50.0858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181571 / 364272 (49.8449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82772-&gt;48056</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192411 / 384448 (50.0486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132379 / 265024 (49.9498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49635-&gt;51314</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198326 / 397080 (49.9461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133539 / 266824 (50.0476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68431-&gt;79792</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273710 / 547448 (49.9974%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192448 / 384424 (50.0614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69063-&gt;65069</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260446 / 520552 (50.0327%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157447 / 315560 (49.8945%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75986-&gt;61509</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245490 / 492072 (49.8890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186028 / 372696 (49.9141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61634-&gt;43467</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173922 / 347736 (50.0155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92074 / 184328 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70847-&gt;50969</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203287 / 407752 (49.8555%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158185 / 315560 (50.1283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72414-&gt;73001</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289038 / 579312 (49.8933%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190167 / 379832 (50.0661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52271-&gt;48355</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193787 / 386840 (50.0949%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118066 / 236168 (49.9924%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86289-&gt;70940</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284245 / 567520 (50.0855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187709 / 375376 (50.0056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79574-&gt;39585</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158803 / 316680 (50.1462%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117477 / 235896 (49.8003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55933-&gt;49841</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199312 / 398728 (49.9870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139111 / 278136 (50.0155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67780-&gt;81618</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271111 / 542240 (49.9983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196081 / 392640 (49.9391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79765-&gt;53885</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216018 / 431080 (50.1109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156127 / 312456 (49.9677%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50070-&gt;70921</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200047 / 400560 (49.9418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153862 / 307728 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-2, 4-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50019-&gt;58662</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200128 / 400152 (50.0130%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142550 / 285712 (49.8929%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67578-&gt;44408</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177713 / 355264 (50.0228%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134538 / 268480 (50.1110%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58236-&gt;49042</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195785 / 392336 (49.9024%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132713 / 265584 (49.9703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51920-&gt;56685</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208119 / 415360 (50.1057%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136298 / 272800 (49.9626%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73069-&gt;77838</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292284 / 584552 (50.0014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210796 / 422984 (49.8355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46928-&gt;73166</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188160 / 375424 (50.1193%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144733 / 289344 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52280-&gt;68154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209113 / 418240 (49.9983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131285 / 262608 (49.9928%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45702-&gt;69743</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182805 / 365616 (49.9992%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127410 / 254640 (50.0353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31939-&gt;57245</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127889 / 255512 (50.0521%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91225 / 181944 (50.1391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93273-&gt;79570</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318204 / 636560 (49.9881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234734 / 469408 (50.0064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86526-&gt;90128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346013 / 692208 (49.9869%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241199 / 481232 (50.1211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67072-&gt;73205</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268040 / 536576 (49.9538%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178753 / 356912 (50.0832%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43083-&gt;94418</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172320 / 344664 (49.9965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140742 / 281992 (49.9099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50269-&gt;62774</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201258 / 402152 (50.0453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117409 / 235656 (49.8222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76444-&gt;48107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192028 / 384856 (49.8961%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126376 / 252984 (49.9541%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66961-&gt;50444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201232 / 403552 (49.8652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140928 / 282320 (49.9178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63642-&gt;38957</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155670 / 311656 (49.9493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120532 / 240248 (50.1698%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70212-&gt;47961</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192185 / 383688 (50.0889%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120952 / 242104 (49.9587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46090-&gt;50531</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184142 / 368720 (49.9409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115956 / 231600 (50.0674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63945-&gt;63031</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252019 / 504248 (49.9792%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160930 / 322440 (49.9101%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65752-&gt;71219</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262740 / 526016 (49.9491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186849 / 374056 (49.9521%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45917-&gt;87538</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183997 / 367336 (50.0896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139067 / 276712 (50.2569%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55209-&gt;79373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220733 / 441672 (49.9767%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132021 / 263976 (50.0125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91238-&gt;78377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313037 / 627016 (49.9249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207464 / 415136 (49.9749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-13, 15-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53047-&gt;63713</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212088 / 424376 (49.9764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144253 / 288248 (50.0448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72449-&gt;55886</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223890 / 447088 (50.0774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131107 / 261696 (50.0990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74910-&gt;64265</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256852 / 514120 (49.9595%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177770 / 354760 (50.1099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54527-&gt;63654</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218501 / 436216 (50.0901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144318 / 288168 (50.0812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50940-&gt;49114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197022 / 392912 (50.1441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126517 / 253152 (49.9767%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98032-&gt;51482</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206010 / 411856 (50.0199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136600 / 273120 (50.0146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49128-&gt;42300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169035 / 338400 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107710 / 215312 (50.0251%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73293-&gt;54238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216787 / 433904 (49.9620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146844 / 293056 (50.1078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71787-&gt;46407</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186045 / 371256 (50.1123%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124886 / 249960 (49.9624%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51315-&gt;56151</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204855 / 410520 (49.9013%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140315 / 280952 (49.9427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68808-&gt;79872</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275120 / 550464 (49.9797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189247 / 378432 (50.0082%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72909-&gt;69991</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279232 / 559928 (49.8693%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209724 / 419320 (50.0153%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82475-&gt;67794</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271387 / 542352 (50.0389%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198251 / 396288 (50.0270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63427-&gt;64641</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253513 / 507416 (49.9616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184477 / 369144 (49.9743%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">2-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55127-&gt;75710</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220708 / 441016 (50.0453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151915 / 304872 (49.8291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52854-&gt;76316</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211300 / 422832 (49.9726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132322 / 264512 (50.0250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52940-&gt;44776</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179203 / 358208 (50.0276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117217 / 235568 (49.7593%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76286-&gt;81653</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305482 / 610288 (50.0554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235604 / 471912 (49.9254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-5, 7-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82282-&gt;75906</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303975 / 607248 (50.0578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223467 / 447008 (49.9917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97041-&gt;91156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">364664 / 729248 (50.0055%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297265 / 594896 (49.9692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67442-&gt;76510</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269550 / 539536 (49.9596%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173857 / 346816 (50.1295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53326-&gt;79419</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213772 / 426608 (50.1097%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153774 / 307248 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80774-&gt;60153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240876 / 481224 (50.0549%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166478 / 332824 (50.0198%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77912-&gt;73055</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291682 / 584440 (49.9079%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174129 / 349480 (49.8252%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57364-&gt;70401</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229549 / 458912 (50.0203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124556 / 249392 (49.9439%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44085-&gt;61310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176495 / 352680 (50.0439%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129021 / 258376 (49.9354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71760-&gt;43698</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174619 / 349584 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90582 / 180816 (50.0962%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56981-&gt;67761</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228315 / 455848 (50.0858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160961 / 321864 (50.0090%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67398-&gt;86593</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269897 / 539184 (50.0566%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207866 / 416384 (49.9217%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73448-&gt;84100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293361 / 587584 (49.9266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217158 / 434416 (49.9885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85376-&gt;61014</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243847 / 488112 (49.9572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190623 / 381248 (49.9997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69708-&gt;66356</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266027 / 530848 (50.1136%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186312 / 373008 (49.9485%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69993-&gt;57584</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230637 / 460672 (50.0653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173690 / 347344 (50.0052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69060-&gt;59468</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238189 / 475744 (50.0666%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176559 / 352176 (50.1337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94804-&gt;55906</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223722 / 447248 (50.0219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189012 / 377504 (50.0689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-6, 8-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50856-&gt;55052</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203591 / 406848 (50.0410%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126888 / 254272 (49.9025%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80470-&gt;57352</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229431 / 458816 (50.0050%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174629 / 349840 (49.9168%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76112-&gt;81501</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304340 / 608896 (49.9823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213384 / 425920 (50.0995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60263-&gt;39902</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159962 / 319216 (50.1109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124903 / 249584 (50.0445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48107-&gt;56723</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192436 / 384856 (50.0021%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99568 / 199512 (49.9058%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50421-&gt;40231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160514 / 321848 (49.8726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103049 / 207048 (49.7706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86403-&gt;61562</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245707 / 492496 (49.8902%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163820 / 327264 (50.0574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53152-&gt;89657</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212582 / 425216 (49.9939%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163330 / 326656 (50.0006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53795-&gt;61812</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215410 / 430360 (50.0534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158839 / 317912 (49.9632%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80326-&gt;65174</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260656 / 521392 (49.9923%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190917 / 381824 (50.0013%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74283-&gt;86022</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297357 / 594264 (50.0379%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210741 / 421696 (49.9746%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64000-&gt;51167</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204385 / 409336 (49.9309%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149175 / 297944 (50.0681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64120-&gt;62511</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250308 / 500088 (50.0528%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163803 / 328824 (49.8148%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66838-&gt;70742</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267892 / 534704 (50.1010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167606 / 335808 (49.9113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91053-&gt;87317</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349001 / 698536 (49.9618%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242964 / 485624 (50.0313%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54733-&gt;86735</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219037 / 437864 (50.0240%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151619 / 303832 (49.9022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64916-&gt;66392</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259393 / 519328 (49.9478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159663 / 319168 (50.0248%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58269-&gt;85594</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233037 / 466152 (49.9916%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164134 / 327944 (50.0494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44906-&gt;61129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179460 / 359248 (49.9543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145783 / 292000 (49.9257%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45393-&gt;89655</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181842 / 363144 (50.0744%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121351 / 242872 (49.9650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62864-&gt;57649</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230336 / 461192 (49.9436%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140212 / 279912 (50.0915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53064-&gt;59917</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212040 / 424512 (49.9491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157442 / 314040 (50.1344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79443-&gt;69721</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279365 / 557768 (50.0862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202389 / 404152 (50.0774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47525-&gt;63141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189746 / 380200 (49.9069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146317 / 292360 (50.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53954-&gt;83611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215702 / 431632 (49.9736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141101 / 282432 (49.9593%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75058-&gt;66250</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265563 / 530000 (50.1062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208974 / 417968 (49.9976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43362-&gt;61560</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173362 / 346896 (49.9752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143005 / 286448 (49.9235%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75836-&gt;95264</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302961 / 606688 (49.9369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245487 / 492096 (49.8860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88338-&gt;50398</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200946 / 403184 (49.8398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163181 / 326112 (50.0383%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61341-&gt;86681</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245600 / 490728 (50.0481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161838 / 323976 (49.9537%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55963-&gt;58449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223931 / 447704 (50.0176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157163 / 314584 (49.9590%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79474-&gt;80667</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317251 / 635792 (49.8986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226846 / 455056 (49.8501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57727-&gt;73865</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230848 / 461816 (49.9870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157442 / 314904 (49.9968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53454-&gt;44765</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178919 / 358120 (49.9606%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125810 / 251480 (50.0278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96087-&gt;64252</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256707 / 514016 (49.9414%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202752 / 404992 (50.0632%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67660-&gt;73683</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270365 / 541280 (49.9492%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156255 / 313376 (49.8618%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73003-&gt;51505</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205554 / 412040 (49.8869%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151985 / 304136 (49.9727%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52676-&gt;58143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210570 / 421408 (49.9682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190869 / 381232 (50.0664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62990-&gt;91169</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251860 / 503920 (49.9802%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180158 / 360480 (49.9773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
</tbody>
</table>

