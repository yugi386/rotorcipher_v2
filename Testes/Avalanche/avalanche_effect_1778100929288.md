# RotorCipher - Avalanche effect report

## Method

- Tentativas (`trials`): `100` amostras pseudoaleatórias de password.
- Tamanho da password: `64` bytes (`512` bits).
- Perturbação: um único bit da password `A` é invertido antes do Argon2id para criar a password `B`.
- Seleção do bit: `(trial * 73 + 19) mod 512` com numeração MSB-first.
- Gerador de password: SHAKE256 com domínio `ROTORCIPHER-AVALANCHE-PASSWORD-V2`, seed aleatória do relatório e número da tentativa.
- Seed aleatória das passwords: `3a5c0899fb07704e59f03841c433e231af8fefa667f843b64ea7282bd03f3c31`.
- Salt aleatório do relatório: `2b5ba1910ccc7b98f7571ba356dfbf53`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Nonce aleatório do relatório: `65a25f3ed7ec68c91ef876b3643c65fc`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Saída fixa comparada depois do SHAKE256 final: `1024` bytes (`8192` bits).
- Timestamp usado no nome do arquivo: `1778100929288`.
- Arquivo gerado: `tests/reports/avalanche_effect_1778100929288.md`.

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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253.2700</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13.1407</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Seed diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.4668</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2.5665</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42.1875</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55.6641</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Rotor data diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9953</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.0322</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8770</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0665</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff bits</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4102.7300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46.4902</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4000.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4225.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0822</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.5675</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48.8281</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51.5747</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9913</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8219-50.1877</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.11-&gt;25.49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65049.51-&gt;68307.95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.42</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0007</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.6161-50.1880</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23.95-&gt;24.99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64431.73-&gt;66369.79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.92</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9923</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7918-50.1486</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.47-&gt;24.83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64900.35-&gt;65529.71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9907</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8410-50.1602</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25.46-&gt;24.13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67443.68-&gt;64463.35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.53</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9983</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8124-50.1910</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.36-&gt;25.24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65550.60-&gt;67527.88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.63</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4032-4095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096-4159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160-4223</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1117997 (50.0206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4089 (49.9146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294018-&gt;313370</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1253903 (49.9958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4118 (50.2686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335429-&gt;331989</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281 (54.8828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1170799 (50.0147%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4117 (50.2563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311211-&gt;334114</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1139527 (50.0535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4044 (49.3652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309016-&gt;346038</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1221326 (49.9551%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310774-&gt;341037</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1066741 (49.9684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4068 (49.6582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324519-&gt;323225</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">457</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1165572 (49.9813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4155 (50.7202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315546-&gt;376092</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1170376 (49.9981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4109 (50.1587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">366480-&gt;301700</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1078598 (50.0005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4172 (50.9277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301968-&gt;326568</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1255052 (50.0002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4146 (50.6104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338925-&gt;351651</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1217988 (50.0181%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4168 (50.8789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323772-&gt;341673</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1396482 (49.9713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4095 (49.9878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;149</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">356126-&gt;415343</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282 (55.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1173205 (49.9488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4068 (49.6582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302965-&gt;357686</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1118428 (50.0319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4093 (49.9634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305146-&gt;346369</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1108725 (50.0248%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4041 (49.3286%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359369-&gt;309849</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1083676 (50.0006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4108 (50.1465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">343590-&gt;275095</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1124527 (50.0190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4142 (50.5615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338293-&gt;331049</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1024115 (50.0074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4130 (50.4150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301470-&gt;297878</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1067914 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4074 (49.7314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289166-&gt;339277</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1141318 (50.0081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4103 (50.0854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337303-&gt;349923</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1189284 (50.0056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4150 (50.6592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326599-&gt;321974</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1100401 (49.9790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4149 (50.6470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336805-&gt;296251</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233 (45.5078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1286530 (49.9678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4087 (49.8901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375994-&gt;342066</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1212974 (50.0374%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4038 (49.2920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">366043-&gt;332109</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1158351 (50.0375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4060 (49.5605%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">350543-&gt;331461</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216 (42.1875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1202591 (49.9587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4099 (50.0366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309361-&gt;340001</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">996923 (49.9577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4097 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270295-&gt;320942</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1149392 (50.0009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4225 (51.5747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307693-&gt;325641</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1195225 (50.0243%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4197 (51.2329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327753-&gt;332866</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269 (52.5391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1105558 (49.9905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4143 (50.5737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329408-&gt;306752</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1021174 (49.9995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4128 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322985-&gt;300231</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1227664 (50.0085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4043 (49.3530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">358662-&gt;345402</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1011871 (50.0393%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301304-&gt;315429</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1150786 (50.0417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331103-&gt;313896</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1194796 (50.0275%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4054 (49.4873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311930-&gt;356595</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237 (46.2891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1211478 (50.0487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4133 (50.4517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307312-&gt;390296</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1174929 (49.9975%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4046 (49.3896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318536-&gt;346735</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1045149 (49.9622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4143 (50.5737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304349-&gt;330252</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1197209 (49.9493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321783-&gt;325417</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1209838 (49.9614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4112 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329297-&gt;360798</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276 (53.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1222954 (49.9341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4126 (50.3662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">348923-&gt;313390</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238 (46.4844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1151309 (49.9575%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4000 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288072-&gt;350782</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229 (44.7266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1095126 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4063 (49.5972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294606-&gt;304167</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1250886 (50.0313%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4081 (49.8169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;144</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313840-&gt;388028</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233 (45.5078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1188847 (50.0665%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4106 (50.1221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337394-&gt;320610</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1260364 (50.0179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4106 (50.1221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320172-&gt;354280</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1050478 (49.8770%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4111 (50.1831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277230-&gt;365929</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1192101 (50.0130%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4056 (49.5117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">354375-&gt;323127</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">451</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1400818 (49.9775%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4219 (51.5015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373278-&gt;370607</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">980403 (49.9810%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4120 (50.2930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245194-&gt;369642</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1070393 (49.9502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4056 (49.5117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289792-&gt;293138</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237 (46.2891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1091410 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4157 (50.7446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286582-&gt;347778</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1293883 (49.9698%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4064 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346329-&gt;349091</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1071382 (49.9747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4155 (50.7202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282801-&gt;359365</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1241438 (49.9795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4076 (49.7559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340550-&gt;354500</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1064959 (49.9502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4152 (50.6836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298068-&gt;295791</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1256843 (50.0219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4073 (49.7192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359428-&gt;351747</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1261408 (49.9743%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4002 (48.8525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">328127-&gt;332952</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1265707 (49.9968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4078 (49.7803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375477-&gt;320078</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1253365 (50.0002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4064 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">386785-&gt;316486</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284 (55.4688%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1029205 (49.9659%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4127 (50.3784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335558-&gt;323748</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1071552 (49.9853%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4130 (50.4150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324812-&gt;323739</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228 (44.5312%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1368953 (49.9748%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4112 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;140</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">345260-&gt;377216</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1087900 (49.9701%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4101 (50.0610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303732-&gt;329885</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229 (44.7266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1070950 (50.0453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4150 (50.6592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320040-&gt;276818</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1128617 (49.9965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4114 (50.2197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335448-&gt;310241</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1218582 (50.0132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4119 (50.2808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376707-&gt;314478</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1164936 (50.0072%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4139 (50.5249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351378-&gt;324022</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1124399 (49.9998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4136 (50.4883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">363266-&gt;294375</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1318794 (49.9875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4024 (49.1211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375318-&gt;341687</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239 (46.6797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1101851 (50.0287%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4192 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277222-&gt;348629</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1062009 (50.0098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4030 (49.1943%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282963-&gt;326446</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1137073 (49.9985%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4022 (49.0967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284277-&gt;355974</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237 (46.2891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1087345 (49.9675%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4079 (49.7925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305568-&gt;315808</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1067898 (50.0192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4101 (50.0610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317471-&gt;311651</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1008839 (49.9902%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4197 (51.2329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272315-&gt;338393</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">447</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1040802 (49.9642%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4075 (49.7437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;103</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332417-&gt;292589</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1096354 (49.9944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4057 (49.5239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147-&gt;103</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">397103-&gt;274119</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1319049 (50.0064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4142 (50.5615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376404-&gt;373851</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273 (53.3203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1310945 (50.0019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4186 (51.0986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341332-&gt;338193</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1137663 (49.9560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4170 (50.9033%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">347947-&gt;324525</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1338585 (50.0368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4117 (50.2563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351344-&gt;378358</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1182034 (49.9903%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4101 (50.0610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295566-&gt;334127</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238 (46.4844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1090454 (50.0175%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4097 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282164-&gt;337976</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1188628 (49.9684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4062 (49.5850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">348400-&gt;318471</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273 (53.3203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1279997 (49.9941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377215-&gt;335885</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1216447 (50.0516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4014 (48.9990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337134-&gt;325772</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1110278 (49.9990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4085 (49.8657%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">406328-&gt;306906</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">940407 (50.0581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4100 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298179-&gt;286664</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1264601 (49.9931%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335975-&gt;350903</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1101198 (49.9814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4094 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351448-&gt;285476</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1179619 (50.0042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4107 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375950-&gt;300300</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">997063 (50.0268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4118 (50.2686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265674-&gt;356448</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1246377 (49.9198%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4103 (50.0854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325810-&gt;357756</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1160780 (50.0014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4058 (49.5361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">364426-&gt;309784</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1116693 (50.0239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4144 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325993-&gt;339105</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">988748 (49.9285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4102 (50.0732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257544-&gt;324261</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1187861 (50.0046%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4029 (49.1821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344790-&gt;342223</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1351702 (49.9579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4159 (50.7690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361993-&gt;338210</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285 (55.6641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1293197 (49.9932%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4065 (49.6216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">345252-&gt;348328</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51627-&gt;81947</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206427 / 413016 (49.9804%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146699 / 292472 (50.1583%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68526-&gt;65004</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260245 / 520032 (50.0440%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156036 / 311808 (50.0423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57632-&gt;51176</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204758 / 409408 (50.0132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139987 / 279728 (50.0440%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47712-&gt;51378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190892 / 381696 (50.0115%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115607 / 230992 (50.0481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68521-&gt;63865</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255675 / 510920 (50.0421%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160318 / 321288 (49.8985%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74054-&gt;71468</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286041 / 571744 (50.0296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189021 / 376960 (50.1435%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43703-&gt;47201</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174982 / 349624 (50.0486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122812 / 245544 (50.0163%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67201-&gt;82190</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268248 / 537608 (49.8966%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160343 / 321128 (49.9312%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77121-&gt;68467</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273942 / 547736 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190676 / 381032 (50.0420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73350-&gt;62663</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250690 / 501304 (50.0076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171161 / 342984 (49.9035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69043-&gt;61216</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244707 / 489728 (49.9679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168384 / 337024 (49.9620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58716-&gt;56209</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224745 / 449672 (49.9798%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153225 / 306000 (50.0735%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60565-&gt;81378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242980 / 484520 (50.1486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167091 / 333304 (50.1317%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64738-&gt;56475</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225573 / 451800 (49.9276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166353 / 333800 (49.8361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58149-&gt;78836</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232794 / 465192 (50.0426%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146688 / 293400 (49.9959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58873-&gt;74689</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236129 / 470984 (50.1352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112509 / 225128 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51095-&gt;51838</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204988 / 408760 (50.1487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129938 / 260328 (49.9132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81565-&gt;57126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228736 / 457008 (50.0508%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165275 / 330560 (49.9985%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64085-&gt;81385</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256262 / 512680 (49.9848%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184547 / 369880 (49.8937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20, 22-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53398-&gt;81000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213412 / 427184 (49.9579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156646 / 313552 (49.9585%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73433-&gt;86184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293091 / 587464 (49.8909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198999 / 398008 (49.9987%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62432-&gt;64250</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249864 / 499456 (50.0272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181608 / 363632 (49.9428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45210-&gt;50624</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180853 / 361680 (50.0036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145387 / 290176 (50.1030%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60610-&gt;76058</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242519 / 484880 (50.0163%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191175 / 382736 (49.9496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69089-&gt;63921</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254999 / 511368 (49.8660%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186247 / 372232 (50.0352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94203-&gt;48103</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192079 / 384824 (49.9135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142520 / 285880 (49.8531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-15, 17-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39833-&gt;78833</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158614 / 318664 (49.7747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95974 / 192008 (49.9844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53237-&gt;67220</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213251 / 425896 (50.0711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155518 / 310440 (50.0960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70343-&gt;58778</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235385 / 470224 (50.0581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174098 / 347920 (50.0397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66903-&gt;70291</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267412 / 535224 (49.9626%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172939 / 346088 (49.9697%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42265-&gt;73843</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168646 / 338120 (49.8776%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133427 / 267208 (49.9338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51963-&gt;77071</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207835 / 415704 (49.9959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163342 / 327400 (49.8907%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78056-&gt;61317</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245198 / 490536 (49.9857%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204471 / 409176 (49.9714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80216-&gt;72911</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291568 / 583288 (49.9870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202419 / 405112 (49.9662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63046-&gt;90950</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252325 / 504368 (50.0280%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201572 / 403728 (49.9277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71528-&gt;70674</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282453 / 565392 (49.9570%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194870 / 391232 (49.8093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69773-&gt;45417</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181841 / 363336 (50.0476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136750 / 272872 (50.1151%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71244-&gt;72320</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285334 / 569952 (50.0628%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188281 / 376704 (49.9812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60988-&gt;69007</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244096 / 487904 (50.0295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154481 / 308992 (49.9951%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92947-&gt;44282</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176652 / 354256 (49.8656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135198 / 271104 (49.8694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57258-&gt;74592</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229440 / 458064 (50.0891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168565 / 337856 (49.8926%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82858-&gt;50537</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202127 / 404296 (49.9948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138284 / 276616 (49.9913%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43969-&gt;51658</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175376 / 351752 (49.8579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132587 / 265496 (49.9394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67366-&gt;88357</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268832 / 538928 (49.8827%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189508 / 378864 (50.0201%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50517-&gt;61424</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202823 / 404136 (50.1868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151192 / 301920 (50.0768%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78630-&gt;65678</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263089 / 525424 (50.0718%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205827 / 411184 (50.0572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71986-&gt;81656</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287905 / 575888 (49.9932%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215513 / 431968 (49.8910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89031-&gt;76820</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306774 / 614560 (49.9177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232008 / 463816 (50.0216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47107-&gt;51896</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188594 / 376856 (50.0440%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140346 / 281000 (49.9452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52171-&gt;75601</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208690 / 417368 (50.0014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138243 / 276264 (50.0402%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51857-&gt;64209</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207440 / 414856 (50.0029%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151695 / 303816 (49.9299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71558-&gt;65025</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260212 / 520200 (50.0215%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156942 / 313536 (50.0555%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72187-&gt;90158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289059 / 577496 (50.0539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220994 / 441960 (50.0032%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79709-&gt;66857</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267691 / 534856 (50.0492%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203739 / 408024 (49.9331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48461-&gt;55424</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193586 / 387688 (49.9335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140498 / 279992 (50.1793%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78171-&gt;71366</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284572 / 570928 (49.8438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193214 / 387984 (49.7995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75695-&gt;83137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302845 / 605560 (50.0107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200101 / 400472 (49.9663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60855-&gt;77788</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243681 / 486840 (50.0536%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177541 / 354760 (50.0454%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83326-&gt;85508</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">333146 / 666608 (49.9763%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215065 / 430080 (50.0058%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58079-&gt;97544</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232238 / 464632 (49.9832%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169000 / 338040 (49.9941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54926-&gt;77742</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219761 / 439408 (50.0130%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170587 / 340192 (50.1443%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55682-&gt;75769</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222717 / 445456 (49.9975%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164784 / 328512 (50.1607%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63881-&gt;79782</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255179 / 511048 (49.9325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198316 / 396824 (49.9758%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61944-&gt;52581</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209757 / 420648 (49.8652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148758 / 297848 (49.9443%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66532-&gt;71812</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265791 / 532256 (49.9367%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172424 / 345728 (49.8727%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70073-&gt;52114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208477 / 416912 (50.0050%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130836 / 261584 (50.0168%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57932-&gt;81399</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231656 / 463456 (49.9845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143131 / 286144 (50.0206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52133-&gt;72693</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209141 / 417064 (50.1460%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126657 / 252872 (50.0874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66369-&gt;58611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234625 / 468888 (50.0386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192175 / 385064 (49.9073%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58639-&gt;81552</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234529 / 469112 (49.9942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174548 / 348936 (50.0229%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91836-&gt;48865</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195254 / 390920 (49.9473%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149229 / 297944 (50.0863%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76863-&gt;52374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209428 / 418992 (49.9838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168170 / 337248 (49.8654%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66385-&gt;51520</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206219 / 412160 (50.0337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132889 / 265024 (50.1423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63982-&gt;88848</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256748 / 511856 (50.1602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207800 / 415728 (49.9846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60303-&gt;68242</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241076 / 482424 (49.9718%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180273 / 361176 (49.9128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80908-&gt;53984</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215782 / 431872 (49.9643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139515 / 279424 (49.9295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66979-&gt;56942</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227795 / 455536 (50.0059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160136 / 320768 (49.9227%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50201-&gt;54380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200386 / 401608 (49.8959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139679 / 279800 (49.9210%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60998-&gt;52606</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210772 / 420848 (50.0827%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146381 / 292496 (50.0455%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84504-&gt;57183</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228941 / 457464 (50.0457%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175374 / 349704 (50.1493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41660-&gt;91684</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166977 / 333280 (50.1011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139931 / 279600 (50.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81401-&gt;80928</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323838 / 647424 (50.0195%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220707 / 442408 (49.8877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60925-&gt;55361</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221411 / 442888 (49.9925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123997 / 247176 (50.1655%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66023-&gt;46034</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183867 / 368272 (49.9270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113505 / 227360 (49.9230%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88284-&gt;57042</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228434 / 456336 (50.0583%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157621 / 314272 (50.1543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58399-&gt;87528</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233905 / 467192 (50.0661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202107 / 403640 (50.0711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58810-&gt;43725</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174928 / 349800 (50.0080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92586 / 185128 (50.0119%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46185-&gt;54911</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184633 / 369480 (49.9710%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127872 / 255496 (50.0485%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-8, 10-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66606-&gt;36212</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144977 / 289696 (50.0445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109566 / 218288 (50.1933%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71470-&gt;75502</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285672 / 571760 (49.9636%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161937 / 322720 (50.1788%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51051-&gt;59807</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204310 / 408408 (50.0260%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146060 / 292440 (49.9453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53357-&gt;66762</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213598 / 426856 (50.0398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141723 / 282752 (50.1227%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48132-&gt;87632</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192139 / 385056 (49.8990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124682 / 248592 (50.1553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59380-&gt;69887</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237470 / 475040 (49.9895%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155125 / 310296 (49.9926%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77246-&gt;55189</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220397 / 441512 (49.9187%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167396 / 334136 (50.0982%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82117-&gt;59720</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238590 / 477760 (49.9393%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133286 / 266720 (49.9723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51391-&gt;71795</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205570 / 411128 (50.0015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128515 / 256744 (50.0557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80778-&gt;51155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204538 / 409240 (49.9800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135497 / 270536 (50.0846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63807-&gt;100721</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255099 / 510456 (49.9747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207295 / 414504 (50.0104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59210-&gt;66532</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237521 / 473680 (50.1438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148589 / 298256 (49.8193%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55732-&gt;59775</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222605 / 445856 (49.9276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127368 / 254440 (50.0582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78720-&gt;67382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269540 / 539056 (50.0022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205512 / 411920 (49.8912%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64373-&gt;46400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186093 / 371200 (50.1328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120556 / 240592 (50.1081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62062-&gt;81939</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247968 / 496496 (49.9436%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184595 / 370304 (49.8496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65712-&gt;66478</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263078 / 525696 (50.0438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141067 / 281824 (50.0550%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60448-&gt;53817</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214605 / 430536 (49.8460%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154499 / 309800 (49.8706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56424-&gt;67009</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226111 / 451392 (50.0919%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145464 / 291776 (49.8547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87178-&gt;45861</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183594 / 366888 (50.0409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123884 / 247560 (50.0420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63646-&gt;74096</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254430 / 509168 (49.9698%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190654 / 380912 (50.0520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69109-&gt;55468</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221661 / 443744 (49.9525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143636 / 287744 (49.9180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59033-&gt;79259</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236100 / 472264 (49.9932%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164063 / 328136 (49.9985%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61819-&gt;52022</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207890 / 416176 (49.9524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140058 / 280888 (49.8626%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78260-&gt;46872</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187506 / 374976 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128311 / 257936 (49.7453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98252-&gt;86958</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">347419 / 695664 (49.9406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264786 / 529168 (50.0382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78630-&gt;76955</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307615 / 615640 (49.9667%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181369 / 362792 (49.9926%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54378-&gt;61040</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217976 / 435024 (50.1067%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150293 / 300096 (50.0816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74892-&gt;74847</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299416 / 598776 (50.0047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192956 / 385376 (50.0695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97034-&gt;58404</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234070 / 467232 (50.0972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177193 / 354560 (49.9755%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79048-&gt;54697</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218559 / 437576 (49.9477%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185924 / 371896 (49.9935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60691-&gt;83121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242953 / 485528 (50.0389%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156969 / 313704 (50.0373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90184-&gt;66117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265045 / 528936 (50.1091%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179276 / 358216 (50.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54448-&gt;74984</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217785 / 435584 (49.9984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120807 / 242464 (49.8247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73873-&gt;65730</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263502 / 525840 (50.1107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176244 / 352016 (50.0670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86414-&gt;57452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229357 / 459616 (49.9019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166799 / 332848 (50.1127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45624-&gt;67178</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182662 / 364992 (50.0455%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143991 / 287888 (50.0163%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44884-&gt;47334</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179532 / 359072 (49.9989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111170 / 223056 (49.8395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56707-&gt;77538</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226102 / 453656 (49.8400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161907 / 323912 (49.9849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75737-&gt;70336</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281165 / 562688 (49.9682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194040 / 387872 (50.0268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66180-&gt;63116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252669 / 504928 (50.0406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147032 / 294448 (49.9348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65853-&gt;81677</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263123 / 526824 (49.9451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175253 / 350104 (50.0574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64748-&gt;68194</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259128 / 517984 (50.0263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148962 / 297696 (50.0383%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41903-&gt;62596</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167488 / 335224 (49.9630%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132158 / 264088 (50.0432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39227-&gt;61325</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156426 / 313816 (49.8464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100466 / 201144 (49.9473%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69588-&gt;48735</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194748 / 389880 (49.9508%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141326 / 282584 (50.0120%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54829-&gt;80092</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219133 / 438632 (49.9583%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150630 / 302488 (49.7970%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-9, 11-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57505-&gt;59387</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230148 / 460040 (50.0278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143467 / 286072 (50.1507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71268-&gt;57414</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229535 / 459312 (49.9737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157511 / 314096 (50.1474%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68456-&gt;83124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274279 / 547648 (50.0831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193119 / 385808 (50.0557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52993-&gt;46497</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185585 / 371976 (49.8917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150692 / 300520 (50.1438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57471-&gt;79219</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229845 / 459768 (49.9915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173339 / 345784 (50.1293%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73740-&gt;92739</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295236 / 589920 (50.0468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222803 / 446544 (49.8950%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50722-&gt;51836</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203029 / 405776 (50.0347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108339 / 216800 (49.9719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63237-&gt;67672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252774 / 505896 (49.9656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170960 / 342184 (49.9614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82722-&gt;53630</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214861 / 429040 (50.0795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134694 / 269104 (50.0528%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57332-&gt;66989</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229325 / 458656 (49.9993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135550 / 270888 (50.0391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80891-&gt;82111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323661 / 647128 (50.0150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230650 / 460696 (50.0656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89701-&gt;44644</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178587 / 357152 (50.0031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154912 / 310672 (49.8635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50897-&gt;79987</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203599 / 407176 (50.0027%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156849 / 313752 (49.9914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62932-&gt;61045</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244305 / 488360 (50.0256%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187847 / 375680 (50.0019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44987-&gt;38965</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155406 / 311720 (49.8544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105060 / 211112 (49.7651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47113-&gt;92048</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188113 / 376904 (49.9101%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130396 / 260632 (50.0307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65870-&gt;44238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177093 / 353904 (50.0398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130179 / 260064 (50.0565%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57927-&gt;38707</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154786 / 309656 (49.9864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127037 / 253800 (50.0540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69080-&gt;58125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232252 / 465000 (49.9467%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181342 / 362976 (49.9598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82995-&gt;67113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268930 / 536904 (50.0890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213442 / 427624 (49.9135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53041-&gt;70644</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212187 / 424328 (50.0054%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155126 / 309688 (50.0911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65623-&gt;78665</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263061 / 524984 (50.1084%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171100 / 343064 (49.8741%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78282-&gt;71808</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286382 / 574464 (49.8520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218887 / 438640 (49.9013%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76592-&gt;84485</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306740 / 612736 (50.0607%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212928 / 426232 (49.9559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85124-&gt;39800</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159294 / 318400 (50.0295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113923 / 227712 (50.0294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70633-&gt;56588</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226610 / 452704 (50.0570%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131896 / 263680 (50.0212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86395-&gt;51905</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207373 / 415240 (49.9405%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140587 / 281352 (49.9684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41032-&gt;85957</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164082 / 328256 (49.9860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120695 / 241440 (49.9896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40287-&gt;47664</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161370 / 322296 (50.0689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96803 / 194136 (49.8635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62957-&gt;73315</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252436 / 503656 (50.1207%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168168 / 337336 (49.8518%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59530-&gt;51633</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206848 / 413064 (50.0765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149975 / 298752 (50.2005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78591-&gt;91141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314573 / 628728 (50.0332%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192777 / 386488 (49.8792%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60711-&gt;59184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237186 / 473472 (50.0950%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151769 / 303664 (49.9793%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53994-&gt;67883</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215762 / 431952 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151604 / 303208 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78277-&gt;44055</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176417 / 352440 (50.0559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129789 / 260056 (49.9081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69137-&gt;82111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276957 / 553096 (50.0739%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178302 / 355928 (50.0950%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56236-&gt;79388</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224695 / 449888 (49.9447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167286 / 334128 (50.0664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54062-&gt;57277</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216010 / 432496 (49.9450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154021 / 307696 (50.0562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64274-&gt;50879</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204148 / 407032 (50.1553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95365 / 190664 (50.0173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68221-&gt;86940</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272986 / 545768 (50.0187%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180892 / 362072 (49.9602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63034-&gt;85004</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252654 / 504272 (50.1027%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165489 / 330992 (49.9979%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45070-&gt;68893</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180441 / 360560 (50.0447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111522 / 222688 (50.0799%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55623-&gt;78895</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222966 / 444984 (50.1065%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151804 / 303288 (50.0528%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72545-&gt;67808</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271540 / 542464 (50.0568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199022 / 399328 (49.8392%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71040-&gt;89696</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283877 / 568320 (49.9502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203500 / 406528 (50.0581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47306-&gt;88130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188923 / 378448 (49.9205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160430 / 320864 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73282-&gt;72732</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290448 / 581856 (49.9175%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197435 / 395200 (49.9582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61726-&gt;56031</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224554 / 448248 (50.0959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129583 / 259696 (49.8980%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83582-&gt;65038</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260324 / 520304 (50.0331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206961 / 414384 (49.9443%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-7, 9-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52640-&gt;64804</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210680 / 421120 (50.0285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154844 / 309504 (50.0297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78530-&gt;75463</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301957 / 603704 (50.0174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208381 / 416944 (49.9782%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56344-&gt;79814</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225284 / 450752 (49.9796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134729 / 269136 (50.0598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59425-&gt;93238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237671 / 475400 (49.9939%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182828 / 365240 (50.0569%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75240-&gt;35443</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141428 / 283544 (49.8787%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113344 / 227224 (49.8821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34810-&gt;46294</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138809 / 278480 (49.8452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94479 / 189248 (49.9234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75816-&gt;64824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258781 / 518592 (49.9007%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187982 / 375632 (50.0442%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50238-&gt;72876</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200559 / 401904 (49.9022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155531 / 311760 (49.8881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84278-&gt;75416</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301948 / 603328 (50.0471%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214625 / 428912 (50.0394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58197-&gt;61370</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232428 / 465576 (49.9227%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142620 / 285496 (49.9552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53254-&gt;50931</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203493 / 407448 (49.9433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116329 / 233144 (49.8958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54897-&gt;57514</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219681 / 439176 (50.0212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151848 / 304040 (49.9434%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64228-&gt;69430</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256866 / 513824 (49.9910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161227 / 322240 (50.0332%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51709-&gt;76700</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206435 / 413672 (49.9031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151064 / 303416 (49.7878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81168-&gt;54564</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217898 / 436512 (49.9180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158950 / 317472 (50.0674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77295-&gt;102590</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308958 / 618360 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245489 / 491096 (49.9880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65734-&gt;72779</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262687 / 525872 (49.9527%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159258 / 318040 (50.0748%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65299-&gt;62656</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250212 / 501248 (49.9178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160497 / 321952 (49.8512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52824-&gt;53027</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211128 / 422592 (49.9602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127283 / 254920 (49.9306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76566-&gt;46992</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187526 / 375936 (49.8824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156572 / 312944 (50.0320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88500-&gt;77936</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311401 / 623488 (49.9450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218557 / 437280 (49.9810%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78485-&gt;88122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313516 / 627880 (49.9325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206836 / 413128 (50.0658%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68286-&gt;78046</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272843 / 546288 (49.9449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199655 / 398608 (50.0881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-9, 11-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18, 20-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45892-&gt;48991</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183204 / 367136 (49.9009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103176 / 206056 (50.0718%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41300-&gt;66796</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165228 / 330400 (50.0085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113304 / 225936 (50.1487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54109-&gt;68827</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216518 / 432872 (50.0189%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157462 / 314328 (50.0948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57789-&gt;43361</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173166 / 346888 (49.9199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114931 / 229912 (49.9891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64122-&gt;81360</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256579 / 512976 (50.0177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155755 / 310480 (50.1659%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59242-&gt;68848</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237502 / 473936 (50.1127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165246 / 330032 (50.0697%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58269-&gt;51757</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206779 / 414056 (49.9399%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122285 / 244744 (49.9645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55184-&gt;58841</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221100 / 441472 (50.0825%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146382 / 292112 (50.1116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46073-&gt;70246</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184547 / 368584 (50.0692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126857 / 253800 (49.9831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62508-&gt;85594</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249390 / 500064 (49.8716%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194163 / 387840 (50.0627%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83571-&gt;82257</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">328996 / 658056 (49.9951%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248438 / 496056 (50.0827%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60421-&gt;77036</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241949 / 483368 (50.0548%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141807 / 284024 (49.9278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61267-&gt;72895</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246004 / 490136 (50.1910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179257 / 357320 (50.1671%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59368-&gt;81358</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238226 / 474944 (50.1588%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175249 / 349840 (50.0940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-16, 18-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63260-&gt;65063</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253796 / 506080 (50.1494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150457 / 301072 (49.9738%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60684-&gt;55231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220815 / 441848 (49.9753%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154690 / 309896 (49.9167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86774-&gt;70288</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280838 / 562304 (49.9442%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213989 / 427952 (50.0030%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67308-&gt;48670</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195172 / 389360 (50.1264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116652 / 233792 (49.8956%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72353-&gt;68611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274221 / 548888 (49.9594%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177525 / 354248 (50.1132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60244-&gt;90932</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241140 / 481952 (50.0340%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145592 / 290496 (50.1184%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67365-&gt;65913</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263927 / 527304 (50.0522%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149904 / 299784 (50.0040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66334-&gt;69522</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265270 / 530672 (49.9876%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154596 / 308832 (50.0583%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53876-&gt;59302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215806 / 431008 (50.0701%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155548 / 311408 (49.9499%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69145-&gt;55182</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220007 / 441456 (49.8367%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174268 / 348232 (50.0436%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56856-&gt;91289</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226567 / 454848 (49.8116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145218 / 291024 (49.8990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59366-&gt;80996</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237206 / 474928 (49.9457%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143631 / 286736 (50.0917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46158-&gt;72095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184564 / 369264 (49.9816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115904 / 232704 (49.8075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45705-&gt;66367</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182134 / 365640 (49.8124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140855 / 281032 (50.1206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70071-&gt;48151</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192186 / 385208 (49.8915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110883 / 222040 (49.9383%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79754-&gt;47371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189844 / 378968 (50.0950%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126300 / 252344 (50.0507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64536-&gt;62412</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249370 / 499296 (49.9443%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181141 / 362368 (49.9881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76980-&gt;86307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308382 / 615840 (50.0750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218427 / 437128 (49.9687%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63034-&gt;78886</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252319 / 504272 (50.0363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159650 / 318528 (50.1212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66270-&gt;63938</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255337 / 511504 (49.9189%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162784 / 325504 (50.0098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83676-&gt;72278</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289197 / 578224 (50.0147%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203978 / 408240 (49.9652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73892-&gt;77476</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295599 / 591136 (50.0052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163913 / 327120 (50.1079%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69625-&gt;86286</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278407 / 557000 (49.9833%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226957 / 454496 (49.9360%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79815-&gt;70629</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282278 / 565032 (49.9579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178888 / 358744 (49.8651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49489-&gt;71141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198106 / 395912 (50.0379%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104023 / 208392 (49.9170%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54050-&gt;60569</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215990 / 432400 (49.9514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157438 / 315168 (49.9537%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44238-&gt;65558</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176833 / 353904 (49.9664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134528 / 268080 (50.1820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39053-&gt;86158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155799 / 312424 (49.8678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117021 / 233656 (50.0826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58364-&gt;86216</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233675 / 466912 (50.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162831 / 324784 (50.1352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57455-&gt;77738</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229471 / 459640 (49.9241%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143995 / 287752 (50.0414%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52286-&gt;52266</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209285 / 418128 (50.0529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130098 / 260656 (49.9118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62654-&gt;67644</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249793 / 501232 (49.8358%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184554 / 368768 (50.0461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57743-&gt;43034</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171913 / 344272 (49.9352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126095 / 252096 (50.0186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59654-&gt;52456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209931 / 419648 (50.0255%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132314 / 264896 (49.9494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75725-&gt;64102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256564 / 512816 (50.0304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177721 / 356096 (49.9082%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47808-&gt;45628</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182720 / 365024 (50.0570%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114101 / 227728 (50.1041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48635-&gt;81949</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194134 / 389080 (49.8957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147427 / 295176 (49.9455%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56082-&gt;89240</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224403 / 448656 (50.0167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155741 / 310784 (50.1123%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58332-&gt;66859</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233589 / 466656 (50.0559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126030 / 252608 (49.8915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90738-&gt;101846</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">362635 / 725904 (49.9563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273343 / 546640 (50.0042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74115-&gt;76660</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296132 / 592920 (49.9447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206597 / 412368 (50.1002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75971-&gt;63976</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255618 / 511808 (49.9441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141969 / 283728 (50.0370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49168-&gt;60940</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197099 / 393344 (50.1086%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120045 / 240624 (49.8890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56337-&gt;45669</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182399 / 365352 (49.9242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101109 / 202168 (50.0124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60501-&gt;69826</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241866 / 484008 (49.9715%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141245 / 281752 (50.1310%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45832-&gt;77808</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183315 / 366656 (49.9965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123091 / 246544 (49.9266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91380-&gt;76560</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306105 / 612480 (49.9780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190287 / 381120 (49.9284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42980-&gt;79136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171932 / 343840 (50.0035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104275 / 208704 (49.9631%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42108-&gt;56035</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168164 / 336864 (49.9204%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122848 / 247056 (49.7248%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74452-&gt;85488</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298031 / 595616 (50.0374%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197803 / 395120 (50.0615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65539-&gt;96649</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262374 / 524312 (50.0416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206638 / 412824 (50.0547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58856-&gt;60723</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235181 / 470848 (49.9484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158033 / 315856 (50.0332%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70096-&gt;41700</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166441 / 333600 (49.8924%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121711 / 243344 (50.0160%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71607-&gt;69940</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279411 / 559520 (49.9376%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183051 / 366792 (49.9059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62354-&gt;57992</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231812 / 463936 (49.9664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142497 / 285376 (49.9331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">2-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33573-&gt;54546</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133261 / 268584 (49.6161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101110 / 203160 (49.7687%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87160-&gt;83711</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334664 / 669688 (49.9731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233756 / 466616 (50.0960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50363-&gt;58676</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201488 / 402904 (50.0089%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129157 / 259280 (49.8137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64618-&gt;40866</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163734 / 326928 (50.0826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107094 / 214400 (49.9506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73345-&gt;84997</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293607 / 586760 (50.0387%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196579 / 393400 (49.9692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62633-&gt;64357</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250699 / 501064 (50.0333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133977 / 267528 (50.0796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84292-&gt;54759</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218950 / 438072 (49.9804%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186401 / 372472 (50.0443%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49888-&gt;74186</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199846 / 399104 (50.0737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141131 / 282512 (49.9558%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89270-&gt;73448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293741 / 587584 (49.9913%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235977 / 473456 (49.8414%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76684-&gt;78483</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306628 / 613472 (49.9824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181984 / 365184 (49.8335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74594-&gt;73993</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295089 / 591944 (49.8508%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195528 / 389736 (50.1693%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54579-&gt;65266</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218600 / 436632 (50.0650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144492 / 288456 (50.0915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63126-&gt;51114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204361 / 408912 (49.9768%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129840 / 259728 (49.9908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59144-&gt;64096</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236730 / 473152 (50.0325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153372 / 305728 (50.1662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63993-&gt;62198</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248370 / 497584 (49.9152%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164492 / 328312 (50.1023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77930-&gt;69162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276532 / 553296 (49.9790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188851 / 376992 (50.0942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83280-&gt;67647</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270387 / 541176 (49.9629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206762 / 413352 (50.0208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83565-&gt;50731</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202873 / 405848 (49.9874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140542 / 281608 (49.9070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66709-&gt;70340</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267545 / 533672 (50.1329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190962 / 382496 (49.9252%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64571-&gt;38988</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156106 / 311904 (50.0494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106113 / 212544 (49.9252%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86697-&gt;79480</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317762 / 635840 (49.9752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211403 / 422320 (50.0575%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73616-&gt;76762</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294597 / 588928 (50.0226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174538 / 347872 (50.1731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85277-&gt;78254</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313198 / 626032 (50.0291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228034 / 455864 (50.0224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23, 25-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76624-&gt;43002</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171702 / 344016 (49.9111%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138974 / 278128 (49.9676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51641-&gt;83827</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206324 / 413128 (49.9419%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157094 / 314728 (49.9142%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63071-&gt;59943</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239300 / 479544 (49.9016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148545 / 297272 (49.9694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45622-&gt;79707</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182671 / 364976 (50.0501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101295 / 202720 (49.9679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81592-&gt;50231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200285 / 401848 (49.8410%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141042 / 282584 (49.9115%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93632-&gt;50040</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200625 / 400320 (50.1162%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148368 / 296304 (50.0729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40024-&gt;86522</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160124 / 320192 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119029 / 237584 (50.0998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62235-&gt;71509</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248675 / 497880 (49.9468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176574 / 352856 (50.0414%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72392-&gt;55481</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221773 / 443848 (49.9660%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148461 / 297576 (49.8901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82280-&gt;47014</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187963 / 376112 (49.9753%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135593 / 270928 (50.0476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67881-&gt;63213</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253017 / 505704 (50.0326%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167614 / 334424 (50.1202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82746-&gt;91424</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330998 / 661968 (50.0021%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233436 / 466304 (50.0609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67827-&gt;65731</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262594 / 525848 (49.9372%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179683 / 358312 (50.1471%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74557-&gt;73804</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295020 / 590432 (49.9668%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214375 / 427624 (50.1317%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21, 23-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46293-&gt;58646</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185349 / 370344 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137855 / 275944 (49.9576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73837-&gt;87611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294992 / 590696 (49.9397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216148 / 432280 (50.0019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75870-&gt;57917</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231462 / 463336 (49.9555%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160146 / 320256 (50.0056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39084-&gt;63672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156650 / 312672 (50.1004%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106257 / 212384 (50.0306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82935-&gt;69294</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277078 / 554352 (49.9823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177285 / 355088 (49.9271%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50804-&gt;83075</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203001 / 406432 (49.9471%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158722 / 318384 (49.8524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55039-&gt;55927</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219709 / 440312 (49.8985%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140007 / 280120 (49.9811%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68450-&gt;62604</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250112 / 500832 (49.9393%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169363 / 339088 (49.9466%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57652-&gt;41853</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167394 / 334824 (49.9946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119379 / 238728 (50.0063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62579-&gt;47467</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190287 / 379736 (50.1103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113309 / 226776 (49.9652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75615-&gt;59827</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239547 / 478616 (50.0499%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173870 / 348248 (49.9271%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55744-&gt;65067</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223610 / 445952 (50.1422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143880 / 287552 (50.0362%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52605-&gt;65645</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210495 / 420840 (50.0178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146206 / 292456 (49.9925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58904-&gt;73931</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235659 / 471232 (50.0091%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166454 / 332248 (50.0993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64709-&gt;44995</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179856 / 359960 (49.9656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120878 / 242504 (49.8458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76498-&gt;59173</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236787 / 473384 (50.0201%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161561 / 323320 (49.9694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82732-&gt;66497</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265820 / 531976 (49.9684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195504 / 391336 (49.9581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80577-&gt;74501</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299123 / 596008 (50.1877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220156 / 441176 (49.9021%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91734-&gt;88866</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">354940 / 710928 (49.9263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233888 / 467472 (50.0325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71036-&gt;47901</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191262 / 383208 (49.9108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123409 / 246184 (50.1288%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56056-&gt;65969</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224445 / 448448 (50.0493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111163 / 221872 (50.1023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77304-&gt;37241</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148812 / 297928 (49.9490%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133967 / 267832 (50.0190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65056-&gt;86184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260221 / 520448 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196372 / 392880 (49.9827%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41364-&gt;53066</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165850 / 330912 (50.1191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143759 / 286672 (50.1476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90314-&gt;62841</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251022 / 502728 (49.9320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181847 / 363736 (49.9942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68534-&gt;50621</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202792 / 404968 (50.0761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118788 / 237416 (50.0337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86110-&gt;71310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285051 / 570480 (49.9669%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222519 / 444928 (50.0124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66865-&gt;80139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267027 / 534920 (49.9191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140805 / 281512 (50.0174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98223-&gt;48323</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192840 / 386584 (49.8831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131383 / 262376 (50.0743%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59533-&gt;56897</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227945 / 455176 (50.0784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172522 / 344920 (50.0180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65051-&gt;45337</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181190 / 362696 (49.9564%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139258 / 278360 (50.0280%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73594-&gt;63679</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255397 / 509432 (50.1337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183999 / 367928 (50.0095%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68784-&gt;68495</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273616 / 547960 (49.9336%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181645 / 364056 (49.8948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77694-&gt;61972</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247783 / 495776 (49.9788%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204761 / 409440 (50.0100%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65038-&gt;61316</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244986 / 490528 (49.9433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144611 / 288848 (50.0647%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85351-&gt;59547</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238025 / 476376 (49.9658%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160603 / 321224 (49.9972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78451-&gt;90357</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314384 / 627608 (50.0924%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254142 / 507512 (50.0761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25, 27-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63652-&gt;78074</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254765 / 509216 (50.0308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173367 / 346128 (50.0875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44678-&gt;42761</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171234 / 342088 (50.0555%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97162 / 194024 (50.0773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60496-&gt;62651</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242081 / 483968 (50.0200%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139994 / 280088 (49.9821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53909-&gt;69882</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215866 / 431272 (50.0533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158312 / 317240 (49.9029%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54487-&gt;95261</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217905 / 435896 (49.9901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175970 / 353048 (49.8431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51970-&gt;61851</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207500 / 415760 (49.9086%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108140 / 215968 (50.0722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57422-&gt;60232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229944 / 459376 (50.0557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151413 / 303280 (49.9252%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54397-&gt;59297</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217940 / 435176 (50.0809%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150194 / 300088 (50.0500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-10, 12-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64834-&gt;47321</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189445 / 378568 (50.0425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131182 / 261608 (50.1445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54340-&gt;97745</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217180 / 434720 (49.9586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166838 / 333744 (49.9898%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66691-&gt;79453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266446 / 533528 (49.9404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175700 / 351320 (50.0114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47861-&gt;57873</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191689 / 382888 (50.0640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129490 / 258968 (50.0023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71013-&gt;80712</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284364 / 568104 (50.0549%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187382 / 374712 (50.0069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53637-&gt;77603</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214398 / 429096 (49.9650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101295 / 201624 (50.2396%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45075-&gt;60333</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180176 / 360600 (49.9656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124992 / 250232 (49.9504%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52436-&gt;61100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209256 / 419488 (49.8837%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145305 / 290736 (49.9783%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56561-&gt;80884</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226448 / 452488 (50.0451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155650 / 311080 (50.0354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69068-&gt;43701</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174445 / 349608 (49.8973%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130113 / 259768 (50.0882%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80920-&gt;72732</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291014 / 581856 (50.0148%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209720 / 418320 (50.1339%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46583-&gt;57391</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186182 / 372664 (49.9597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121941 / 244376 (49.8989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-2, 4-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54382-&gt;56950</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217616 / 435056 (50.0202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141295 / 283072 (49.9149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-11, 13-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49603-&gt;75461</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198388 / 396824 (49.9940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158003 / 316136 (49.9794%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74994-&gt;46366</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185783 / 370928 (50.0860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125990 / 253008 (49.7968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61754-&gt;39783</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158921 / 318264 (49.9337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92314 / 184200 (50.1162%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76738-&gt;93091</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307190 / 613904 (50.0388%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221046 / 442216 (49.9860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52450-&gt;60757</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209604 / 419600 (49.9533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167652 / 335520 (49.9678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41004-&gt;66232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164239 / 328032 (50.0680%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127784 / 254800 (50.1507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46355-&gt;93464</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185472 / 370840 (50.0140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119904 / 239416 (50.0819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77522-&gt;57466</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229618 / 459728 (49.9465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169095 / 338192 (49.9997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54984-&gt;60474</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219906 / 439872 (49.9932%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147278 / 293824 (50.1246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75982-&gt;46809</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187727 / 374472 (50.1311%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85964 / 172248 (49.9071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68449-&gt;74620</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273280 / 547592 (49.9058%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196375 / 394208 (49.8151%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50717-&gt;74965</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202570 / 405736 (49.9266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148785 / 296696 (50.1473%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82454-&gt;39597</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158612 / 316776 (50.0707%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112583 / 225176 (49.9978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54815-&gt;56598</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218613 / 438520 (49.8525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168100 / 336560 (49.9465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69712-&gt;60897</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243423 / 487176 (49.9661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144523 / 289888 (49.8548%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77053-&gt;45799</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182963 / 366392 (49.9364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122163 / 244312 (50.0029%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75370-&gt;53525</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213998 / 428200 (49.9762%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148247 / 297880 (49.7674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89720-&gt;56636</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226266 / 453088 (49.9386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157002 / 313392 (50.0976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85248-&gt;57262</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229704 / 458096 (50.1432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149886 / 300224 (49.9247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74831-&gt;56055</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224225 / 448440 (50.0011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176266 / 352168 (50.0517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73176-&gt;81968</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293040 / 585408 (50.0574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213883 / 427952 (49.9783%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97956-&gt;70048</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280053 / 560384 (49.9752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212809 / 425248 (50.0435%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66489-&gt;99972</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266416 / 531912 (50.0865%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228609 / 456680 (50.0589%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63952-&gt;65808</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255315 / 511616 (49.9036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161425 / 322816 (50.0053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60363-&gt;61869</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241850 / 482904 (50.0824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129350 / 259224 (49.8989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72802-&gt;74618</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291394 / 582416 (50.0319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205370 / 410128 (50.0746%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60020-&gt;49136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196233 / 393088 (49.9209%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130005 / 260080 (49.9865%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76768-&gt;74044</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295929 / 592352 (49.9583%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203779 / 407168 (50.0479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71379-&gt;78526</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285539 / 571032 (50.0040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213294 / 426392 (50.0230%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97127-&gt;86140</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344376 / 689120 (49.9733%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238816 / 477712 (49.9916%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63916-&gt;65663</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255479 / 511328 (49.9638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152371 / 303736 (50.1656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50126-&gt;80609</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200204 / 401008 (49.9252%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126671 / 253536 (49.9617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46803-&gt;54432</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187075 / 374424 (49.9634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119462 / 239256 (49.9306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89975-&gt;37681</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150529 / 301448 (49.9353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135873 / 272616 (49.8404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69839-&gt;74786</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279456 / 558712 (50.0179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175823 / 352104 (49.9350%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77677-&gt;68338</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273888 / 546704 (50.0980%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209028 / 417928 (50.0153%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81809-&gt;74204</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297175 / 593632 (50.0605%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197051 / 393824 (50.0353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74113-&gt;79322</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296450 / 592904 (49.9997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196527 / 393920 (49.8901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47906-&gt;81708</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191616 / 383248 (49.9979%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134397 / 268480 (50.0585%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57728-&gt;59086</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230394 / 461824 (49.8878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133404 / 267344 (49.8998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63189-&gt;73084</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253237 / 505512 (50.0952%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206737 / 413688 (49.9741%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53840-&gt;71747</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214952 / 430720 (49.9053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160654 / 320976 (50.0517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60023-&gt;64929</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240084 / 480184 (49.9983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174424 / 348520 (50.0471%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60786-&gt;65281</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243367 / 486288 (50.0459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184792 / 370552 (49.8694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64188-&gt;70978</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256638 / 513504 (49.9778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195606 / 390448 (50.0978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78249-&gt;83346</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313001 / 625992 (50.0008%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189837 / 379160 (50.0678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51247-&gt;41601</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166332 / 332808 (49.9784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99140 / 198744 (49.8833%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45095-&gt;64195</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180941 / 360760 (50.1555%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105807 / 212200 (49.8619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43385-&gt;77856</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173542 / 347080 (50.0006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123647 / 247272 (50.0044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86391-&gt;78037</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312158 / 624296 (50.0016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239494 / 479752 (49.9204%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-6, 8-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62989-&gt;38939</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156128 / 311512 (50.1194%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128462 / 257048 (49.9759%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53652-&gt;38069</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151642 / 304552 (49.7918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131947 / 263528 (50.0694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92642-&gt;89574</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">357959 / 716592 (49.9530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265167 / 531056 (49.9320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52726-&gt;73852</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210741 / 421808 (49.9614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147055 / 293296 (50.1388%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77514-&gt;74799</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299225 / 598392 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205664 / 410760 (50.0691%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85566-&gt;60110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240378 / 480880 (49.9871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171203 / 342544 (49.9799%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-3, 5-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58282-&gt;68359</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233064 / 466256 (49.9863%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149516 / 298936 (50.0161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68228-&gt;39221</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156404 / 313768 (49.8470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117090 / 234632 (49.9037%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87625-&gt;93396</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">350926 / 701000 (50.0608%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228378 / 456888 (49.9856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71304-&gt;83625</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285439 / 570432 (50.0391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209265 / 418960 (49.9487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52617-&gt;57625</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211017 / 420936 (50.1304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145501 / 290920 (50.0141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60336-&gt;64981</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241409 / 482688 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161644 / 323536 (49.9617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76609-&gt;52777</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211437 / 422216 (50.0779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149037 / 297656 (50.0702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76268-&gt;66764</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267145 / 534112 (50.0167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168749 / 337088 (50.0608%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91513-&gt;48786</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195286 / 390288 (50.0364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131809 / 263168 (50.0855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87021-&gt;53712</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214505 / 429696 (49.9202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179573 / 359136 (50.0014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90152-&gt;72442</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289812 / 579536 (50.0076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199388 / 398256 (50.0653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44771-&gt;74102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179278 / 358168 (50.0542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86568 / 172984 (50.0439%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92871-&gt;57864</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231397 / 462912 (49.9873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175774 / 351184 (50.0518%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57338-&gt;75172</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230070 / 458704 (50.1565%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197125 / 394784 (49.9324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51803-&gt;66091</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207747 / 414424 (50.1291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135862 / 272632 (49.8335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59639-&gt;35917</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143884 / 287336 (50.0752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101873 / 203496 (50.0614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85432-&gt;45804</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183111 / 366432 (49.9713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138510 / 276736 (50.0513%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43967-&gt;63680</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175595 / 351736 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116500 / 232936 (50.0137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39093-&gt;50421</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156638 / 312744 (50.0851%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108023 / 216616 (49.8684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75912-&gt;89515</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303317 / 607296 (49.9455%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227616 / 453328 (50.2100%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59253-&gt;55400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221504 / 443200 (49.9783%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121651 / 242992 (50.0638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94986-&gt;79058</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316081 / 632464 (49.9761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266209 / 531104 (50.1237%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66731-&gt;76509</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267061 / 533848 (50.0257%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191381 / 383192 (49.9439%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41201-&gt;48418</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164630 / 329608 (49.9472%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99317 / 199208 (49.8559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67995-&gt;52366</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209613 / 418928 (50.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130945 / 262000 (49.9790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78156-&gt;56532</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226235 / 452256 (50.0237%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148776 / 297552 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74490-&gt;77347</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297868 / 595920 (49.9846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185668 / 372168 (49.8882%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89606-&gt;50813</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202852 / 406504 (49.9016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158969 / 319352 (49.7786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53003-&gt;58423</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212084 / 424024 (50.0170%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162274 / 325160 (49.9059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81376-&gt;58718</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235371 / 469744 (50.1062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168982 / 338160 (49.9710%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80339-&gt;57184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228847 / 457472 (50.0243%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159172 / 317936 (50.0642%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74712-&gt;74138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296378 / 593104 (49.9707%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195220 / 390288 (50.0195%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86520-&gt;51837</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206939 / 414696 (49.9014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144057 / 288680 (49.9020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54597-&gt;84577</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218686 / 436776 (50.0682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164105 / 327336 (50.1335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70752-&gt;54210</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216876 / 433680 (50.0083%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158670 / 317472 (49.9792%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51325-&gt;81630</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205144 / 410600 (49.9620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157490 / 315000 (49.9968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42885-&gt;59687</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171767 / 343080 (50.0662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110752 / 222136 (49.8577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46115-&gt;76344</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184590 / 368920 (50.0352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132651 / 265544 (49.9544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73989-&gt;60274</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240237 / 482192 (49.8219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166879 / 334080 (49.9518%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68098-&gt;84834</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272598 / 544784 (50.0378%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170948 / 342304 (49.9404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69482-&gt;84969</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277406 / 555856 (49.9061%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168191 / 335568 (50.1213%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53779-&gt;62380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214881 / 430232 (49.9454%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164831 / 330064 (49.9391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60462-&gt;65299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241255 / 483696 (49.8774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161122 / 322944 (49.8916%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72302-&gt;41990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167533 / 335920 (49.8729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118768 / 238720 (49.7520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50515-&gt;59286</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202684 / 404120 (50.1544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124814 / 249832 (49.9592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74657-&gt;85483</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298463 / 597256 (49.9724%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211520 / 422232 (50.0957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88702-&gt;70731</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282855 / 565848 (49.9878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222694 / 445768 (49.9574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78250-&gt;52294</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209245 / 418352 (50.0165%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152625 / 305104 (50.0239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65427-&gt;49095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196400 / 392760 (50.0051%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128926 / 258280 (49.9171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46200-&gt;68920</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185495 / 369600 (50.1880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135346 / 269632 (50.1966%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44599-&gt;70977</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178787 / 356792 (50.1096%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135480 / 270616 (50.0636%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100062-&gt;69441</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276969 / 555528 (49.8569%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225695 / 451656 (49.9706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69705-&gt;80672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279042 / 557640 (50.0398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183594 / 367976 (49.8929%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40037-&gt;59311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159723 / 320296 (49.8673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112659 / 225496 (49.9605%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54958-&gt;44955</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179487 / 359640 (49.9074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129986 / 259832 (50.0269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52749-&gt;57478</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210728 / 421992 (49.9365%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142030 / 284408 (49.9388%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61985-&gt;86424</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247231 / 495880 (49.8570%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178264 / 356808 (49.9608%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47815-&gt;76093</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191579 / 382520 (50.0834%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156364 / 312184 (50.0871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67584-&gt;83284</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270450 / 540672 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179132 / 358368 (49.9855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94656-&gt;61244</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245326 / 489952 (50.0714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199264 / 397936 (50.0744%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44870-&gt;71325</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179985 / 358960 (50.1407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149804 / 300144 (49.9107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68209-&gt;53769</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214744 / 430152 (49.9228%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136626 / 273736 (49.9116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69471-&gt;72601</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277356 / 555768 (49.9050%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179783 / 359864 (49.9586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59847-&gt;46889</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187621 / 375112 (50.0173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151329 / 301896 (50.1262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78828-&gt;78223</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312098 / 625784 (49.8731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221871 / 443920 (49.9800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75953-&gt;71368</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284977 / 570944 (49.9133%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198087 / 395872 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65075-&gt;63870</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255639 / 510960 (50.0311%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170656 / 341376 (49.9906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82290-&gt;77860</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311367 / 622880 (49.9883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210792 / 421328 (50.0304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62755-&gt;61939</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247436 / 495512 (49.9354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161869 / 323896 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76363-&gt;67553</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270399 / 540424 (50.0346%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163372 / 326808 (49.9902%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66016-&gt;73289</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263897 / 528128 (49.9684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169103 / 338152 (50.0080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88692-&gt;76409</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305668 / 611272 (50.0052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235475 / 470904 (50.0049%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51426-&gt;69138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205797 / 411408 (50.0226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145761 / 291216 (50.0525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
</tbody>
</table>

