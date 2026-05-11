# RotorCipher - Avalanche effect report

## Method

- Tentativas (`trials`): `100` amostras pseudoaleatórias de password.
- Tamanho da password: `64` bytes (`512` bits).
- Perturbação: um único bit da password `A` é invertido antes do Argon2id para criar a password `B`.
- Seleção do bit: `(trial * 73 + 19) mod 512` com numeração MSB-first.
- Gerador de password: SHAKE256 com domínio `ROTORCIPHER-AVALANCHE-PASSWORD-V2`, seed aleatória do relatório e número da tentativa.
- Seed aleatória das passwords: `009b99280514d1642bea063879c74d7393514216d002380b519c7411ab8a57e3`.
- Salt aleatório do relatório: `feb09200944bc93ccad50afd26b5d9fb`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Nonce aleatório do relatório: `cf1545429b81467a67085de43bfff0d1`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Saída fixa comparada depois do SHAKE256 final: `1024` bytes (`8192` bits).
- Timestamp usado no nome do arquivo: `1778101180153`.
- Arquivo gerado: `tests/reports/avalanche_effect_1778101180153.md`.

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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257.2300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12.1094</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Seed diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.2402</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2.3651</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44.5312</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56.6406</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Rotor data diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9964</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.0293</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9386</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0601</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff bits</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4095.0900</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40.5006</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4011.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4197.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9889</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.4944</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48.9624</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51.2329</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9922</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8198-50.2198</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.64-&gt;24.70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64746.44-&gt;65915.24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9999</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8091-50.1648</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.31-&gt;24.69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64776.75-&gt;66240.25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.07</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.04</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.06</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9973</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8092-50.2083</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25.18-&gt;23.70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66762.52-&gt;63544.40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.84</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9991</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7999-50.2134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.00-&gt;23.96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64481.90-&gt;63708.66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.43</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0005</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8129-50.2703</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.43-&gt;23.66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64765.87-&gt;63000.66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.67</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4032-4095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096-4159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160-4223</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1193860 (49.9762%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4088 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376413-&gt;298607</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240 (46.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1053890 (50.0426%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4081 (49.8169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263248-&gt;348282</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1111469 (49.9857%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4147 (50.6226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310558-&gt;318577</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1002934 (50.0069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4174 (50.9521%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292742-&gt;293941</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1010196 (49.9915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353044-&gt;276667</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1157141 (49.9560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4123 (50.3296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">363933-&gt;296866</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">457</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1141592 (50.0040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4055 (49.4995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292096-&gt;351511</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1179193 (50.0021%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4025 (49.1333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;101</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311403-&gt;295505</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1163968 (49.9942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4011 (48.9624%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">367507-&gt;301215</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1168872 (50.0255%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320615-&gt;380662</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">981757 (50.0355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4075 (49.7437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296277-&gt;269376</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1265731 (50.0349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4119 (50.2808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340816-&gt;329265</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1095935 (49.9959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4082 (49.8291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">345478-&gt;274006</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269 (52.5391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">955579 (50.0054%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4073 (49.7192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351625-&gt;238869</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1080049 (49.9754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4018 (49.0479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316801-&gt;281080</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1113601 (50.0283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4142 (50.5615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327197-&gt;317879</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1234437 (50.0114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4142 (50.5615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">364761-&gt;335533</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1269619 (49.9826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4118 (50.2686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337642-&gt;361653</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1194699 (50.0229%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4067 (49.6460%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336519-&gt;369810</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1023197 (49.9386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4197 (51.2329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269081-&gt;319399</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1256971 (50.0023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4112 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">356633-&gt;332626</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1114184 (49.9912%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4109 (50.1587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307958-&gt;333377</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1100139 (49.9438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4035 (49.2554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">369517-&gt;312394</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1228984 (49.9688%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4161 (50.7935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311000-&gt;344579</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1087037 (49.9901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4166 (50.8545%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307728-&gt;323567</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">998450 (50.0304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4086 (49.8779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294637-&gt;294696</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1115200 (49.9606%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4079 (49.7925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324712-&gt;319605</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">988530 (50.0165%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4100 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324427-&gt;303588</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285 (55.6641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1087659 (49.9627%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283329-&gt;319899</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1211561 (49.9807%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4057 (49.5239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359477-&gt;347705</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1142939 (49.9435%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4081 (49.8169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319579-&gt;325889</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">939709 (50.0020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4052 (49.4629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308362-&gt;259030</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1091989 (49.9775%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4047 (49.4019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326230-&gt;318427</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">987447 (49.9765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4119 (50.2808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313557-&gt;275435</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1374765 (49.9805%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4050 (49.4385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">404315-&gt;343825</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272 (53.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1164086 (49.9510%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4050 (49.4385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361734-&gt;364570</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1066220 (50.0056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4103 (50.0854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308604-&gt;279696</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228 (44.5312%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1073644 (49.9819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4036 (49.2676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">367838-&gt;284348</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1126813 (49.9697%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4046 (49.3896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304581-&gt;326386</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290 (56.6406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1283797 (50.0081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4148 (50.6348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336266-&gt;341999</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276 (53.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1206834 (50.0095%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4081 (49.8169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314069-&gt;333187</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238 (46.4844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1333322 (50.0076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4078 (49.7803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379913-&gt;350045</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1130801 (49.9631%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4136 (50.4883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310819-&gt;311695</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1105433 (49.9796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4052 (49.4629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146-&gt;99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">362052-&gt;279043</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1265235 (50.0041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4113 (50.2075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">357491-&gt;339619</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">979420 (49.9596%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4066 (49.6338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292449-&gt;303494</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269 (52.5391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1288295 (49.9483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335784-&gt;364032</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1018282 (49.9752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269222-&gt;296495</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">451</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1081877 (50.0219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4062 (49.5850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329618-&gt;307011</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1106294 (50.0222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4052 (49.4629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297001-&gt;318122</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1104056 (49.9931%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4193 (51.1841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;103</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355329-&gt;278959</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1146467 (50.0296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4163 (50.8179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289200-&gt;311283</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1077528 (50.0598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4074 (49.7314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310613-&gt;274609</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1138478 (50.0261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4122 (50.3174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285505-&gt;347000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1028873 (50.0246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4048 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288398-&gt;326095</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1198490 (49.9857%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4153 (50.6958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300613-&gt;328365</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">976839 (50.0247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4067 (49.6460%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305624-&gt;318990</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276 (53.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">928112 (50.0339%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4071 (49.6948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320537-&gt;285977</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1255821 (49.9490%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4122 (50.3174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">360730-&gt;347802</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232 (45.3125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">928249 (50.0061%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4114 (50.2197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320066-&gt;257957</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283 (55.2734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1155802 (50.0217%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4146 (50.6104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294860-&gt;341731</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1069171 (50.0132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4112 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313200-&gt;289754</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1326670 (49.9790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4114 (50.2197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374531-&gt;371339</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280 (54.6875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1238722 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4089 (49.9146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377840-&gt;355680</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1087648 (50.0503%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4014 (48.9990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305562-&gt;302955</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1236028 (49.9754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341663-&gt;344562</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1108119 (49.9855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299225-&gt;357899</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1282861 (49.9735%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4049 (49.4263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375223-&gt;325797</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1167922 (49.9633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">358048-&gt;346563</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">950000 (50.0453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4104 (50.0977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271113-&gt;287907</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1222156 (50.0025%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4162 (50.8057%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">352972-&gt;341609</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240 (46.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1163680 (49.9873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4123 (50.3296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336947-&gt;339835</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1168634 (50.0095%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301625-&gt;373779</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1242476 (50.0031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4121 (50.3052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334081-&gt;334543</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239 (46.6797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1093349 (50.0246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4057 (49.5239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284878-&gt;364221</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240 (46.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1086045 (49.9894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4153 (50.6958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309916-&gt;314903</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">447</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1097645 (50.0601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4116 (50.2441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320291-&gt;314283</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1257573 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4076 (49.7559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">345443-&gt;322130</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1330558 (49.9636%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4152 (50.6836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340722-&gt;367616</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1078665 (49.9791%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4098 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269779-&gt;371377</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1321340 (50.0168%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4161 (50.7935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339430-&gt;369079</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1130232 (49.9795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4058 (49.5361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295553-&gt;317057</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1051343 (50.0375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4084 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286705-&gt;325112</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1235360 (50.0501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4044 (49.3652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332347-&gt;330538</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1159387 (49.9613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4130 (50.4150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337886-&gt;319662</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274 (53.5156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1234865 (50.0445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4058 (49.5361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331572-&gt;325462</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1237885 (49.9719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4123 (50.3296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">370237-&gt;317830</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1093095 (50.0157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344394-&gt;277957</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1288876 (50.0130%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4063 (49.5972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">356484-&gt;366836</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1112211 (50.0428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4121 (50.3052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279470-&gt;336237</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1232197 (50.0200%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351637-&gt;334568</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1213851 (50.0400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4122 (50.3174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351446-&gt;321708</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276 (53.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1218981 (49.9427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344072-&gt;346004</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1161000 (49.9712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346445-&gt;316086</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240 (46.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1176817 (49.9863%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4104 (50.0977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">348085-&gt;337812</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1088582 (49.9792%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4088 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312547-&gt;304306</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">961362 (49.9625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4032 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275709-&gt;305578</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1089473 (49.9956%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4094 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314570-&gt;281363</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1151598 (49.9623%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4158 (50.7568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322964-&gt;359827</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1080076 (49.9650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4089 (49.9146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;144</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290603-&gt;389292</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56144-&gt;49098</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196784 / 392784 (50.0998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146809 / 293296 (50.0549%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86690-&gt;79074</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315555 / 632592 (49.8829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230002 / 458752 (50.1365%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82464-&gt;46851</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187297 / 374808 (49.9715%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134284 / 267880 (50.1284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86580-&gt;73841</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294780 / 590728 (49.9011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208963 / 417608 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64535-&gt;49743</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199444 / 397944 (50.1186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125182 / 250312 (50.0104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52389-&gt;60873</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209486 / 419112 (49.9833%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131917 / 264520 (49.8703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41624-&gt;73169</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166401 / 332992 (49.9715%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110445 / 220688 (50.0458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51053-&gt;58619</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204503 / 408424 (50.0712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139276 / 278888 (49.9398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68623-&gt;74482</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275139 / 548984 (50.1179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193295 / 385176 (50.1836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49559-&gt;81139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198361 / 396472 (50.0315%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146389 / 292648 (50.0222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75278-&gt;77983</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300964 / 602224 (49.9754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212474 / 425424 (49.9441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46565-&gt;72864</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186826 / 372520 (50.1519%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150206 / 299688 (50.1208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74042-&gt;56936</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227599 / 455488 (49.9682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137529 / 275216 (49.9713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52253-&gt;63879</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208952 / 418024 (49.9856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118017 / 236456 (49.9108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62420-&gt;46915</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187128 / 375320 (49.8583%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99737 / 199784 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71422-&gt;56109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225192 / 448872 (50.1684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165335 / 332016 (49.7973%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45283-&gt;75773</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180861 / 362264 (49.9252%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146639 / 292920 (50.0611%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47971-&gt;40790</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162882 / 326320 (49.9148%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95211 / 190400 (50.0058%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53895-&gt;66647</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215529 / 431160 (49.9882%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178677 / 357848 (49.9310%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74171-&gt;54622</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218470 / 436976 (49.9959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136709 / 273712 (49.9463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70554-&gt;37253</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148994 / 298024 (49.9940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122668 / 245592 (49.9479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52689-&gt;76764</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210506 / 421512 (49.9407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136902 / 273320 (50.0885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72253-&gt;46198</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184624 / 369584 (49.9545%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158703 / 317088 (50.0501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-6, 8-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75808-&gt;63672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254525 / 509376 (49.9680%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152386 / 304512 (50.0427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">2-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81740-&gt;52780</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211547 / 422240 (50.1011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125157 / 250384 (49.9860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73410-&gt;70269</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281278 / 562152 (50.0359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178490 / 357424 (49.9379%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64847-&gt;72173</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259147 / 518776 (49.9535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149479 / 299000 (49.9930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48949-&gt;39562</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157985 / 316496 (49.9169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95335 / 191136 (49.8781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79385-&gt;40706</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162846 / 325648 (50.0068%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116001 / 232688 (49.8526%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97342-&gt;74156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295885 / 593248 (49.8754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232182 / 465040 (49.9273%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-8, 10-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40071-&gt;79756</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160666 / 320568 (50.1192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137681 / 275560 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55953-&gt;55030</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219913 / 440240 (49.9530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132393 / 265280 (49.9069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66753-&gt;74813</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267176 / 534024 (50.0307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169812 / 339496 (50.0189%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60553-&gt;78944</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241922 / 484424 (49.9401%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194984 / 389592 (50.0483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68766-&gt;62968</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251915 / 503744 (50.0085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146704 / 293088 (50.0546%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65446-&gt;63754</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254557 / 510032 (49.9100%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176917 / 353936 (49.9856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52146-&gt;44881</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179886 / 359048 (50.1008%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108410 / 216904 (49.9806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64123-&gt;64690</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256441 / 512984 (49.9901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157914 / 315520 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71552-&gt;63892</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255590 / 511136 (50.0043%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175478 / 350528 (50.0611%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58136-&gt;58288</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232719 / 465088 (50.0376%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128076 / 256800 (49.8738%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80355-&gt;42588</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170091 / 340704 (49.9234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106282 / 213408 (49.8023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88312-&gt;68672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274313 / 549376 (49.9317%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197788 / 395520 (50.0071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71829-&gt;67828</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271218 / 542624 (49.9827%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177988 / 355680 (50.0416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68246-&gt;53173</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212775 / 425384 (50.0195%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136663 / 273496 (49.9689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58765-&gt;68954</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235571 / 470120 (50.1087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173926 / 347736 (50.0167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46559-&gt;86760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186420 / 372472 (50.0494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136910 / 273464 (50.0651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66341-&gt;82716</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265873 / 530728 (50.0959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168051 / 336440 (49.9498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72070-&gt;104087</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287896 / 576560 (49.9334%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229544 / 459312 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68437-&gt;59828</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239542 / 478624 (50.0481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146668 / 293264 (50.0123%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67208-&gt;47271</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189141 / 378168 (50.0151%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131086 / 262280 (49.9794%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68652-&gt;59900</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239748 / 479200 (50.0309%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183735 / 367696 (49.9693%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53031-&gt;58413</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212367 / 424248 (50.0573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148295 / 296648 (49.9902%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74705-&gt;37491</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150331 / 299928 (50.1224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114587 / 229480 (49.9333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35460-&gt;54189</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142080 / 283680 (50.0846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114954 / 229888 (50.0043%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64429-&gt;59383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237231 / 475064 (49.9366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176337 / 353256 (49.9176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61977-&gt;48688</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194684 / 389504 (49.9825%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109073 / 218160 (49.9968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66729-&gt;72990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267415 / 533832 (50.0935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203848 / 407464 (50.0285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66386-&gt;73178</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265838 / 531088 (50.0554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173258 / 345888 (50.0908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72857-&gt;67160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268436 / 537280 (49.9620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164160 / 328448 (49.9805%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72867-&gt;67249</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269358 / 537992 (50.0673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206235 / 412888 (49.9494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60174-&gt;42247</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169351 / 337976 (50.1074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122741 / 246072 (49.8801%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54939-&gt;44293</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177427 / 354344 (50.0720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146644 / 292952 (50.0573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78722-&gt;73445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293387 / 587560 (49.9331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209283 / 417992 (50.0687%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72723-&gt;53203</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212455 / 425624 (49.9161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168360 / 336520 (50.0297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78920-&gt;60818</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243315 / 486544 (50.0088%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169248 / 338944 (49.9339%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71667-&gt;44693</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179179 / 357544 (50.1138%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116394 / 232792 (49.9991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78907-&gt;49205</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196895 / 393640 (50.0191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105047 / 210808 (49.8307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69505-&gt;48256</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192917 / 386048 (49.9723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126732 / 253712 (49.9511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64580-&gt;54134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216379 / 433072 (49.9637%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122621 / 244240 (50.2051%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66966-&gt;42581</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170209 / 340648 (49.9662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116298 / 232648 (49.9888%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83817-&gt;56688</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226356 / 453504 (49.9127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148219 / 295664 (50.1309%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61677-&gt;66590</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246589 / 493416 (49.9759%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155115 / 310712 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57691-&gt;51184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204550 / 409472 (49.9546%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157405 / 315024 (49.9660%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56404-&gt;62426</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225368 / 451232 (49.9450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162480 / 325024 (49.9902%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57212-&gt;44192</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177186 / 353536 (50.1182%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116751 / 233056 (50.0957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37291-&gt;76927</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149175 / 298328 (50.0037%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125255 / 251096 (49.8833%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77270-&gt;57302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229553 / 458416 (50.0753%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174782 / 349376 (50.0269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62272-&gt;59677</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238809 / 477416 (50.0212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176657 / 353352 (49.9946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17, 19-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74469-&gt;73130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293026 / 585040 (50.0865%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211652 / 422864 (50.0520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75895-&gt;50843</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203038 / 406744 (49.9179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156967 / 314744 (49.8713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43323-&gt;70317</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173482 / 346584 (50.0548%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136598 / 272168 (50.1889%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68668-&gt;49837</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199389 / 398696 (50.0103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111476 / 222744 (50.0467%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96446-&gt;87526</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349886 / 700208 (49.9689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253040 / 505600 (50.0475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96123-&gt;83030</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332457 / 664240 (50.0507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240790 / 482104 (49.9457%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60201-&gt;44823</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179223 / 358584 (49.9808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148031 / 295944 (50.0199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95118-&gt;99248</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380191 / 760944 (49.9631%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267156 / 534032 (50.0262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57413-&gt;51209</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204849 / 409672 (50.0032%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135443 / 270104 (50.1448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-3, 5-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66945-&gt;53022</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211827 / 424176 (49.9385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110916 / 222288 (49.8974%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52401-&gt;75237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209401 / 419208 (49.9516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143535 / 286600 (50.0820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65765-&gt;82937</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263351 / 526120 (50.0553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143090 / 286744 (49.9017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83425-&gt;45444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182232 / 363552 (50.1254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143674 / 287648 (49.9479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58171-&gt;94939</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232168 / 465368 (49.8891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189198 / 378616 (49.9709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61925-&gt;77229</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248064 / 495400 (50.0735%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166375 / 332680 (50.0105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59813-&gt;75858</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239688 / 478504 (50.0911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176091 / 352600 (49.9407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73185-&gt;76340</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292547 / 585480 (49.9670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178977 / 358240 (49.9601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42860-&gt;54919</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170822 / 342880 (49.8198%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129942 / 259544 (50.0655%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50221-&gt;86527</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200688 / 401768 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130038 / 260488 (49.9209%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60543-&gt;49325</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197036 / 394600 (49.9331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106830 / 213800 (49.9673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70699-&gt;68950</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275942 / 551600 (50.0257%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166175 / 332248 (50.0153%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44758-&gt;59678</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178709 / 358064 (49.9098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149195 / 298208 (50.0305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88266-&gt;62827</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250868 / 502616 (49.9125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183532 / 368040 (49.8674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59258-&gt;77656</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236746 / 474064 (49.9397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193620 / 387984 (49.9041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68175-&gt;60928</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244103 / 487424 (50.0802%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159926 / 320560 (49.8896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72299-&gt;71041</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284239 / 568328 (50.0132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173343 / 346440 (50.0355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68635-&gt;60174</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241015 / 481392 (50.0663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186914 / 372720 (50.1486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73965-&gt;58458</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233504 / 467664 (49.9299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162534 / 325696 (49.9036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72503-&gt;75610</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290711 / 580024 (50.1205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179206 / 358056 (50.0497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58143-&gt;47408</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189729 / 379264 (50.0256%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118925 / 238064 (49.9551%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42597-&gt;94272</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170211 / 340776 (49.9481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130021 / 260616 (49.8899%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60750-&gt;57629</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230029 / 461032 (49.8944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126627 / 252552 (50.1390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80208-&gt;60529</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242098 / 484232 (49.9963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183983 / 368968 (49.8642%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83126-&gt;51947</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207377 / 415576 (49.9011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153062 / 305512 (50.1002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99778-&gt;61204</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244167 / 489632 (49.8675%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188295 / 376016 (50.0763%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42391-&gt;79441</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169636 / 339128 (50.0212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127952 / 255224 (50.1332%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64014-&gt;59273</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236861 / 474184 (49.9513%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157018 / 313496 (50.0861%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54121-&gt;55496</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216769 / 432968 (50.0658%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137160 / 274560 (49.9563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80896-&gt;99026</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323166 / 647168 (49.9354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261252 / 522224 (50.0268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63719-&gt;65289</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254661 / 509752 (49.9578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194128 / 388808 (49.9290%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71104-&gt;67542</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270017 / 540336 (49.9721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195275 / 390864 (49.9598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41160-&gt;57226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164371 / 329280 (49.9183%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104055 / 207456 (50.1576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60357-&gt;83540</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240995 / 482856 (49.9103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160827 / 321528 (50.0196%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57818-&gt;40760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163157 / 326080 (50.0359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122288 / 243808 (50.1575%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76631-&gt;64370</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257427 / 514960 (49.9897%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163659 / 327456 (49.9789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45686-&gt;74257</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182590 / 365488 (49.9579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127183 / 253888 (50.0941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67236-&gt;60640</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242868 / 485120 (50.0635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169415 / 338512 (50.0470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45934-&gt;42163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168434 / 337304 (49.9354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86364 / 173592 (49.7511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40409-&gt;51305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161840 / 323272 (50.0631%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131684 / 262984 (50.0730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63907-&gt;87184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255888 / 511256 (50.0509%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187593 / 375448 (49.9651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53292-&gt;64354</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213363 / 426336 (50.0457%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140874 / 282176 (49.9242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91095-&gt;49690</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198925 / 397520 (50.0415%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160505 / 321216 (49.9679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68820-&gt;71143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274931 / 550560 (49.9366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179790 / 360216 (49.9117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49009-&gt;87271</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195519 / 392072 (49.8681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127263 / 255176 (49.8726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72004-&gt;53051</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212137 / 424408 (49.9842%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154644 / 310136 (49.8633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68086-&gt;49091</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196588 / 392728 (50.0570%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168911 / 337768 (50.0080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66793-&gt;59049</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236025 / 472392 (49.9638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188038 / 375736 (50.0452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51586-&gt;81017</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206399 / 412688 (50.0133%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162744 / 325552 (49.9902%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84170-&gt;38079</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152177 / 304632 (49.9544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114795 / 229784 (49.9578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45393-&gt;61429</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181792 / 363144 (50.0606%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141436 / 282568 (50.0538%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60107-&gt;71177</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241148 / 480856 (50.1497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178320 / 355912 (50.1023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83171-&gt;51886</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207014 / 415088 (49.8723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172118 / 345072 (49.8789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47657-&gt;59198</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190725 / 381256 (50.0254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138648 / 278496 (49.7846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81888-&gt;70677</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282508 / 565416 (49.9646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220724 / 441928 (49.9457%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47694-&gt;66611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190732 / 381552 (49.9885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110690 / 222144 (49.8280%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57005-&gt;58476</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227775 / 456040 (49.9463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158297 / 316552 (50.0066%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49085-&gt;64937</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195919 / 392680 (49.8928%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144753 / 289608 (49.9824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79495-&gt;59631</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238502 / 477048 (49.9954%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178955 / 358536 (49.9127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64446-&gt;60032</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240161 / 480256 (50.0069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185981 / 371984 (49.9970%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51926-&gt;96624</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207563 / 415408 (49.9661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170406 / 341472 (49.9034%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88814-&gt;61893</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247541 / 495144 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180136 / 359272 (50.1392%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74796-&gt;69525</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277794 / 556200 (49.9450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184921 / 369608 (50.0317%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89414-&gt;60720</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242046 / 485760 (49.8283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185611 / 371600 (49.9491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23, 25-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62553-&gt;79261</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250076 / 500424 (49.9728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195276 / 391304 (49.9039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47559-&gt;60441</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190477 / 380472 (50.0633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126906 / 253688 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67413-&gt;62586</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250152 / 500688 (49.9617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145557 / 291096 (50.0031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52640-&gt;62881</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210188 / 421120 (49.9117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150689 / 300768 (50.1014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84041-&gt;48831</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195194 / 390648 (49.9667%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146778 / 293480 (50.0129%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48528-&gt;48860</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193437 / 388224 (49.8261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121068 / 242464 (49.9324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57729-&gt;81509</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230864 / 461832 (49.9887%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175611 / 350616 (50.0864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55920-&gt;46258</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185200 / 370064 (50.0454%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128127 / 255664 (50.1154%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62144-&gt;33572</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135014 / 268576 (50.2703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99282 / 198240 (50.0817%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61264-&gt;78296</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244439 / 490112 (49.8741%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173259 / 347152 (49.9087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72186-&gt;53156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212860 / 425248 (50.0555%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145302 / 291696 (49.8128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82446-&gt;73032</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292068 / 584256 (49.9897%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222485 / 444848 (50.0137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69311-&gt;44645</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178420 / 357160 (49.9552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128588 / 257144 (50.0062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41023-&gt;69298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164202 / 328184 (50.0335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127920 / 255768 (50.0141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80974-&gt;90560</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323039 / 647792 (49.8677%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233936 / 467136 (50.0788%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66936-&gt;55959</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224102 / 447672 (50.0594%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135815 / 271720 (49.9834%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80368-&gt;43006</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171972 / 344048 (49.9849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113153 / 225984 (50.0712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45319-&gt;27079</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108372 / 216632 (50.0259%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86170 / 172344 (49.9988%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39960-&gt;58831</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159962 / 319680 (50.0382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122845 / 245280 (50.0836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85933-&gt;83701</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334918 / 669608 (50.0170%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240088 / 479080 (50.1144%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83037-&gt;69135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276159 / 553080 (49.9311%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193105 / 385608 (50.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80299-&gt;74516</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297753 / 596128 (49.9478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193252 / 385776 (50.0944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80363-&gt;67730</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270946 / 541840 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177010 / 353616 (50.0571%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74683-&gt;48743</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194989 / 389944 (50.0044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135594 / 270968 (50.0406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51844-&gt;89808</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207465 / 414752 (50.0215%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165843 / 330624 (50.1606%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70958-&gt;95274</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284039 / 567664 (50.0365%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212392 / 425184 (49.9530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87599-&gt;59643</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238170 / 477144 (49.9157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196512 / 392984 (50.0051%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88884-&gt;46413</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184909 / 371304 (49.7999%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143801 / 287816 (49.9628%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62449-&gt;73432</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249503 / 499592 (49.9414%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177762 / 356488 (49.8648%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64238-&gt;69542</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256470 / 513904 (49.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186325 / 372000 (50.0874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69505-&gt;55337</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221317 / 442696 (49.9930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161655 / 323496 (49.9713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-14, 16-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74372-&gt;55831</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223600 / 446648 (50.0618%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139802 / 278952 (50.1169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53249-&gt;61116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212880 / 425992 (49.9728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149102 / 297368 (50.1406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47240-&gt;37870</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151953 / 302960 (50.1561%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108462 / 217568 (49.8520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60147-&gt;63060</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240727 / 481176 (50.0289%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167207 / 334896 (49.9280%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75297-&gt;54169</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216445 / 433352 (49.9467%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157504 / 314728 (50.0445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93356-&gt;53045</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212359 / 424360 (50.0422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144301 / 288360 (50.0420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61839-&gt;74766</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246821 / 494712 (49.8919%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181856 / 363480 (50.0319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77199-&gt;39308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157292 / 314464 (50.0191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107493 / 215456 (49.8909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17, 19-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79364-&gt;71113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284764 / 568904 (50.0548%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195519 / 390992 (50.0059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49757-&gt;44709</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178669 / 357672 (49.9533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130624 / 260664 (50.1120%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55509-&gt;85486</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221879 / 444072 (49.9646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142530 / 285080 (49.9965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59062-&gt;49654</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198482 / 397232 (49.9663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110406 / 221152 (49.9231%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60889-&gt;75424</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243019 / 487112 (49.8898%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156612 / 312872 (50.0563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62553-&gt;67151</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249764 / 500424 (49.9105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168228 / 337336 (49.8696%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55346-&gt;66887</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221458 / 442768 (50.0167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158921 / 317696 (50.0230%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56037-&gt;61000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224276 / 448296 (50.0286%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157912 / 315704 (50.0190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85106-&gt;81959</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">328228 / 655672 (50.0598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236103 / 472408 (49.9786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77224-&gt;65002</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260071 / 520016 (50.0121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147856 / 295152 (50.0949%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47040-&gt;67408</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188046 / 376320 (49.9697%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149679 / 299440 (49.9863%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56996-&gt;58220</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228053 / 455968 (50.0151%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155317 / 310704 (49.9887%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68855-&gt;69419</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275834 / 550840 (50.0752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177407 / 355512 (49.9018%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85947-&gt;73529</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293739 / 588232 (49.9359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217875 / 436504 (49.9136%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55231-&gt;64611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221162 / 441848 (50.0539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163361 / 326776 (49.9917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77926-&gt;78848</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311704 / 623408 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179371 / 357904 (50.1171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61859-&gt;67162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247465 / 494872 (50.0059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171051 / 342392 (49.9577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70150-&gt;80690</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280639 / 561200 (50.0069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178962 / 358544 (49.9135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89701-&gt;67528</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269864 / 540224 (49.9541%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207926 / 416544 (49.9169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80277-&gt;55817</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223650 / 446536 (50.0855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183667 / 367544 (49.9714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55496-&gt;44474</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178112 / 355792 (50.0607%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110866 / 221744 (49.9973%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74875-&gt;57987</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232073 / 463896 (50.0269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174719 / 350616 (49.8320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60214-&gt;70983</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240467 / 481712 (49.9192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156238 / 313056 (49.9074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61756-&gt;62792</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246469 / 494048 (49.8877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168193 / 336560 (49.9742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58478-&gt;75459</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233680 / 467824 (49.9504%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168178 / 335520 (50.1246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64605-&gt;51076</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204265 / 408608 (49.9905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120327 / 241664 (49.7910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66249-&gt;51170</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204166 / 409360 (49.8744%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116175 / 232144 (50.0444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83773-&gt;52711</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211164 / 421688 (50.0759%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148983 / 297976 (49.9983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72751-&gt;46840</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187023 / 374720 (49.9101%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106249 / 212416 (50.0193%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74674-&gt;77246</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298815 / 597392 (50.0199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175868 / 351744 (49.9989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-14, 16-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83926-&gt;69053</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275848 / 552424 (49.9341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182721 / 365720 (49.9620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90200-&gt;65204</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260862 / 521632 (50.0088%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181386 / 364192 (49.8050%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65486-&gt;64147</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256690 / 513176 (50.0199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178351 / 356888 (49.9739%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58620-&gt;78915</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234292 / 468960 (49.9599%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173291 / 347168 (49.9156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59259-&gt;62300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237543 / 474072 (50.1069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159525 / 319128 (49.9878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51654-&gt;68434</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206830 / 413232 (50.0518%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119209 / 238640 (49.9535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67324-&gt;71941</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268982 / 538592 (49.9417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178342 / 356688 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55511-&gt;44423</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177623 / 355384 (49.9806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142574 / 284696 (50.0794%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47309-&gt;84353</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188922 / 378472 (49.9170%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139043 / 278584 (49.9106%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70651-&gt;34343</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137063 / 274744 (49.8875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117818 / 235368 (50.0569%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55989-&gt;79269</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223191 / 447912 (49.8292%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151610 / 303384 (49.9730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85286-&gt;71909</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287710 / 575272 (50.0129%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207952 / 416024 (49.9856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79225-&gt;79970</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316687 / 633800 (49.9664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226425 / 452832 (50.0020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72077-&gt;78245</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288003 / 576616 (49.9471%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196935 / 393464 (50.0516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43207-&gt;54639</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172704 / 345656 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138875 / 278104 (49.9364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56140-&gt;49848</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199223 / 398784 (49.9576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155530 / 310464 (50.0960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51841-&gt;71376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207416 / 414728 (50.0125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128696 / 257384 (50.0016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53023-&gt;51931</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207699 / 415448 (49.9940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143749 / 287240 (50.0449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55232-&gt;77495</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220863 / 441856 (49.9853%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168033 / 335680 (50.0575%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52986-&gt;45845</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183081 / 366760 (49.9185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131503 / 262488 (50.0987%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62841-&gt;43174</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173455 / 345392 (50.2198%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133832 / 267248 (50.0778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82229-&gt;69218</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275815 / 553744 (49.8091%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187168 / 373296 (50.1393%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67437-&gt;59220</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236715 / 473760 (49.9652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155337 / 311360 (49.8898%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73872-&gt;55500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222621 / 444000 (50.1399%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187909 / 375744 (50.0098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43239-&gt;79899</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173271 / 345912 (50.0911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124119 / 247832 (50.0819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50497-&gt;67383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201782 / 403976 (49.9490%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129532 / 258664 (50.0773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65240-&gt;75021</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261597 / 521920 (50.1220%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186688 / 373328 (50.0064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49167-&gt;59563</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196302 / 393336 (49.9069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134217 / 268104 (50.0615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70720-&gt;50170</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200830 / 401360 (50.0374%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130332 / 259856 (50.1555%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61377-&gt;65985</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245783 / 491016 (50.0560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142024 / 283800 (50.0437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53228-&gt;49266</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196413 / 394128 (49.8348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138093 / 276672 (49.9122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69688-&gt;72595</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278817 / 557504 (50.0117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195819 / 391168 (50.0601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70778-&gt;48545</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193984 / 388360 (49.9495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118613 / 237144 (50.0173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74551-&gt;52898</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211931 / 423184 (50.0801%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143021 / 286240 (49.9654%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87084-&gt;55655</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222911 / 445240 (50.0654%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165937 / 331224 (50.0981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57505-&gt;62185</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230725 / 460040 (50.1532%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163725 / 329208 (49.7330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52384-&gt;49631</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198557 / 397048 (50.0083%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124157 / 248264 (50.0101%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50017-&gt;54360</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199812 / 400136 (49.9360%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139885 / 279824 (49.9904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62111-&gt;75446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249058 / 496888 (50.1236%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186547 / 372616 (50.0641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67183-&gt;69661</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268315 / 537464 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165613 / 331112 (50.0172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65125-&gt;70316</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260560 / 521000 (50.0115%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178605 / 356712 (50.0698%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66006-&gt;62024</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248430 / 496192 (50.0673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188902 / 377872 (49.9910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19, 21-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68930-&gt;49116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196398 / 392928 (49.9832%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154377 / 309312 (49.9098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38129-&gt;38487</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153031 / 305032 (50.1688%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105567 / 210584 (50.1306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72423-&gt;54666</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219109 / 437328 (50.1018%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179011 / 358048 (49.9964%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43526-&gt;57294</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174361 / 348208 (50.0738%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133737 / 268240 (49.8572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64011-&gt;62977</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252098 / 503816 (50.0377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142908 / 285432 (50.0673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59169-&gt;63160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236436 / 473352 (49.9493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163137 / 326088 (50.0285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60896-&gt;82437</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244160 / 487168 (50.1182%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156310 / 313024 (49.9355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57903-&gt;81132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231423 / 463224 (49.9592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179977 / 359560 (50.0548%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77080-&gt;59858</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239054 / 478864 (49.9211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182376 / 364288 (50.0637%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-2, 4-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63800-&gt;57567</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230277 / 460536 (50.0020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155501 / 311320 (49.9489%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61771-&gt;53920</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215708 / 431360 (50.0065%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126954 / 254688 (49.8469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40303-&gt;68489</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161900 / 322424 (50.2134%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112338 / 224760 (49.9813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45444-&gt;86261</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181934 / 363552 (50.0435%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127258 / 254576 (49.9882%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47749-&gt;56929</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190378 / 381992 (49.8382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105947 / 212504 (49.8565%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42614-&gt;54818</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170523 / 340912 (50.0197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126084 / 252176 (49.9984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82798-&gt;85399</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331077 / 662384 (49.9826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227511 / 456264 (49.8639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61161-&gt;65833</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245080 / 489288 (50.0891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145980 / 292184 (49.9617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66291-&gt;65386</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261432 / 523088 (49.9786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154165 / 307616 (50.1161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46566-&gt;56186</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186545 / 372528 (50.0754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127759 / 255616 (49.9808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71532-&gt;48680</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194274 / 389440 (49.8855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123168 / 245728 (50.1237%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75600-&gt;36917</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147875 / 295336 (50.0701%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115461 / 230648 (50.0594%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65839-&gt;88611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263310 / 526712 (49.9913%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197174 / 394296 (50.0066%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46087-&gt;88596</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184835 / 368696 (50.1321%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121142 / 242360 (49.9843%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39331-&gt;72522</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157400 / 314648 (50.0242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134391 / 268360 (50.0786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79347-&gt;54902</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219601 / 439216 (49.9984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152569 / 306032 (49.8539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82822-&gt;45822</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183499 / 366576 (50.0576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112507 / 225472 (49.8984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-6, 8-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75666-&gt;48445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193832 / 387560 (50.0134%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124677 / 248552 (50.1613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43371-&gt;64286</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173780 / 346968 (50.0853%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123554 / 247592 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55699-&gt;78105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222698 / 445592 (49.9780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189034 / 378424 (49.9530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85505-&gt;59829</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238999 / 478632 (49.9338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186314 / 372856 (49.9694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75313-&gt;54535</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218235 / 436280 (50.0218%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149792 / 299224 (50.0602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81482-&gt;82046</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325904 / 651856 (49.9963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236120 / 472848 (49.9357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62731-&gt;73287</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249985 / 501848 (49.8129%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159430 / 318056 (50.1264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44077-&gt;66948</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175994 / 352616 (49.9110%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112993 / 226200 (49.9527%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65309-&gt;68361</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261499 / 522472 (50.0503%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199800 / 399064 (50.0672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61758-&gt;51550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206325 / 412400 (50.0303%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146231 / 292848 (49.9341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63332-&gt;39865</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159545 / 318920 (50.0267%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116383 / 233048 (49.9395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85590-&gt;31233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124886 / 249864 (49.9816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102876 / 206536 (49.8102%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46763-&gt;59084</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187341 / 374104 (50.0773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150728 / 301776 (49.9470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60560-&gt;70612</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242341 / 484480 (50.0208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198912 / 397696 (50.0161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58850-&gt;52815</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211646 / 422520 (50.0914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113579 / 227768 (49.8661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67100-&gt;72970</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267885 / 536800 (49.9041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169976 / 340048 (49.9859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61587-&gt;86250</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246589 / 492696 (50.0489%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152572 / 304872 (50.0446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45447-&gt;62430</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182155 / 363576 (50.1009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111574 / 222808 (50.0763%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50920-&gt;56469</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203517 / 407360 (49.9600%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139519 / 278880 (50.0283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64720-&gt;64236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257296 / 513888 (50.0685%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190998 / 381536 (50.0603%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62246-&gt;55329</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221408 / 442632 (50.0208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154308 / 308072 (50.0883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89867-&gt;51290</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204795 / 410320 (49.9110%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148548 / 296880 (50.0364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88112-&gt;82947</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331681 / 663576 (49.9839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242180 / 485384 (49.8945%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79611-&gt;68162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272782 / 545296 (50.0246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187834 / 375088 (50.0773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76204-&gt;52933</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211546 / 423464 (49.9561%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124130 / 247912 (50.0702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52528-&gt;92060</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210383 / 420224 (50.0645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147419 / 295184 (49.9414%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78076-&gt;75237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300278 / 601896 (49.8887%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210658 / 420896 (50.0499%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69784-&gt;71383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278863 / 558272 (49.9511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181727 / 364128 (49.9075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55764-&gt;100013</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223148 / 446112 (50.0206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183178 / 366496 (49.9809%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92878-&gt;67902</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271733 / 543216 (50.0230%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177698 / 355568 (49.9758%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69460-&gt;52365</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209291 / 418920 (49.9597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151470 / 303240 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89954-&gt;64017</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255687 / 512136 (49.9256%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181014 / 361784 (50.0337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54951-&gt;44729</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178856 / 357832 (49.9832%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126456 / 252760 (50.0301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62103-&gt;58283</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233263 / 466264 (50.0281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156796 / 313480 (50.0179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62156-&gt;69945</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248990 / 497248 (50.0736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172461 / 343488 (50.2087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85277-&gt;65396</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261976 / 523168 (50.0749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197320 / 394752 (49.9858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41075-&gt;64602</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164563 / 328600 (50.0800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100211 / 200424 (49.9995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56277-&gt;73728</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225080 / 450216 (49.9938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151562 / 302608 (50.0853%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75382-&gt;61863</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247810 / 494904 (50.0723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146464 / 292920 (50.0014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70022-&gt;75531</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280103 / 560176 (50.0027%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180094 / 360024 (50.0228%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23, 25-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63776-&gt;44791</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178812 / 358328 (49.9018%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110889 / 221992 (49.9518%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76206-&gt;88649</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304223 / 609648 (49.9014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234416 / 468384 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83530-&gt;95103</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334210 / 668240 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236300 / 472880 (49.9704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44600-&gt;85450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178511 / 356800 (50.0311%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126382 / 253248 (49.9044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55245-&gt;50638</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202264 / 405104 (49.9289%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130173 / 259928 (50.0804%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42804-&gt;71170</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171273 / 342432 (50.0166%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130683 / 261824 (49.9125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73046-&gt;55538</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221861 / 444304 (49.9345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151305 / 302928 (49.9475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84995-&gt;86405</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339135 / 679960 (49.8757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248937 / 496568 (50.1315%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88295-&gt;76720</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306859 / 613760 (49.9966%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214537 / 430128 (49.8775%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75307-&gt;60114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240625 / 480912 (50.0351%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179821 / 359168 (50.0660%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77254-&gt;49684</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198605 / 397472 (49.9670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141900 / 283904 (49.9817%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49372-&gt;52874</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197637 / 394976 (50.0377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145119 / 290016 (50.0383%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54678-&gt;66184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218667 / 437424 (49.9897%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138248 / 277280 (49.8586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57865-&gt;93529</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231357 / 462920 (49.9777%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172946 / 347192 (49.8128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92519-&gt;59844</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239484 / 478752 (50.0226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190592 / 380944 (50.0315%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91912-&gt;58734</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234785 / 469872 (49.9679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182163 / 364112 (50.0294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61074-&gt;68272</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243629 / 488592 (49.8635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160954 / 322032 (49.9807%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75941-&gt;57615</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230236 / 460920 (49.9514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166401 / 332824 (49.9967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35630-&gt;58838</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142901 / 285040 (50.1337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110550 / 221136 (49.9919%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52844-&gt;73408</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211481 / 422752 (50.0248%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138349 / 276896 (49.9642%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46249-&gt;53099</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185236 / 369992 (50.0649%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123159 / 246296 (50.0045%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60449-&gt;44947</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180146 / 359576 (50.0996%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110947 / 221896 (49.9995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81387-&gt;57233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228828 / 457864 (49.9773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147649 / 295192 (50.0180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89158-&gt;76307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305135 / 610456 (49.9848%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213834 / 427504 (50.0192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61086-&gt;54077</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216290 / 432616 (49.9958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170638 / 341656 (49.9444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64372-&gt;60938</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243486 / 487504 (49.9454%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171679 / 342672 (50.1001%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56969-&gt;93054</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228417 / 455752 (50.1187%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193000 / 385736 (50.0342%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79119-&gt;91182</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316792 / 632952 (50.0499%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229695 / 459112 (50.0303%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28, 30-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80370-&gt;60745</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243214 / 485960 (50.0482%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154658 / 309400 (49.9864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66935-&gt;59703</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237913 / 477624 (49.8118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163423 / 326392 (50.0695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40945-&gt;77723</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163674 / 327560 (49.9676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83940 / 168104 (49.9334%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69578-&gt;50482</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202087 / 403856 (50.0394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130263 / 259328 (50.2310%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70055-&gt;76309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280278 / 560440 (50.0103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211963 / 423080 (50.1000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64140-&gt;54618</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218208 / 436944 (49.9396%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179602 / 360064 (49.8806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59294-&gt;73460</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237481 / 474352 (50.0643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157772 / 315104 (50.0698%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58717-&gt;85037</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234778 / 469736 (49.9808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171757 / 343448 (50.0096%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49419-&gt;84355</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197889 / 395352 (50.0539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167998 / 334728 (50.1894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79166-&gt;62784</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251215 / 502272 (50.0157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189934 / 380352 (49.9364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64823-&gt;66566</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259370 / 518584 (50.0150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184301 / 368672 (49.9905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72734-&gt;69534</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278184 / 556272 (50.0086%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201213 / 401696 (50.0909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44430-&gt;40531</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161922 / 324248 (49.9377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99559 / 198952 (50.0417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72928-&gt;95128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291785 / 583424 (50.0125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229168 / 458976 (49.9303%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45189-&gt;89810</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180881 / 361512 (50.0346%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135361 / 270264 (50.0847%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63999-&gt;81261</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255860 / 511992 (49.9734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153819 / 308248 (49.9011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-9, 11-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83174-&gt;71499</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285991 / 571992 (49.9991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200954 / 402824 (49.8863%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57779-&gt;83356</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231694 / 462232 (50.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180892 / 360632 (50.1597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34737-&gt;38295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138923 / 277896 (49.9910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86014 / 171944 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87099-&gt;49401</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197319 / 395208 (49.9279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164387 / 329048 (49.9584%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80846-&gt;81750</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323446 / 646768 (50.0096%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211288 / 421856 (50.0853%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46901-&gt;81219</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187846 / 375208 (50.0645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151266 / 301224 (50.2171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43876-&gt;51988</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175041 / 351008 (49.8681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116778 / 234272 (49.8472%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51194-&gt;50545</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202393 / 404360 (50.0527%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117373 / 234328 (50.0892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69854-&gt;43489</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174127 / 347912 (50.0492%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121778 / 243480 (50.0156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45763-&gt;64604</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183033 / 366104 (49.9948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143007 / 286392 (49.9340%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64842-&gt;86202</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260021 / 518736 (50.1259%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154427 / 309120 (49.9570%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65492-&gt;52576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210343 / 420608 (50.0093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118794 / 238400 (49.8297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-9, 11-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74340-&gt;67412</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270121 / 539296 (50.0877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195665 / 390880 (50.0576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80102-&gt;71041</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285148 / 568328 (50.1731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178323 / 355992 (50.0919%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60422-&gt;44821</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179449 / 358568 (50.0460%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153740 / 307256 (50.0365%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75622-&gt;77304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301334 / 604976 (49.8092%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212342 / 425360 (49.9205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69212-&gt;62864</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251100 / 502912 (49.9292%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150188 / 299776 (50.1001%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60085-&gt;66100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240542 / 480680 (50.0420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176860 / 353096 (50.0884%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62896-&gt;63074</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251520 / 503168 (49.9873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195140 / 390176 (50.0133%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67954-&gt;85139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271330 / 543632 (49.9106%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201612 / 402880 (50.0427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67664-&gt;61147</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244309 / 489176 (49.9430%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186111 / 372800 (49.9225%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86549-&gt;85226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341081 / 681808 (50.0260%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234051 / 468008 (50.0100%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55659-&gt;73030</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222318 / 445272 (49.9286%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155111 / 309512 (50.1147%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48921-&gt;69546</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195473 / 391368 (49.9461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103047 / 205848 (50.0598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75359-&gt;76955</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301169 / 602872 (49.9557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202107 / 404712 (49.9385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53945-&gt;91847</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215744 / 431560 (49.9917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172255 / 345032 (49.9244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47172-&gt;55574</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188605 / 377376 (49.9780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114767 / 229728 (49.9578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44382-&gt;77455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177674 / 355056 (50.0411%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141488 / 283008 (49.9943%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53548-&gt;67924</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213873 / 428384 (49.9255%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150172 / 299824 (50.0867%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66123-&gt;79368</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265364 / 528984 (50.1648%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202039 / 403896 (50.0225%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62123-&gt;68919</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248580 / 496984 (50.0177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164533 / 329592 (49.9202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84697-&gt;75491</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301589 / 603928 (49.9379%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226511 / 452664 (50.0395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-16, 18-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72939-&gt;77377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291934 / 583512 (50.0305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217816 / 435576 (50.0064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46854-&gt;71454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187076 / 374832 (49.9093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111176 / 222272 (50.0180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52306-&gt;61039</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209605 / 418448 (50.0911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142621 / 284704 (50.0945%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77445-&gt;68791</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274891 / 550328 (49.9504%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216306 / 433176 (49.9349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54278-&gt;50053</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199974 / 400424 (49.9406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176479 / 353416 (49.9352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64670-&gt;65720</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258686 / 517360 (50.0012%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173990 / 348352 (49.9466%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47219-&gt;94272</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188962 / 377752 (50.0228%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159414 / 318392 (50.0685%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51313-&gt;61444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205474 / 410504 (50.0541%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133402 / 265816 (50.1858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67258-&gt;59090</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236376 / 472720 (50.0034%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171295 / 342848 (49.9624%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50297-&gt;55586</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201330 / 402376 (50.0353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136365 / 272184 (50.1003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70618-&gt;54720</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219201 / 437760 (50.0733%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179105 / 357584 (50.0875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61771-&gt;69897</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247435 / 494168 (50.0710%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168227 / 336824 (49.9451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58655-&gt;40163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160677 / 321304 (50.0078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122240 / 244344 (50.0278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47109-&gt;57748</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188704 / 376872 (50.0711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135786 / 270792 (50.1440%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69682-&gt;72924</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279673 / 557456 (50.1695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163080 / 325696 (50.0712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95130-&gt;89806</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">358871 / 718448 (49.9509%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238427 / 477072 (49.9772%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80450-&gt;47281</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189462 / 378248 (50.0894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138132 / 275656 (50.1103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61566-&gt;77090</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245612 / 492528 (49.8676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172913 / 345696 (50.0188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68671-&gt;66090</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264606 / 528720 (50.0465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191453 / 382040 (50.1133%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46283-&gt;60350</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184647 / 370264 (49.8690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132203 / 264696 (49.9452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80916-&gt;68851</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275060 / 550808 (49.9375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203369 / 407384 (49.9207%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68734-&gt;85754</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275293 / 549872 (50.0649%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216088 / 431568 (50.0704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74215-&gt;73706</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295134 / 589648 (50.0526%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191087 / 383000 (49.8922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43924-&gt;42809</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171349 / 342472 (50.0330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112645 / 225256 (50.0075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61351-&gt;57019</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228281 / 456152 (50.0449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147106 / 294232 (49.9966%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83348-&gt;66174</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264808 / 529392 (50.0212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194719 / 389024 (50.0532%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76745-&gt;82997</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306679 / 613960 (49.9510%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226289 / 452104 (50.0524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52682-&gt;54615</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210760 / 421456 (50.0076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147927 / 296200 (49.9416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86135-&gt;59417</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237294 / 475336 (49.9213%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196046 / 391864 (50.0291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87044-&gt;65426</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261098 / 523408 (49.8842%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211006 / 421600 (50.0489%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67631-&gt;55375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222054 / 443000 (50.1251%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175789 / 351176 (50.0572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53363-&gt;55773</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213474 / 426904 (50.0052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138683 / 276504 (50.1559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49949-&gt;47439</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190099 / 379512 (50.0904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111242 / 222600 (49.9739%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79984-&gt;82343</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320073 / 639872 (50.0214%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222605 / 445936 (49.9186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85085-&gt;35379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141812 / 283032 (50.1046%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124173 / 248744 (49.9200%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76013-&gt;57023</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227637 / 456184 (49.9003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158153 / 315704 (50.0953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84116-&gt;60294</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241292 / 482352 (50.0240%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168709 / 337056 (50.0537%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81749-&gt;71222</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284928 / 569776 (50.0070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217668 / 435232 (50.0119%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62200-&gt;73892</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248620 / 497600 (49.9638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175933 / 351680 (50.0264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70337-&gt;87646</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281662 / 562696 (50.0558%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188772 / 377688 (49.9809%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58082-&gt;73782</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232374 / 464656 (50.0099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147046 / 295536 (49.7557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-5, 7-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48619-&gt;59789</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195280 / 388952 (50.2067%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148873 / 297496 (50.0420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59247-&gt;86564</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236987 / 473976 (49.9998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177386 / 354968 (49.9724%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61689-&gt;64335</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246814 / 493512 (50.0118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157815 / 315496 (50.0212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61088-&gt;59433</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237614 / 475464 (49.9752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158793 / 316520 (50.1684%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48827-&gt;66116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195516 / 390616 (50.0532%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132898 / 265736 (50.0113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53834-&gt;66611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215309 / 430672 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151724 / 303568 (49.9802%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61209-&gt;75074</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245214 / 489672 (50.0772%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172622 / 345112 (50.0191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94723-&gt;74981</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300350 / 599848 (50.0710%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240206 / 479960 (50.0471%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70416-&gt;60295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240732 / 482360 (49.9071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176163 / 351560 (50.1089%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71455-&gt;57607</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230592 / 460856 (50.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152086 / 303848 (50.0533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58783-&gt;70338</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235272 / 470264 (50.0298%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181539 / 363216 (49.9810%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90096-&gt;69923</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280094 / 559384 (50.0719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187650 / 374984 (50.0421%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61325-&gt;68258</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246322 / 490600 (50.2083%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183138 / 366144 (50.0180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64168-&gt;42414</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169519 / 339312 (49.9596%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115820 / 232000 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77074-&gt;70775</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282644 / 566200 (49.9195%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205044 / 411504 (49.8279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60730-&gt;72668</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242716 / 485840 (49.9580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162542 / 324496 (50.0906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48288-&gt;77259</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192722 / 386304 (49.8887%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143450 / 286960 (49.9895%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80893-&gt;69393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276997 / 555144 (49.8964%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182454 / 363960 (50.1302%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68481-&gt;58377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233591 / 467016 (50.0178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193190 / 385832 (50.0710%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85680-&gt;68307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272955 / 546456 (49.9500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208290 / 416104 (50.0572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70829-&gt;91530</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283097 / 566632 (49.9614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211262 / 421528 (50.1181%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90035-&gt;60371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241739 / 482968 (50.0528%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180504 / 360536 (50.0655%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70397-&gt;56168</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224675 / 449344 (50.0007%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141857 / 283920 (49.9637%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66944-&gt;54809</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219041 / 438472 (49.9555%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167679 / 334696 (50.0989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48240-&gt;53208</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192448 / 385920 (49.8673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121148 / 242224 (50.0149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87978-&gt;61445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245124 / 491560 (49.8665%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189971 / 379664 (50.0366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75719-&gt;89760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302993 / 605752 (50.0193%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211296 / 423448 (49.8989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59202-&gt;64475</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237108 / 473616 (50.0633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162675 / 325272 (50.0120%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77568-&gt;50301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201353 / 402408 (50.0370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125468 / 250120 (50.1631%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47618-&gt;71831</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190239 / 380944 (49.9388%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131091 / 262480 (49.9432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72803-&gt;78881</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290579 / 582424 (49.8913%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224312 / 448488 (50.0152%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52132-&gt;78101</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208164 / 417056 (49.9127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143982 / 286208 (50.3068%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38800-&gt;37659</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150533 / 301272 (49.9658%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89515 / 178912 (50.0330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77344-&gt;65021</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260187 / 520168 (50.0198%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198429 / 396440 (50.0527%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71468-&gt;44644</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179119 / 357152 (50.1520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98889 / 197488 (50.0734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62014-&gt;52136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207923 / 417088 (49.8511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136912 / 273088 (50.1348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70388-&gt;49250</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197227 / 394000 (50.0576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169803 / 340160 (49.9186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54166-&gt;49994</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199896 / 399952 (49.9800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142956 / 284848 (50.1868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39220-&gt;70962</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156857 / 313760 (49.9927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115500 / 230672 (50.0711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49921-&gt;83236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199459 / 399368 (49.9437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136464 / 273736 (49.8524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73070-&gt;49158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196786 / 393264 (50.0392%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129186 / 258304 (50.0132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63778-&gt;51120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204092 / 408960 (49.9051%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128751 / 257536 (49.9934%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58755-&gt;62331</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234954 / 470040 (49.9860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152903 / 306024 (49.9644%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57544-&gt;51936</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207966 / 415488 (50.0534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116518 / 233472 (49.9066%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61423-&gt;66818</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245675 / 491384 (49.9965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184756 / 369648 (49.9816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77566-&gt;86127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309838 / 620528 (49.9313%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213185 / 426368 (50.0002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21, 23-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54307-&gt;49199</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196821 / 393592 (50.0064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152354 / 304856 (49.9757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56386-&gt;97080</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225367 / 451088 (49.9608%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172430 / 344848 (50.0017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43558-&gt;66013</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174015 / 348464 (49.9377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149383 / 299184 (49.9301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91147-&gt;61408</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245557 / 491264 (49.9847%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185084 / 372016 (49.7516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85239-&gt;64844</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259273 / 518752 (49.9801%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188520 / 376848 (50.0255%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42957-&gt;90490</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171928 / 343656 (50.0291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142552 / 284184 (50.1619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41037-&gt;78614</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164002 / 328296 (49.9555%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109557 / 219336 (49.9494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55492-&gt;81965</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221790 / 443936 (49.9599%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190664 / 380864 (50.0609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20, 22-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65878-&gt;73379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263083 / 527024 (49.9186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153055 / 306384 (49.9553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
</tbody>
</table>

