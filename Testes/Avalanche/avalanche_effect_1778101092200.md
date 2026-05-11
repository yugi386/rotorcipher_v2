# RotorCipher - Avalanche effect report

## Method

- Tentativas (`trials`): `100` amostras pseudoaleatórias de password.
- Tamanho da password: `64` bytes (`512` bits).
- Perturbação: um único bit da password `A` é invertido antes do Argon2id para criar a password `B`.
- Seleção do bit: `(trial * 73 + 19) mod 512` com numeração MSB-first.
- Gerador de password: SHAKE256 com domínio `ROTORCIPHER-AVALANCHE-PASSWORD-V2`, seed aleatória do relatório e número da tentativa.
- Seed aleatória das passwords: `c66bce86ee079370d493fd1ce9414df276a19ac687b4d6b4042ba6ec4bfcb5a0`.
- Salt aleatório do relatório: `9577f831f187e11aa85f8a437181ecf0`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Nonce aleatório do relatório: `1c1300c312aeeb38238dd88d5959c6e3`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Saída fixa comparada depois do SHAKE256 final: `1024` bytes (`8192` bits).
- Timestamp usado no nome do arquivo: `1778101092200`.
- Arquivo gerado: `tests/reports/avalanche_effect_1778101092200.md`.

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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255.2800</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11.2010</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Seed diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8594</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2.1877</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43.1641</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54.8828</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Rotor data diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9972</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.0369</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8894</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.1052</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff bits</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091.5400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44.4048</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4011.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4219.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.5421</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48.9624</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51.5015</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9950</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7891-50.2364</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.31-&gt;24.51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64387.35-&gt;64315.13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.03</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.00</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.01</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0071</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8151-50.1815</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.35-&gt;24.64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66101.01-&gt;66537.44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.42</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9864</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8077-50.1689</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.42-&gt;24.73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65732.52-&gt;66098.31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.15</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0003</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8203-50.2188</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.61-&gt;24.36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65564.27-&gt;65969.34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.36</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9926</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7331-50.1910</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.85-&gt;24.37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66785.09-&gt;66180.69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.08</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.03</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.07</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096-4159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1314713 (49.9652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4122 (50.3174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359658-&gt;340932</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1013656 (49.9836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4121 (50.3052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292244-&gt;279143</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1128509 (49.9483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4072 (49.7070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304195-&gt;322102</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1113624 (50.0963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">328032-&gt;316517</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1408431 (49.9841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4100 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371286-&gt;404258</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1075376 (49.9814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4066 (49.6338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293683-&gt;362368</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">457</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1259372 (49.9840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4043 (49.3530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">364460-&gt;325327</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1026608 (49.9104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4219 (51.5015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313320-&gt;301932</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1278053 (50.0205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4064 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325841-&gt;343048</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1290739 (49.9628%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4134 (50.4639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">389538-&gt;342682</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1216492 (49.9417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4208 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320810-&gt;361978</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226 (44.1406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1102638 (50.0032%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4094 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287284-&gt;330698</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1097672 (50.0140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4044 (49.3652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">363028-&gt;332624</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1109365 (49.9925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4121 (50.3052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340113-&gt;280880</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1292201 (49.9754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4069 (49.6704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">411831-&gt;345012</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1076555 (50.0451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4133 (50.4517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285754-&gt;347969</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1153811 (50.0583%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341454-&gt;345537</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">961116 (49.9834%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4048 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261101-&gt;304030</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1182831 (50.0379%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4013 (48.9868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335257-&gt;344721</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1109014 (50.0060%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4032 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294203-&gt;316428</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1029279 (49.9514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293141-&gt;309376</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1102569 (50.0064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4065 (49.6216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353749-&gt;320103</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1087310 (49.9749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4121 (50.3052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99-&gt;142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276167-&gt;379362</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">926498 (49.8894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295949-&gt;232138</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1247491 (50.0314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4013 (48.9868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324353-&gt;355198</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1121247 (49.9314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4183 (51.0620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296752-&gt;312835</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1037260 (49.9330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4132 (50.4395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318079-&gt;311559</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1009954 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4141 (50.5493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304302-&gt;281389</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1178699 (50.0178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4154 (50.7080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302977-&gt;336810</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1198816 (50.0299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4139 (50.5249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">354528-&gt;333080</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1175164 (49.9502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4036 (49.2676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318848-&gt;347458</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1337891 (50.0451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4159 (50.7690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">367589-&gt;401538</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">889749 (50.0037%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4040 (49.3164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271643-&gt;277391</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1247123 (50.0276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4056 (49.5117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">364085-&gt;318721</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1242212 (50.0055%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4065 (49.6216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320391-&gt;325931</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">974127 (49.9870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4086 (49.8779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336075-&gt;268820</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1114173 (49.9810%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4163 (50.8179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323073-&gt;299391</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1081203 (50.0342%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4066 (49.6338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285349-&gt;351077</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1194938 (50.0394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4066 (49.6338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380976-&gt;332671</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1277060 (50.0025%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">350664-&gt;362407</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1246982 (49.9682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4175 (50.9644%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322304-&gt;352372</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1035040 (50.0104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4088 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323559-&gt;317758</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">979222 (50.0085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4071 (49.6948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289218-&gt;337485</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280 (54.6875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1023327 (50.0160%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4129 (50.4028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">347362-&gt;287697</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273 (53.3203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1072563 (50.0121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4075 (49.7437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341095-&gt;312016</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1106320 (49.9509%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4024 (49.1211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291869-&gt;325992</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1098932 (49.9765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4145 (50.5981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284949-&gt;353958</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1249955 (50.0099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4118 (50.2686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344787-&gt;335991</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">451</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1117273 (49.9269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4067 (49.6460%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323388-&gt;318020</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230 (44.9219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1125569 (50.0315%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4048 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329192-&gt;297324</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272 (53.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1178516 (49.9746%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4076 (49.7559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311131-&gt;343266</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">951231 (50.0153%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4090 (49.9268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281966-&gt;287810</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1156618 (49.9754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4163 (50.8179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359537-&gt;289297</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1100978 (49.9790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4079 (49.7925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330069-&gt;315995</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1117526 (49.9547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4068 (49.6582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298340-&gt;347255</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1289737 (50.0283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4167 (50.8667%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">388592-&gt;349337</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1252309 (50.0128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4063 (49.5972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320337-&gt;373355</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279 (54.4922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1107942 (49.9983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4089 (49.9146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303986-&gt;298890</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1332580 (50.0207%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4158 (50.7568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339629-&gt;353784</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237 (46.2891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1043600 (50.0102%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4170 (50.9033%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276352-&gt;312005</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1369128 (50.0047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4081 (49.8169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377597-&gt;356908</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233 (45.5078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1186839 (50.0055%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4122 (50.3174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353660-&gt;321176</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1152644 (50.0306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4111 (50.1831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">362063-&gt;364412</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1296634 (50.0137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4016 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337072-&gt;355731</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1202143 (49.9464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4011 (48.9624%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314451-&gt;348953</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1274833 (49.9737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4064 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377689-&gt;331013</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1336156 (50.0351%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4061 (49.5728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">387323-&gt;350671</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1259597 (49.9740%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4079 (49.7925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">387673-&gt;331487</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281 (54.8828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1207002 (50.0376%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4078 (49.7803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">347472-&gt;335267</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1062776 (50.0258%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4105 (50.1099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304049-&gt;302804</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269 (52.5391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1207213 (49.9416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4051 (49.4507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338423-&gt;361749</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1392638 (49.9981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4107 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">366483-&gt;397177</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1240919 (49.9626%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4064 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353717-&gt;366251</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1146263 (49.9900%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4078 (49.7803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320479-&gt;326513</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1114027 (50.0594%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4084 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">333555-&gt;312115</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1209700 (49.9511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374592-&gt;305818</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">447</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1064286 (50.0394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4062 (49.5850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332395-&gt;325100</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1157658 (50.0388%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4030 (49.1943%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334675-&gt;344832</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221 (43.1641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1184347 (50.0400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4130 (50.4150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339191-&gt;374277</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1085095 (50.0247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320924-&gt;323133</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">985401 (49.9607%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326228-&gt;270963</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">998969 (50.1052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4149 (50.6470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377818-&gt;270611</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273 (53.3203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1086653 (49.9971%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4114 (50.2197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290407-&gt;320834</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1125718 (49.9740%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4102 (50.0732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319459-&gt;359363</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1381251 (49.9652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4040 (49.3164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">363614-&gt;365567</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1202986 (50.0057%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4043 (49.3530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334045-&gt;320489</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1084546 (50.0355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4097 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292917-&gt;308999</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1056061 (50.0112%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286030-&gt;321170</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">997683 (50.0072%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4139 (50.5249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344783-&gt;266270</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1238905 (49.9739%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4140 (50.5371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353437-&gt;320065</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1055360 (50.0074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4068 (49.6582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306901-&gt;300105</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1057757 (49.9587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4074 (49.7314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281376-&gt;356531</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1121042 (50.0129%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324364-&gt;289631</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1287660 (49.9958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4021 (49.0845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;144</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349606-&gt;388412</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1117092 (49.9660%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4058 (49.5361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353343-&gt;324225</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228 (44.5312%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1064243 (50.0379%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4072 (49.7070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268337-&gt;357801</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1117420 (50.0279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4148 (50.6348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">360868-&gt;322677</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1263111 (49.9979%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4036 (49.2676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">354902-&gt;362775</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1057926 (50.0315%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4105 (50.1099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306324-&gt;295646</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1076865 (49.9774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4052 (49.4629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269338-&gt;337522</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85864-&gt;78734</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315016 / 629872 (50.0127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227364 / 454160 (50.0625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56415-&gt;64864</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224963 / 451320 (49.8456%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174450 / 347872 (50.1478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72391-&gt;72021</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288284 / 576168 (50.0347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182792 / 366424 (49.8854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65649-&gt;69225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262192 / 525192 (49.9231%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175449 / 352024 (49.8401%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79339-&gt;56088</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224258 / 448704 (49.9791%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181611 / 362240 (50.1355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18, 20-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49624-&gt;52258</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198082 / 396992 (49.8957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140836 / 282112 (49.9220%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54823-&gt;65639</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218730 / 438584 (49.8719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154912 / 309288 (50.0867%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46429-&gt;58625</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185609 / 371432 (49.9712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102342 / 204680 (50.0010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68570-&gt;48510</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194713 / 388080 (50.1734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138085 / 275648 (50.0947%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72798-&gt;54111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216522 / 432888 (50.0180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145683 / 291512 (49.9750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47939-&gt;43385</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173282 / 347080 (49.9257%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125180 / 250536 (49.9649%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80070-&gt;62848</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251637 / 502784 (50.0487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160122 / 319120 (50.1761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48234-&gt;51799</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193004 / 385872 (50.0176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78608 / 157472 (49.9187%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-3, 5-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55204-&gt;75292</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220199 / 441632 (49.8603%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152407 / 304864 (49.9918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72748-&gt;88778</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290387 / 581984 (49.8960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212073 / 422848 (50.1535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38104-&gt;68899</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152730 / 304832 (50.1030%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136156 / 272288 (50.0044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86371-&gt;48632</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194916 / 389056 (50.0997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134558 / 269088 (50.0052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70800-&gt;62844</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251799 / 502752 (50.0841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178871 / 357152 (50.0826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68232-&gt;76083</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273919 / 545856 (50.1815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179166 / 359080 (49.8958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64525-&gt;60059</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240260 / 480472 (50.0050%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134244 / 268504 (49.9970%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85399-&gt;78781</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314958 / 630248 (49.9737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217401 / 433944 (50.0989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72793-&gt;95032</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291375 / 582344 (50.0349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219406 / 439080 (49.9695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67437-&gt;87051</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269353 / 539496 (49.9268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214297 / 428536 (50.0068%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83618-&gt;93803</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334604 / 668944 (50.0197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245158 / 490424 (49.9890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62039-&gt;49591</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198141 / 396728 (49.9438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147877 / 295208 (50.0925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58840-&gt;92818</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235363 / 470720 (50.0006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152316 / 304448 (50.0302%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60758-&gt;92035</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243211 / 486064 (50.0368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159278 / 318704 (49.9768%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38691-&gt;55926</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154684 / 309528 (49.9742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112703 / 225240 (50.0368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66045-&gt;76979</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263986 / 528360 (49.9633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185253 / 371048 (49.9270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69349-&gt;44610</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178132 / 356880 (49.9137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112877 / 225168 (50.1301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86698-&gt;44337</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177052 / 354696 (49.9165%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128397 / 256744 (50.0097%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76120-&gt;75335</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301988 / 602680 (50.1075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218417 / 434984 (50.2127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67101-&gt;60731</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242954 / 485848 (50.0062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141538 / 282408 (50.1183%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63179-&gt;66305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252270 / 505432 (49.9118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161227 / 322248 (50.0320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71362-&gt;78619</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285108 / 570896 (49.9404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189693 / 379888 (49.9339%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67972-&gt;63343</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252762 / 506744 (49.8796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183428 / 366792 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42541-&gt;64422</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169809 / 340328 (49.8957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107995 / 216696 (49.8371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60643-&gt;83581</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242326 / 485144 (49.9493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177746 / 355848 (49.9500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77021-&gt;39614</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158282 / 316912 (49.9451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100452 / 200048 (50.2139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65143-&gt;50972</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203429 / 407776 (49.8874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119324 / 239120 (49.9013%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53657-&gt;65325</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214582 / 429256 (49.9893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138045 / 276632 (49.9020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65225-&gt;70281</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261066 / 521800 (50.0318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150962 / 301336 (50.0976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66652-&gt;72349</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266847 / 533216 (50.0448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165861 / 332712 (49.8512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49756-&gt;51001</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198863 / 398048 (49.9596%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116617 / 233000 (50.0502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90551-&gt;84092</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336695 / 672736 (50.0486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236134 / 472656 (49.9590%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79106-&gt;61269</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244694 / 490152 (49.9221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149568 / 299880 (49.8760%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74492-&gt;51482</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206162 / 411856 (50.0568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127808 / 255584 (50.0063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68555-&gt;83464</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274117 / 548440 (49.9812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222517 / 445640 (49.9320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92960-&gt;67194</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268206 / 537552 (49.8940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169572 / 338528 (50.0910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74425-&gt;79273</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297560 / 595400 (49.9765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223342 / 447576 (49.9004%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58135-&gt;69687</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232478 / 465080 (49.9867%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162120 / 323400 (50.1299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47468-&gt;79665</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190146 / 379744 (50.0722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128071 / 255456 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82833-&gt;72490</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289226 / 579920 (49.8734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163501 / 326576 (50.0652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66878-&gt;60889</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243470 / 487112 (49.9823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146689 / 293208 (50.0290%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65496-&gt;79247</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261172 / 523968 (49.8450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186497 / 373504 (49.9317%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67077-&gt;58624</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234273 / 468992 (49.9525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155548 / 310928 (50.0270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63654-&gt;60465</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242543 / 483720 (50.1412%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164022 / 328280 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63344-&gt;77559</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252924 / 506752 (49.9108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152105 / 304656 (49.9268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55444-&gt;69382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221652 / 443552 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129102 / 258128 (50.0147%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37765-&gt;64668</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151246 / 302120 (50.0616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101914 / 204536 (49.8269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65082-&gt;84113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260170 / 520656 (49.9697%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198965 / 398240 (49.9611%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18, 20-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99212-&gt;42951</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172092 / 343608 (50.0838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134490 / 268472 (50.0946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72466-&gt;49703</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198586 / 397624 (49.9432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143177 / 285752 (50.1053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42934-&gt;82186</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171775 / 343472 (50.0114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110236 / 220816 (49.9221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83334-&gt;73671</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295049 / 589368 (50.0619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207808 / 415800 (49.9779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61176-&gt;60611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242084 / 484888 (49.9258%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151613 / 303296 (49.9885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89877-&gt;44939</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179690 / 359512 (49.9816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123612 / 247112 (50.0227%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65700-&gt;57196</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228517 / 457568 (49.9416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149040 / 297536 (50.0914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65865-&gt;57142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228778 / 457136 (50.0459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165791 / 331528 (50.0081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57495-&gt;60992</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230296 / 459960 (50.0687%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172455 / 344584 (50.0473%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98110-&gt;61161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244190 / 489288 (49.9072%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203405 / 407064 (49.9688%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69739-&gt;86278</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278764 / 557912 (49.9656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204409 / 409032 (49.9738%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85756-&gt;50493</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202452 / 403944 (50.1188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151160 / 303368 (49.8273%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84499-&gt;68089</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271922 / 544712 (49.9203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217423 / 434552 (50.0338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73727-&gt;78991</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294873 / 589816 (49.9941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195384 / 389800 (50.1242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48620-&gt;54891</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194805 / 388960 (50.0836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100370 / 200688 (50.0130%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55902-&gt;90886</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223410 / 447216 (49.9557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176504 / 353376 (49.9479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52997-&gt;60128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212412 / 423976 (50.1000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139622 / 278536 (50.1271%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51220-&gt;81907</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204683 / 409760 (49.9519%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162190 / 325216 (49.8715%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77015-&gt;60157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241245 / 481256 (50.1282%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175152 / 350248 (50.0080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-2, 4-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63945-&gt;75925</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256552 / 511560 (50.1509%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144910 / 290728 (49.8438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55871-&gt;70988</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223815 / 446968 (50.0741%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148539 / 297928 (49.8573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82821-&gt;39219</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156416 / 313752 (49.8534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121120 / 241704 (50.1109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79242-&gt;69507</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278363 / 556056 (50.0602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194169 / 389160 (49.8944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59575-&gt;89898</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238665 / 476600 (50.0766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173461 / 346296 (50.0904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49940-&gt;88340</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199901 / 399520 (50.0353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124920 / 249536 (50.0609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71691-&gt;50949</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203712 / 407592 (49.9794%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150207 / 300152 (50.0436%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55973-&gt;63131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223720 / 447784 (49.9616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157627 / 315032 (50.0352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42387-&gt;47948</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169512 / 339096 (49.9894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108831 / 217944 (49.9353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41110-&gt;53662</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164271 / 328880 (49.9486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111317 / 222352 (50.0634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84801-&gt;93133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339748 / 678408 (50.0802%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265790 / 532072 (49.9538%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46473-&gt;70982</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185816 / 371784 (49.9796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138034 / 276264 (49.9645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69522-&gt;58148</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232410 / 465184 (49.9609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178296 / 356912 (49.9552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54724-&gt;71120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219352 / 437792 (50.1042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111326 / 222704 (49.9883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79737-&gt;51338</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205505 / 410704 (50.0373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144734 / 289472 (49.9993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54069-&gt;54461</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216144 / 432552 (49.9695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152598 / 305016 (50.0295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71843-&gt;65971</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264160 / 527768 (50.0523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195092 / 389784 (50.0513%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48075-&gt;70337</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191930 / 384600 (49.9038%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134111 / 267832 (50.0728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61798-&gt;78352</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247628 / 494384 (50.0882%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174486 / 348480 (50.0706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58418-&gt;47307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189152 / 378456 (49.9799%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146835 / 294072 (49.9316%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61735-&gt;36099</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144063 / 288792 (49.8847%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105761 / 211544 (49.9948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66342-&gt;91826</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265327 / 530736 (49.9923%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200685 / 401008 (50.0451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42003-&gt;53502</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167924 / 336024 (49.9738%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110456 / 220392 (50.1180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69480-&gt;59545</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238063 / 476360 (49.9754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168422 / 336056 (50.1172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53581-&gt;68404</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213902 / 428648 (49.9016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143409 / 285912 (50.1584%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54939-&gt;83636</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219667 / 439512 (49.9798%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200697 / 402168 (49.9038%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79740-&gt;48647</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194750 / 389176 (50.0416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128511 / 257240 (49.9576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70177-&gt;85976</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280717 / 561416 (50.0016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187009 / 374024 (49.9992%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68724-&gt;47713</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191035 / 381704 (50.0479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125441 / 250456 (50.0850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80169-&gt;54131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216400 / 433048 (49.9714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145718 / 291176 (50.0446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41281-&gt;77585</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164993 / 330248 (49.9603%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105349 / 210664 (50.0081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52239-&gt;70785</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209025 / 417912 (50.0165%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113886 / 228040 (49.9412%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55383-&gt;89882</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221018 / 443064 (49.8840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163967 / 327064 (50.1330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77879-&gt;73676</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294949 / 589408 (50.0416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191162 / 381928 (50.0518%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49385-&gt;67434</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197325 / 395080 (49.9456%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146593 / 293368 (49.9690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73940-&gt;39775</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158429 / 318200 (49.7891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106465 / 213800 (49.7965%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78345-&gt;53562</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214265 / 428496 (50.0040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143255 / 286528 (49.9969%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49228-&gt;46291</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184752 / 370328 (49.8887%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122658 / 245912 (49.8788%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52881-&gt;52037</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207765 / 416296 (49.9080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107226 / 214152 (50.0700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41555-&gt;40473</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161287 / 323784 (49.8131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91559 / 182888 (50.0629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72219-&gt;59543</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237910 / 476344 (49.9450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177565 / 355544 (49.9418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81318-&gt;84478</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325304 / 650544 (50.0049%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224955 / 450064 (49.9829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40818-&gt;54788</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163428 / 326544 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137016 / 274240 (49.9621%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51292-&gt;77679</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205618 / 410336 (50.1097%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162635 / 326000 (49.8880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78706-&gt;78710</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315231 / 629648 (50.0646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201720 / 403568 (49.9841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70223-&gt;64673</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258688 / 517384 (49.9992%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185482 / 371864 (49.8790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51926-&gt;73997</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207391 / 415408 (49.9247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147112 / 294416 (49.9674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73405-&gt;62900</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251404 / 503200 (49.9610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182933 / 365512 (50.0484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46236-&gt;54234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184688 / 369888 (49.9308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135815 / 272784 (49.7885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54962-&gt;57031</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219076 / 439696 (49.8244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154117 / 308368 (49.9783%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59433-&gt;66736</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237778 / 475464 (50.0097%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175772 / 351976 (49.9386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74092-&gt;54813</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218907 / 438504 (49.9213%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163878 / 328744 (49.8497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68638-&gt;57841</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230830 / 462728 (49.8846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177782 / 355032 (50.0749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42126-&gt;86719</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168228 / 337008 (49.9181%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136423 / 272224 (50.1142%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73790-&gt;45450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181517 / 363600 (49.9222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106689 / 213264 (50.0267%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44809-&gt;73528</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178646 / 358472 (49.8354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162806 / 325064 (50.0843%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62839-&gt;50530</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201953 / 404240 (49.9587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157781 / 315136 (50.0676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71528-&gt;55622</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222615 / 444976 (50.0285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181469 / 363712 (49.8936%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75902-&gt;58030</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232066 / 464240 (49.9884%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143325 / 287312 (49.8848%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49224-&gt;43679</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174674 / 349432 (49.9880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105537 / 211608 (49.8738%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64195-&gt;80382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257287 / 513560 (50.0987%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171605 / 343528 (49.9537%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43685-&gt;45668</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174620 / 349480 (49.9657%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128365 / 256984 (49.9506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63689-&gt;87759</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254456 / 509512 (49.9411%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210390 / 420648 (50.0157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53773-&gt;49184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196579 / 393472 (49.9601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143449 / 287976 (49.8128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77635-&gt;73817</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295757 / 590536 (50.0828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213521 / 426312 (50.0856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74156-&gt;61152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244763 / 489216 (50.0317%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156872 / 313616 (50.0204%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89556-&gt;53574</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214269 / 428592 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151414 / 302656 (50.0284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66287-&gt;60270</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241317 / 482160 (50.0492%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161513 / 323328 (49.9533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-2, 4-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70829-&gt;89946</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283386 / 566632 (50.0124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186967 / 373240 (50.0930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53700-&gt;68138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215081 / 429600 (50.0654%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128093 / 256160 (50.0051%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85853-&gt;64822</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259408 / 518576 (50.0231%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183227 / 366192 (50.0358%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63540-&gt;73370</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253503 / 508320 (49.8708%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187689 / 375040 (50.0451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53116-&gt;57201</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212501 / 424928 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151600 / 302960 (50.0396%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37958-&gt;77417</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151776 / 303664 (49.9816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101824 / 203632 (50.0039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78381-&gt;74648</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297976 / 597184 (49.8968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203720 / 408016 (49.9294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71673-&gt;96087</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286595 / 573384 (49.9831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212165 / 423992 (50.0399%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93568-&gt;83911</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336638 / 671288 (50.1481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254595 / 508600 (50.0580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70557-&gt;78952</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282938 / 564456 (50.1258%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191961 / 384232 (49.9597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79144-&gt;55383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221024 / 443064 (49.8853%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146007 / 291896 (50.0202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52647-&gt;87205</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210696 / 421176 (50.0256%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155026 / 310152 (49.9839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45222-&gt;56879</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180840 / 361776 (49.9867%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136496 / 273328 (49.9385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51877-&gt;66264</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207853 / 415016 (50.0831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136191 / 272392 (49.9982%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91934-&gt;47533</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189646 / 380264 (49.8722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163534 / 327656 (49.9103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44042-&gt;72968</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176522 / 352336 (50.1005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149838 / 298656 (50.1708%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38568-&gt;33747</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134888 / 269976 (49.9630%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96586 / 192888 (50.0736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72222-&gt;75751</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289381 / 577776 (50.0853%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179343 / 357952 (50.1025%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75828-&gt;53851</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215160 / 430808 (49.9434%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171945 / 343768 (50.0177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82308-&gt;73310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293198 / 586480 (49.9928%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172740 / 346320 (49.8787%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63072-&gt;66655</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252461 / 504576 (50.0343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162656 / 325640 (49.9496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70655-&gt;49154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196923 / 393232 (50.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125758 / 251648 (49.9738%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61701-&gt;64180</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247104 / 493608 (50.0608%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169977 / 340336 (49.9439%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63908-&gt;75023</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255539 / 511264 (49.9818%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156269 / 311920 (50.0991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56724-&gt;58542</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226553 / 453792 (49.9244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137548 / 274880 (50.0393%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71673-&gt;63121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252819 / 504968 (50.0663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151951 / 304568 (49.8907%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66385-&gt;65065</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260197 / 520520 (49.9879%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177194 / 354184 (50.0288%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75445-&gt;43013</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172136 / 344104 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137405 / 275544 (49.8668%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75236-&gt;54078</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215881 / 432624 (49.9004%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128105 / 255648 (50.1099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41883-&gt;67108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167524 / 335064 (49.9976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116550 / 233384 (49.9392%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-9, 11-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72900-&gt;65770</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263333 / 526160 (50.0481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187776 / 375680 (49.9830%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70611-&gt;38851</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155253 / 310808 (49.9514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116022 / 231768 (50.0595%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75750-&gt;78484</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302941 / 606000 (49.9903%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205420 / 410976 (49.9835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60481-&gt;56625</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226082 / 453000 (49.9077%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125040 / 250056 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70609-&gt;41478</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165274 / 331824 (49.8077%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112735 / 226000 (49.8827%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44455-&gt;62463</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177851 / 355640 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107043 / 214696 (49.8579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71778-&gt;60341</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242025 / 482728 (50.1369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162713 / 325496 (49.9892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47353-&gt;89798</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189453 / 378824 (50.0108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144881 / 289384 (50.0653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62692-&gt;73720</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251274 / 501536 (50.1009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170005 / 341008 (49.8537%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53044-&gt;70874</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211747 / 424352 (49.8989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110357 / 220272 (50.1003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59797-&gt;44564</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179036 / 356512 (50.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137191 / 274288 (50.0171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62463-&gt;72121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249693 / 499704 (49.9682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172832 / 346168 (49.9272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71926-&gt;65308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261479 / 522464 (50.0473%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178544 / 357552 (49.9351%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54777-&gt;88949</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219574 / 438216 (50.1063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167577 / 334984 (50.0254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82894-&gt;47008</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188070 / 376064 (50.0101%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121016 / 242176 (49.9703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78333-&gt;65049</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260353 / 520392 (50.0302%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179642 / 359864 (49.9194%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93046-&gt;66357</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265462 / 530856 (50.0064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200243 / 400632 (49.9818%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84977-&gt;53562</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213678 / 428496 (49.8670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175788 / 351840 (49.9625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61539-&gt;86003</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246214 / 492312 (50.0118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193095 / 386168 (50.0028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68460-&gt;77028</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274235 / 547680 (50.0721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198366 / 396496 (50.0298%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60146-&gt;62173</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240922 / 481168 (50.0702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177658 / 355600 (49.9601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75542-&gt;83641</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302011 / 604336 (49.9740%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194576 / 388816 (50.0432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77648-&gt;67288</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269217 / 538304 (50.0121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187165 / 374400 (49.9907%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49364-&gt;65243</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196726 / 394912 (49.8151%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146650 / 293408 (49.9816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69137-&gt;76598</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276321 / 553096 (49.9590%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192564 / 384408 (50.0937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63982-&gt;80393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256213 / 511856 (50.0557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180929 / 361664 (50.0268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62173-&gt;62850</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248505 / 497384 (49.9624%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163218 / 326128 (50.0472%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45084-&gt;67003</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180457 / 360672 (50.0335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114591 / 229392 (49.9542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75717-&gt;52875</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211401 / 423000 (49.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146111 / 291304 (50.1576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47904-&gt;69311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191817 / 383232 (50.0524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145884 / 291808 (49.9931%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85222-&gt;43211</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172422 / 345688 (49.8779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119226 / 238104 (50.0731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69632-&gt;85358</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278943 / 557056 (50.0745%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203537 / 406896 (50.0219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57175-&gt;54551</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218355 / 436408 (50.0346%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144739 / 289816 (49.9417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-16, 18-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42821-&gt;84689</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171334 / 342568 (50.0146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122680 / 245208 (50.0310%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37030-&gt;87883</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147898 / 296240 (49.9251%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114064 / 228112 (50.0035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76044-&gt;51118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204261 / 408944 (49.9484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130798 / 261744 (49.9717%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76148-&gt;59244</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237374 / 473952 (50.0840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186186 / 372288 (50.0113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-11, 13-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59859-&gt;91806</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239607 / 478872 (50.0357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168513 / 336696 (50.0490%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56799-&gt;40990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164226 / 327920 (50.0811%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114178 / 228128 (50.0500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70213-&gt;59468</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237347 / 475744 (49.8896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177811 / 355984 (49.9492%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84745-&gt;45643</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183098 / 365144 (50.1441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136180 / 271624 (50.1355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75746-&gt;49790</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199049 / 398320 (49.9721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132409 / 264784 (50.0064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73727-&gt;28213</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112592 / 225704 (49.8848%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105324 / 210568 (50.0190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68257-&gt;57626</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230587 / 461008 (50.0180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135936 / 271760 (50.0206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52825-&gt;72665</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211643 / 422600 (50.0812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159023 / 317096 (50.1498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61212-&gt;85312</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244954 / 489696 (50.0216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159347 / 319072 (49.9408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85074-&gt;68200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272787 / 545600 (49.9976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196565 / 393632 (49.9362%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56743-&gt;48397</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193532 / 387176 (49.9855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134673 / 268856 (50.0911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53957-&gt;47528</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189663 / 380224 (49.8819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143263 / 286448 (50.0136%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52087-&gt;83722</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208777 / 416696 (50.1030%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146688 / 293736 (49.9387%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55258-&gt;72763</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220415 / 442064 (49.8604%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159034 / 318688 (49.9027%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73824-&gt;73582</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293933 / 588656 (49.9329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195306 / 390720 (49.9862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49031-&gt;82751</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195906 / 392248 (49.9444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155448 / 310744 (50.0245%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53330-&gt;82371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213420 / 426640 (50.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128540 / 257504 (49.9177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55161-&gt;60986</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220344 / 441288 (49.9320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143297 / 286880 (49.9502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67288-&gt;77798</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269098 / 538304 (49.9900%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201040 / 401312 (50.0957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60139-&gt;50052</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200164 / 400416 (49.9890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164544 / 328560 (50.0804%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59360-&gt;82719</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237113 / 474880 (49.9311%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171674 / 343824 (49.9308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80187-&gt;80392</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320628 / 641496 (49.9813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255409 / 510576 (50.0237%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81618-&gt;58994</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236314 / 471952 (50.0716%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178025 / 355824 (50.0318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56171-&gt;53350</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213474 / 426800 (50.0173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124087 / 247888 (50.0577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67451-&gt;60536</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242426 / 484288 (50.0582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138368 / 276544 (50.0347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40348-&gt;46081</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160934 / 322784 (49.8581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109401 / 219296 (49.8874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81576-&gt;51013</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203834 / 408104 (49.9466%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155136 / 310472 (49.9678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56255-&gt;64788</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224920 / 450040 (49.9778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145078 / 291192 (49.8221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83807-&gt;70709</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283288 / 565672 (50.0799%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208924 / 417576 (50.0326%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61402-&gt;85429</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244297 / 491216 (49.7331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170693 / 341600 (49.9687%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48486-&gt;47507</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190180 / 380056 (50.0400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114809 / 229192 (50.0929%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82457-&gt;42175</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169250 / 337400 (50.1630%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143166 / 287304 (49.8308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62759-&gt;69110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251106 / 502072 (50.0139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175750 / 351464 (50.0051%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79605-&gt;72889</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292026 / 583112 (50.0806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216499 / 432648 (50.0404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55885-&gt;65643</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223007 / 447080 (49.8808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149243 / 298408 (50.0131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41114-&gt;72393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164217 / 328912 (49.9273%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101886 / 203616 (50.0383%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48178-&gt;41318</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165872 / 330544 (50.1815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100301 / 200320 (50.0704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85784-&gt;76292</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304710 / 610336 (49.9250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231391 / 462784 (49.9998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80529-&gt;92455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321821 / 644232 (49.9542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233731 / 467080 (50.0409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55526-&gt;60808</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221896 / 444208 (49.9532%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155032 / 309712 (50.0568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64563-&gt;46706</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187181 / 373648 (50.0955%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135784 / 271232 (50.0619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39109-&gt;45946</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156326 / 312872 (49.9648%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111940 / 223880 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66728-&gt;41718</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166800 / 333744 (49.9784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117019 / 234096 (49.9876%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65316-&gt;63952</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255695 / 511616 (49.9779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141272 / 281872 (50.1192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46250-&gt;89488</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185229 / 370000 (50.0619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150855 / 302128 (49.9308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91686-&gt;69215</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276583 / 553720 (49.9500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215575 / 430920 (50.0267%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72702-&gt;40415</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161468 / 323320 (49.9406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124267 / 248360 (50.0350%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77360-&gt;68025</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271752 / 544200 (49.9361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183107 / 366064 (50.0205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74464-&gt;68355</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273619 / 546840 (50.0364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173397 / 347144 (49.9496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43325-&gt;43287</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173196 / 346296 (50.0139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111324 / 223448 (49.8210%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75108-&gt;58419</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233881 / 467352 (50.0439%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182417 / 365128 (49.9597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40519-&gt;60394</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161834 / 324152 (49.9253%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141404 / 283128 (49.9435%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81364-&gt;54304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216966 / 434432 (49.9425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179814 / 359984 (49.9506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63539-&gt;84299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254170 / 508312 (50.0028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153863 / 307752 (49.9958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69539-&gt;58579</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234127 / 468632 (49.9597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157527 / 314056 (50.1589%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60569-&gt;44107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176146 / 352856 (49.9201%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143686 / 286632 (50.1291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72573-&gt;70330</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281333 / 562640 (50.0023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180734 / 360824 (50.0892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66557-&gt;82714</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266303 / 532456 (50.0141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203415 / 407368 (49.9340%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56379-&gt;70751</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225228 / 451032 (49.9361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169377 / 338872 (49.9826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42262-&gt;79353</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168516 / 338096 (49.8426%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109916 / 220448 (49.8603%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30909-&gt;51628</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123373 / 247272 (49.8936%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95844 / 191480 (50.0543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69888-&gt;76254</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279818 / 559104 (50.0476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171543 / 342480 (50.0885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103318-&gt;67487</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269905 / 539896 (49.9920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236135 / 472200 (50.0074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95364-&gt;85450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341741 / 683600 (49.9914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233567 / 467264 (49.9861%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89113-&gt;68518</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274900 / 548144 (50.1511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205575 / 411008 (50.0173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53444-&gt;55924</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213768 / 427552 (49.9981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131360 / 262080 (50.1221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-5, 7-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64670-&gt;76135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258812 / 517360 (50.0255%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185866 / 370608 (50.1516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64478-&gt;98825</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257721 / 515824 (49.9630%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194777 / 389088 (50.0599%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55173-&gt;67239</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220827 / 441384 (50.0306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181166 / 363512 (49.8377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82572-&gt;75232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301181 / 601856 (50.0420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198611 / 397376 (49.9806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61107-&gt;61685</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244574 / 488856 (50.0299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157491 / 315048 (49.9895%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52706-&gt;44169</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176643 / 353352 (49.9907%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126775 / 252920 (50.1245%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84087-&gt;65633</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262422 / 525064 (49.9791%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171480 / 343016 (49.9918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63389-&gt;69165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253314 / 507112 (49.9523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158100 / 316600 (49.9368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42697-&gt;58238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170989 / 341576 (50.0588%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122370 / 245208 (49.9046%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66434-&gt;72302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265927 / 531472 (50.0359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154230 / 308944 (49.9217%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73068-&gt;79420</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292675 / 584544 (50.0689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200691 / 401760 (49.9530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71225-&gt;64603</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258872 / 516824 (50.0890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201436 / 403592 (49.9108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63309-&gt;69971</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253088 / 506472 (49.9708%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157483 / 314456 (50.0811%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65593-&gt;67488</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262018 / 524744 (49.9325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192400 / 384856 (49.9927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40849-&gt;68178</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163435 / 326792 (50.0119%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95521 / 191080 (49.9901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55352-&gt;39847</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159297 / 318776 (49.9715%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119475 / 239512 (49.8827%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81762-&gt;96475</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327155 / 654096 (50.0164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236283 / 472304 (50.0277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42129-&gt;48071</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168576 / 337032 (50.0178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115688 / 231192 (50.0398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56260-&gt;59434</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225137 / 450080 (50.0216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155704 / 311584 (49.9718%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73453-&gt;77975</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293939 / 587624 (50.0216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196054 / 392776 (49.9150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69284-&gt;61187</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245077 / 489496 (50.0672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161004 / 321464 (50.0846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81493-&gt;88472</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326039 / 651944 (50.0103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211715 / 422440 (50.1172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72870-&gt;45620</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182227 / 364960 (49.9307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143842 / 288384 (49.8786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80497-&gt;83654</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321846 / 643976 (49.9779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212625 / 425520 (49.9683%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68394-&gt;77762</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273597 / 547152 (50.0038%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185842 / 371376 (50.0415%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56848-&gt;71979</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227808 / 454784 (50.0915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174945 / 349760 (50.0186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85120-&gt;51710</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206397 / 413680 (49.8929%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135068 / 270112 (50.0044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71501-&gt;60348</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241534 / 482784 (50.0294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151946 / 303776 (50.0191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71797-&gt;59377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237503 / 475016 (49.9989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172683 / 344392 (50.1414%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51713-&gt;78181</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206512 / 413704 (49.9178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134159 / 268008 (50.0578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87906-&gt;76504</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306608 / 612032 (50.0967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203491 / 406768 (50.0263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75549-&gt;64675</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258759 / 517400 (50.0114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185854 / 371912 (49.9726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48977-&gt;98936</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195811 / 391816 (49.9752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136494 / 272936 (50.0095%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97918-&gt;46116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184954 / 368928 (50.1328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160595 / 320400 (50.1233%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58474-&gt;53621</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214853 / 428968 (50.0860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153626 / 308824 (49.7455%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78516-&gt;92381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313425 / 628128 (49.8983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230684 / 460688 (50.0738%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">2-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69041-&gt;73692</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276452 / 552328 (50.0521%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158721 / 317816 (49.9412%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71746-&gt;63597</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254511 / 508776 (50.0242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170611 / 341336 (49.9833%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59295-&gt;72440</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237393 / 474360 (50.0449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196329 / 393048 (49.9504%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61176-&gt;56570</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226300 / 452560 (50.0044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119089 / 238480 (49.9367%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84482-&gt;75495</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301746 / 603960 (49.9613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211523 / 423432 (49.9544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40401-&gt;64196</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161557 / 323208 (49.9855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117624 / 234872 (50.0800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53358-&gt;69481</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213259 / 426864 (49.9595%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148520 / 296768 (50.0458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75034-&gt;83211</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299281 / 600272 (49.8576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195735 / 390440 (50.1319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86630-&gt;51463</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205205 / 411704 (49.8428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180210 / 360168 (50.0350%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63416-&gt;75553</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253775 / 507328 (50.0219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192220 / 383536 (50.1179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73253-&gt;56649</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226663 / 453192 (50.0148%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137165 / 274408 (49.9858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69405-&gt;67668</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270864 / 541344 (50.0355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180444 / 360800 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84985-&gt;79680</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318326 / 637440 (49.9382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240889 / 481984 (49.9786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75657-&gt;84766</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302710 / 605256 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193217 / 386104 (50.0427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78251-&gt;62793</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251593 / 502344 (50.0838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199606 / 398744 (50.0587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78313-&gt;86070</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313144 / 626504 (49.9828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220159 / 439544 (50.0880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72617-&gt;59593</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238406 / 476744 (50.0071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160568 / 321080 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82485-&gt;57449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230303 / 459592 (50.1103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170537 / 341560 (49.9289%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79684-&gt;57645</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230426 / 461160 (49.9666%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149508 / 299432 (49.9305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82671-&gt;69297</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277236 / 554376 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182132 / 364232 (50.0044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89890-&gt;63717</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254368 / 509736 (49.9019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198693 / 396760 (50.0789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76402-&gt;65378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261410 / 523024 (49.9805%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183328 / 366736 (49.9891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59026-&gt;75450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236157 / 472208 (50.0112%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162957 / 326000 (49.9868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77841-&gt;62356</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249391 / 498848 (49.9934%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140480 / 280512 (50.0799%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63265-&gt;88452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253220 / 506120 (50.0316%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172677 / 346088 (49.8940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81667-&gt;76671</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307197 / 613368 (50.0836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222728 / 445784 (49.9632%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47081-&gt;55637</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188089 / 376648 (49.9376%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141391 / 283784 (49.8235%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77618-&gt;52151</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209105 / 417208 (50.1201%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160224 / 320168 (50.0437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43020-&gt;52968</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172272 / 344160 (50.0558%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133022 / 265840 (50.0384%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68429-&gt;51767</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206851 / 414136 (49.9476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145749 / 291160 (50.0580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82836-&gt;61006</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244417 / 488048 (50.0805%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157929 / 316496 (49.8992%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55952-&gt;62937</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223812 / 447616 (50.0009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170510 / 340752 (50.0393%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53812-&gt;74126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215424 / 430496 (50.0409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159115 / 318720 (49.9231%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68027-&gt;75568</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271804 / 544216 (49.9441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178392 / 356976 (49.9731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-15, 17-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90909-&gt;56195</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224610 / 449560 (49.9622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156497 / 312200 (50.1272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61140-&gt;59587</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237962 / 476696 (49.9190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184452 / 369528 (49.9156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62411-&gt;81062</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248747 / 499288 (49.8203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179269 / 357992 (50.0763%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55936-&gt;89337</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224090 / 447488 (50.0773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173264 / 346352 (50.0254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65969-&gt;53225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213223 / 425800 (50.0759%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126655 / 253496 (49.9633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47585-&gt;87932</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190550 / 380680 (50.0552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149071 / 297704 (50.0736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74883-&gt;76287</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299417 / 599064 (49.9808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190942 / 382664 (49.8981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95959-&gt;90393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361315 / 723144 (49.9645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266736 / 534440 (49.9094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82087-&gt;89340</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">328133 / 656696 (49.9673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239656 / 479160 (50.0159%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67791-&gt;82738</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270802 / 542328 (49.9333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175047 / 351064 (49.8618%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90609-&gt;55467</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221748 / 443736 (49.9730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149890 / 300264 (49.9194%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36571-&gt;62017</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146462 / 292568 (50.0608%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117831 / 235832 (49.9640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88491-&gt;80378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321438 / 643024 (49.9885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173750 / 348440 (49.8651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70255-&gt;85651</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280469 / 562040 (49.9020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203962 / 407224 (50.0859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-7, 9-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78363-&gt;69690</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278588 / 557520 (49.9691%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204832 / 409360 (50.0371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53195-&gt;74298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212562 / 425560 (49.9488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146906 / 293464 (50.0593%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64136-&gt;75112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256579 / 513088 (50.0068%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218678 / 437200 (50.0178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-8, 10-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51631-&gt;59442</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206209 / 413048 (49.9237%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123714 / 247720 (49.9411%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73154-&gt;47971</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192325 / 383768 (50.1149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135246 / 271208 (49.8680%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98253-&gt;58656</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234527 / 469248 (49.9793%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187654 / 374144 (50.1556%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53041-&gt;82082</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212747 / 424328 (50.1374%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150481 / 301016 (49.9910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64120-&gt;48749</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195448 / 389992 (50.1159%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120178 / 239800 (50.1159%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63467-&gt;68365</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253424 / 507736 (49.9126%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195782 / 392360 (49.8986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54674-&gt;54263</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217881 / 434104 (50.1910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146652 / 293256 (50.0082%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66223-&gt;51175</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204247 / 409400 (49.8894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150767 / 302584 (49.8265%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90777-&gt;85482</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">342290 / 683856 (50.0529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243762 / 487424 (50.0103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82310-&gt;64400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256908 / 515200 (49.8657%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203373 / 407136 (49.9521%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45028-&gt;48125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179800 / 360224 (49.9134%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132286 / 264952 (49.9283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90254-&gt;56636</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226455 / 453088 (49.9804%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165476 / 330144 (50.1224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81302-&gt;51141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205205 / 409128 (50.1567%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149270 / 298872 (49.9445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80081-&gt;43709</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175224 / 349672 (50.1110%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154917 / 309992 (49.9745%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52188-&gt;82933</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208697 / 417504 (49.9868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154123 / 308192 (50.0088%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50569-&gt;71386</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202070 / 404552 (49.9491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161797 / 323032 (50.0870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68255-&gt;75931</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273090 / 546040 (50.0128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184553 / 370520 (49.8092%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89780-&gt;81515</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326212 / 652120 (50.0233%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248086 / 496392 (49.9778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69378-&gt;72678</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277815 / 555024 (50.0546%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212166 / 423904 (50.0505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45753-&gt;56751</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183124 / 366024 (50.0306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111947 / 223560 (50.0747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89631-&gt;52411</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209850 / 419288 (50.0491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138420 / 277080 (49.9567%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40133-&gt;81477</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160657 / 321064 (50.0389%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139169 / 278664 (49.9415%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63152-&gt;95396</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252921 / 505216 (50.0620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199409 / 399472 (49.9181%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48099-&gt;81380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192266 / 384792 (49.9662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132809 / 265256 (50.0682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65270-&gt;78172</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261624 / 522160 (50.1042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185233 / 370768 (49.9593%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75683-&gt;47360</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189807 / 378880 (50.0969%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147938 / 295120 (50.1281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86987-&gt;71969</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287729 / 575752 (49.9745%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233669 / 468216 (49.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-5, 7-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55157-&gt;58538</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220571 / 441256 (49.9871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176057 / 352352 (49.9662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89592-&gt;72110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288824 / 576880 (50.0666%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221334 / 442928 (49.9706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69999-&gt;37697</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151076 / 301576 (50.0955%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104681 / 209544 (49.9566%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51439-&gt;79384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205829 / 411512 (50.0177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146058 / 292216 (49.9829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-2, 4-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54737-&gt;75404</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218795 / 437896 (49.9651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143611 / 287160 (50.0108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59449-&gt;59135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236793 / 473080 (50.0535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143239 / 286200 (50.0486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72959-&gt;46386</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185442 / 371088 (49.9725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132000 / 263568 (50.0820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83293-&gt;50434</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201283 / 403472 (49.8877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136764 / 273904 (49.9314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49033-&gt;73452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195749 / 392264 (49.9024%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146333 / 292920 (49.9566%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61494-&gt;41556</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166134 / 332448 (49.9729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116884 / 233904 (49.9709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62728-&gt;36530</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146811 / 292240 (50.2364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109169 / 217872 (50.1069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55021-&gt;59816</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219808 / 440168 (49.9373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140804 / 280864 (50.1324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67185-&gt;83783</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269648 / 537480 (50.1689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177823 / 355816 (49.9761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25, 27-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88354-&gt;52855</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211851 / 422840 (50.1019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175014 / 349784 (50.0349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104530-&gt;37627</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150851 / 301016 (50.1139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106362 / 213544 (49.8080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53850-&gt;49485</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198016 / 395880 (50.0192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130112 / 260368 (49.9723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58960-&gt;81837</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236133 / 471680 (50.0621%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167626 / 335952 (49.8958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56749-&gt;83027</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226865 / 453992 (49.9711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173119 / 345928 (50.0448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69512-&gt;57015</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228118 / 456120 (50.0127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116135 / 233240 (49.7921%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51336-&gt;49470</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197521 / 395760 (49.9093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131607 / 263328 (49.9784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47629-&gt;76843</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190583 / 381032 (50.0176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163767 / 326952 (50.0890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75327-&gt;60354</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241317 / 482832 (49.9795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164596 / 328672 (50.0791%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39888-&gt;61822</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159226 / 319104 (49.8978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94544 / 188976 (50.0296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90796-&gt;67886</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271434 / 543088 (49.9797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213542 / 426864 (50.0258%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65819-&gt;92458</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263158 / 526552 (49.9776%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198389 / 396168 (50.0770%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64809-&gt;57543</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230718 / 460344 (50.1186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156364 / 312328 (50.0640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70434-&gt;64652</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257723 / 517216 (49.8289%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194240 / 388672 (49.9753%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84569-&gt;79556</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318164 / 636448 (49.9906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222604 / 444936 (50.0306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58087-&gt;74524</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232073 / 464696 (49.9408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131251 / 263736 (49.7661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85715-&gt;89292</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">342573 / 685720 (49.9581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236682 / 473512 (49.9844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75114-&gt;44191</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176715 / 353528 (49.9861%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123020 / 245864 (50.0358%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64402-&gt;67615</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257538 / 515216 (49.9864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148135 / 296776 (49.9148%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63828-&gt;70123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254911 / 510624 (49.9215%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174704 / 349424 (49.9977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52118-&gt;62387</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208451 / 416944 (49.9950%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135762 / 271216 (50.0568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78583-&gt;76173</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305371 / 609384 (50.1114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199600 / 398904 (50.0371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70155-&gt;50074</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200841 / 400592 (50.1360%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144402 / 288960 (49.9730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53841-&gt;76181</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215514 / 430728 (50.0348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129021 / 257976 (50.0128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42687-&gt;51096</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170501 / 341496 (49.9277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127872 / 255720 (50.0047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65404-&gt;63512</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254424 / 508096 (50.0740%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167662 / 335424 (49.9851%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60830-&gt;68136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243266 / 486640 (49.9889%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157150 / 314304 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54213-&gt;52141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208777 / 417128 (50.0511%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140797 / 281928 (49.9408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-15, 17-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49094-&gt;74230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196224 / 392752 (49.9613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169586 / 338480 (50.1022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64391-&gt;44389</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177475 / 355112 (49.9772%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136689 / 273016 (50.0663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49400-&gt;67855</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197902 / 395200 (50.0764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146808 / 293968 (49.9401%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68932-&gt;82555</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275683 / 551456 (49.9918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191129 / 382880 (49.9188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72912-&gt;43761</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174856 / 350088 (49.9463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121245 / 242744 (49.9477%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53749-&gt;70634</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214791 / 429992 (49.9523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146398 / 292680 (50.0198%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53997-&gt;48897</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195801 / 391176 (50.0545%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103112 / 206568 (49.9167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81298-&gt;56969</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228066 / 455752 (50.0417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172882 / 347272 (49.7829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82827-&gt;46009</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184169 / 368072 (50.0361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141311 / 282392 (50.0407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47547-&gt;57724</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190065 / 380376 (49.9677%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147196 / 294728 (49.9430%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97656-&gt;93768</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374698 / 750144 (49.9501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274892 / 549072 (50.0648%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72614-&gt;58561</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234296 / 468488 (50.0111%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176812 / 353272 (50.0498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72862-&gt;56777</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227126 / 454216 (50.0040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137215 / 274168 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62758-&gt;53235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212720 / 425880 (49.9483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194478 / 388616 (50.0437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73868-&gt;56828</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227535 / 454624 (50.0491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157803 / 315760 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49315-&gt;85619</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197629 / 394520 (50.0935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145449 / 291032 (49.9770%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63573-&gt;57117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227985 / 456936 (49.8943%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125269 / 250248 (50.0579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51336-&gt;49313</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197359 / 394504 (50.0271%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143324 / 287192 (49.9053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68809-&gt;51228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204852 / 409824 (49.9854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167692 / 335408 (49.9964%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45334-&gt;64335</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181175 / 362672 (49.9556%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122036 / 244256 (49.9623%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56953-&gt;61705</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227814 / 455624 (50.0004%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151753 / 303160 (50.0571%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66981-&gt;89132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267403 / 535848 (49.9028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204954 / 409880 (50.0034%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74231-&gt;57513</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230370 / 460104 (50.0691%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147550 / 295832 (49.8763%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37877-&gt;83846</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150995 / 303016 (49.8307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98575 / 197496 (49.9124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73028-&gt;66836</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267278 / 534688 (49.9877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182571 / 365584 (49.9395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48199-&gt;56781</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192891 / 385592 (50.0246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137456 / 273896 (50.1855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60237-&gt;61098</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240934 / 481896 (49.9971%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170235 / 340120 (50.0515%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78927-&gt;44143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177091 / 353144 (50.1470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139272 / 278264 (50.0503%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63973-&gt;60773</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242848 / 486184 (49.9498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155377 / 310440 (50.0506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65744-&gt;76274</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263754 / 525952 (50.1479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176436 / 353168 (49.9581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71361-&gt;85435</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285039 / 570888 (49.9291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191629 / 382616 (50.0839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85095-&gt;57431</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230139 / 459448 (50.0903%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167027 / 333816 (50.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48468-&gt;73128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193572 / 387744 (49.9226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150283 / 300528 (50.0063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78938-&gt;96144</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315156 / 631504 (49.9056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236795 / 474832 (49.8692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70026-&gt;76198</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279422 / 560208 (49.8783%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195015 / 389616 (50.0531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39432-&gt;78022</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157840 / 315456 (50.0355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127177 / 253808 (50.1076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67297-&gt;50581</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202380 / 404648 (50.0138%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122643 / 245448 (49.9670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86817-&gt;70043</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280138 / 560344 (49.9939%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200434 / 400552 (50.0394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89771-&gt;49381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197312 / 395048 (49.9463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162563 / 325144 (49.9972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58548-&gt;56070</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224540 / 448560 (50.0580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154467 / 308704 (50.0373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54650-&gt;65980</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218683 / 437200 (50.0190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133420 / 267376 (49.8998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56065-&gt;82177</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224473 / 448520 (50.0475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175874 / 351208 (50.0769%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50269-&gt;89852</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200970 / 402152 (49.9736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165459 / 330680 (50.0360%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48805-&gt;63722</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195577 / 390440 (50.0914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140305 / 279800 (50.1447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85503-&gt;76055</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304391 / 608440 (50.0281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226831 / 453768 (49.9883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86266-&gt;47835</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191673 / 382680 (50.0870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125250 / 250536 (49.9928%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68611-&gt;43307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173292 / 346456 (50.0185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114690 / 229144 (50.0515%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71590-&gt;63104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252166 / 504832 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194449 / 387472 (50.1840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48898-&gt;92376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195898 / 391184 (50.0782%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155663 / 311344 (49.9971%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54655-&gt;78572</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218356 / 437240 (49.9396%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149318 / 298648 (49.9980%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67748-&gt;58212</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232765 / 465696 (49.9822%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158690 / 317536 (49.9754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70733-&gt;80547</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282624 / 565864 (49.9456%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207082 / 415016 (49.8974%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88554-&gt;58979</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236279 / 471832 (50.0769%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175532 / 351512 (49.9363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73212-&gt;86465</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293087 / 585696 (50.0408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188924 / 379360 (49.8007%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60445-&gt;53727</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215003 / 429816 (50.0221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174284 / 348248 (50.0459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69082-&gt;45452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181675 / 363616 (49.9634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132743 / 265824 (49.9364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60000-&gt;77735</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240615 / 480000 (50.1281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158249 / 316720 (49.9650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70554-&gt;58893</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235770 / 471144 (50.0420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151356 / 302264 (50.0741%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-16, 18-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46243-&gt;59839</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184863 / 369944 (49.9705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127033 / 253272 (50.1567%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66665-&gt;70281</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266754 / 533320 (50.0176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161648 / 323592 (49.9543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51222-&gt;63041</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205535 / 409776 (50.1579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147237 / 293960 (50.0874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44769-&gt;70194</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178511 / 358152 (49.8422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110904 / 221752 (50.0126%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55807-&gt;63485</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222976 / 446456 (49.9436%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159069 / 317992 (50.0230%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50875-&gt;70521</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203089 / 407000 (49.8990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165369 / 330216 (50.0790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
</tbody>
</table>

