# RotorCipher - Avalanche effect report

## Method

- Tentativas (`trials`): `100` amostras pseudoaleatórias de password.
- Tamanho da password: `64` bytes (`512` bits).
- Perturbação: um único bit da password `A` é invertido antes do Argon2id para criar a password `B`.
- Seleção do bit: `(trial * 73 + 19) mod 512` com numeração MSB-first.
- Gerador de password: SHAKE256 com domínio `ROTORCIPHER-AVALANCHE-PASSWORD-V2`, seed aleatória do relatório e número da tentativa.
- Seed aleatória das passwords: `f0aa4f82ff4547153ac2ed88ba9dacd973781362aa95a30e938584c372c545c5`.
- Salt aleatório do relatório: `e665298d01e815505ba68eb8063c8ce1`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Nonce aleatório do relatório: `586b7ce77c962661916cc0047178d19a`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Saída fixa comparada depois do SHAKE256 final: `1024` bytes (`8192` bits).
- Timestamp usado no nome do arquivo: `1778101208320`.
- Arquivo gerado: `tests/reports/avalanche_effect_1778101208320.md`.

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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255.6700</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12.6839</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Seed diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9355</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2.4773</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43.5547</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55.8594</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Rotor data diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9978</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.0324</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9204</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0882</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff bits</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4098.7300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53.5561</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3965.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4225.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0333</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.6538</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48.4009</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9917</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7298-50.1844</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25.59-&gt;23.80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67438.49-&gt;62409.18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.40</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0003</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8774-50.1480</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23.67-&gt;24.27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63291.07-&gt;64843.55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.68</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0004</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7857-50.1723</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.25-&gt;24.30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65135.93-&gt;65193.98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.97</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9989</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8172-50.1820</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25.28-&gt;24.46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67242.18-&gt;64736.80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.52</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9988</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8333-50.1892</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.25-&gt;24.91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64747.99-&gt;66599.01</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.14</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3904-3967</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3968-4031</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4032-4095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096-4159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1091173 (50.0386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;146</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272583-&gt;416630</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1116320 (49.9927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4126 (50.3662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309588-&gt;334719</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1090478 (49.9493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4107 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301102-&gt;325843</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1254946 (49.9614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4149 (50.6470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341485-&gt;341712</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1119211 (49.9530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4125 (50.3540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374174-&gt;296554</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1051915 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4101 (50.0610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">350363-&gt;266457</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">457</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">974763 (49.9864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4052 (49.4629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286141-&gt;279746</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1072101 (49.9745%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4062 (49.5850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308687-&gt;277044</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">939070 (50.0882%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4144 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331788-&gt;237324</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279 (54.4922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">953188 (50.0046%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4138 (50.5127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344970-&gt;238275</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1071295 (49.9944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4043 (49.3530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312118-&gt;321934</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1065067 (50.0011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4124 (50.3418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266261-&gt;352334</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1221060 (49.9982%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4143 (50.5737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353150-&gt;331814</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1241830 (49.9800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4186 (51.0986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">347426-&gt;358357</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273 (53.3203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1100598 (49.9901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4123 (50.3296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344228-&gt;319914</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1071008 (49.9795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4123 (50.3296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278618-&gt;325441</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1315311 (50.0121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4071 (49.6948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">370375-&gt;347094</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1101565 (49.9881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4094 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297641-&gt;347097</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1378669 (49.9813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142-&gt;144</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">386172-&gt;398784</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225 (43.9453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1186229 (50.0867%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4211 (51.4038%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323086-&gt;320227</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1039726 (50.0022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4052 (49.4629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293767-&gt;299692</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1093878 (50.0319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4026 (49.1455%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">352385-&gt;293018</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1202458 (49.9846%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3981 (48.5962%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">356139-&gt;328149</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1201527 (50.0184%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4004 (48.8770%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346785-&gt;325239</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">998620 (49.9844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293618-&gt;295014</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223 (43.5547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1207949 (49.9265%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4157 (50.7446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309443-&gt;325165</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279 (54.4922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1232417 (50.0252%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4161 (50.7935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318526-&gt;326764</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1011091 (49.9729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4086 (49.8779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259393-&gt;383652</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1276088 (50.0196%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4007 (48.9136%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">348637-&gt;342577</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1169547 (49.9634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4108 (50.1465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292601-&gt;416252</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1094934 (49.9448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4189 (51.1353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293186-&gt;316581</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1072466 (50.0035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4089 (49.9146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;101</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325187-&gt;271023</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1348047 (50.0092%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4067 (49.6460%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374211-&gt;371264</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1173344 (50.0140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4054 (49.4873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349726-&gt;328624</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1326938 (49.9538%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4111 (50.1831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">358645-&gt;358107</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1031750 (49.9906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4225 (51.5747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310093-&gt;282942</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272 (53.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1120915 (49.9917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4090 (49.9268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288308-&gt;377315</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1184533 (50.0085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303514-&gt;338600</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1076801 (49.9709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4199 (51.2573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327724-&gt;279835</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">898118 (49.9710%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4112 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326736-&gt;268214</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">947599 (50.0466%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4118 (50.2686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321749-&gt;269828</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1177014 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332913-&gt;366610</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1201976 (50.0085%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4054 (49.4873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307835-&gt;366531</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286 (55.8594%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1215061 (49.9551%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4099 (50.0366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">369615-&gt;317623</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272 (53.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1137789 (49.9967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4113 (50.2075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">352007-&gt;323701</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1059790 (50.0369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4146 (50.6104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308117-&gt;322813</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1205312 (50.0382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4090 (49.9268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329860-&gt;353179</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1131155 (50.0235%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4134 (50.4639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341319-&gt;283876</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">451</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1137222 (49.9690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4059 (49.5483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317941-&gt;312994</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273 (53.3203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">981527 (50.0524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4132 (50.4395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309695-&gt;326064</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1177719 (50.0237%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306005-&gt;379754</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1140804 (49.9204%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4072 (49.7070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">385413-&gt;287608</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">946246 (50.0274%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4122 (50.3174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258415-&gt;334038</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283 (55.2734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">980855 (49.9798%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4058 (49.5361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259836-&gt;293017</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1182662 (50.0497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4066 (49.6338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">385035-&gt;299636</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1247024 (49.9694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326867-&gt;321058</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">972047 (49.9905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4094 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332299-&gt;264329</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240 (46.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1172725 (49.9523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4136 (50.4883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325306-&gt;293461</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1105616 (50.0810%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4008 (48.9258%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315569-&gt;300567</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1093314 (50.0572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4184 (51.0742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298702-&gt;348528</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1094418 (50.0169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323139-&gt;317790</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1138665 (49.9944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4108 (50.1465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307478-&gt;314903</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1095708 (49.9973%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4055 (49.4995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351369-&gt;310923</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1157065 (50.0140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4003 (48.8647%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355116-&gt;299457</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1128754 (50.0279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3979 (48.5718%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316788-&gt;298198</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1233336 (50.0003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4146 (50.6104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308332-&gt;347258</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1173718 (50.0429%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4134 (50.4639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336437-&gt;336549</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233 (45.5078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1005224 (49.9680%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4064 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312280-&gt;295820</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">926044 (50.0318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4194 (51.1963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288858-&gt;273550</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1261186 (50.0120%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4035 (49.2554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">364444-&gt;335353</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1133068 (50.0071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4134 (50.4639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371602-&gt;286190</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1252300 (49.9804%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4044 (49.3652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">364831-&gt;321656</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1200872 (50.0093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4118 (50.2686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">343238-&gt;330837</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1169337 (49.9898%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4064 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361771-&gt;303013</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1116548 (49.9771%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4025 (49.1333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301404-&gt;334455</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1316823 (49.9852%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4098 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336985-&gt;403311</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">447</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1289685 (49.9704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4041 (49.3286%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;140</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346487-&gt;382630</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1242239 (50.0314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3965 (48.4009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310365-&gt;382644</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1110024 (49.9732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4029 (49.1821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319694-&gt;328199</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282 (55.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1125429 (50.0402%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4141 (50.5493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379534-&gt;293649</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272 (53.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1077157 (49.9674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4142 (50.5615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314079-&gt;325151</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1170671 (50.0010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4045 (49.3774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311064-&gt;327562</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1118808 (50.0139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4015 (49.0112%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378793-&gt;319471</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1244243 (49.9816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4088 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374035-&gt;332647</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1209536 (49.9904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4126 (50.3662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319717-&gt;334244</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1110150 (49.9572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4140 (50.5371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277775-&gt;338894</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1214779 (49.9856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4122 (50.3174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376675-&gt;303782</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1266388 (49.9796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4080 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">366132-&gt;338861</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1241337 (50.0145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4121 (50.3052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">356453-&gt;310244</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1183645 (49.9739%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4027 (49.1577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">328151-&gt;342949</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1026315 (49.9700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4104 (50.0977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">363731-&gt;277469</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240 (46.8750%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1264303 (50.0053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4090 (49.9268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">357150-&gt;331544</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239 (46.6797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1195393 (50.0216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4188 (51.1230%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">365240-&gt;312629</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1000796 (49.9936%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4107 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314446-&gt;339706</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1104422 (50.0224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4117 (50.2563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320289-&gt;315530</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1269970 (49.9284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4144 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">347681-&gt;330325</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230 (44.9219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1135480 (50.0118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4188 (51.1230%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319221-&gt;339173</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1208205 (49.9620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4103 (50.0854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302281-&gt;354184</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1129205 (50.0382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4138 (50.5127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330215-&gt;338154</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">996726 (49.9947%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4105 (50.1099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249208-&gt;338806</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56840-&gt;79040</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227462 / 454720 (50.0224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164378 / 328464 (50.0444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40531-&gt;89749</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162402 / 324248 (50.0857%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124499 / 249608 (49.8778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54673-&gt;91602</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218713 / 437384 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155116 / 309800 (50.0697%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56186-&gt;82944</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224760 / 449488 (50.0036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122932 / 246448 (49.8815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64353-&gt;73295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257836 / 514824 (50.0824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192265 / 383912 (50.0805%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49506-&gt;54269</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197420 / 396048 (49.8475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127056 / 253584 (50.1041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63409-&gt;74470</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253784 / 507272 (50.0292%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142982 / 286616 (49.8863%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58810-&gt;75166</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235369 / 470480 (50.0274%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138279 / 275344 (50.2205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83595-&gt;53128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212719 / 425024 (50.0487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131971 / 263504 (50.0831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54268-&gt;77686</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217028 / 434144 (49.9899%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155011 / 309824 (50.0320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64535-&gt;47003</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188013 / 376024 (50.0003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120498 / 240808 (50.0390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68747-&gt;58073</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231958 / 464584 (49.9281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171011 / 341448 (50.0841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52344-&gt;59080</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208968 / 418752 (49.9026%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142858 / 286944 (49.7860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74584-&gt;86340</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298176 / 596672 (49.9732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195994 / 391904 (50.0107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-16, 18-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40892-&gt;75347</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163363 / 327136 (49.9373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150245 / 300384 (50.0176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68023-&gt;69396</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272110 / 544184 (50.0033%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182691 / 365512 (49.9822%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92405-&gt;79990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319848 / 639920 (49.9825%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229038 / 457968 (50.0118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44675-&gt;71035</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178334 / 357400 (49.8976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95467 / 191432 (49.8699%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76490-&gt;68809</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275078 / 550472 (49.9713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193657 / 387032 (50.0364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59892-&gt;52482</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209576 / 419856 (49.9162%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146803 / 292592 (50.1733%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86986-&gt;47788</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191147 / 382304 (49.9987%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142245 / 284672 (49.9680%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90001-&gt;74472</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297329 / 595776 (49.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216133 / 432048 (50.0252%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75541-&gt;46283</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185018 / 370264 (49.9692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141307 / 282904 (49.9487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62755-&gt;52632</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210286 / 421056 (49.9425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146787 / 293344 (50.0392%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58891-&gt;75379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235431 / 471128 (49.9718%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153982 / 307672 (50.0475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82320-&gt;51567</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206819 / 412536 (50.1336%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124279 / 248888 (49.9337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58671-&gt;46077</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183950 / 368616 (49.9029%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99521 / 199176 (49.9664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76526-&gt;45754</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182585 / 366032 (49.8823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128926 / 258160 (49.9403%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64470-&gt;51352</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205808 / 410816 (50.0974%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154237 / 308624 (49.9757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68376-&gt;71707</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272753 / 547008 (49.8627%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193025 / 385648 (50.0521%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77663-&gt;73356</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292639 / 586848 (49.8662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185655 / 372184 (49.8826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42902-&gt;43609</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171874 / 343216 (50.0775%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128749 / 257568 (49.9864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64774-&gt;42660</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170702 / 341280 (50.0182%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101431 / 202400 (50.1141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54164-&gt;38201</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152944 / 305608 (50.0458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124236 / 249272 (49.8395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46638-&gt;81920</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186604 / 373104 (50.0139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154029 / 308608 (49.9109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61291-&gt;49560</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198223 / 396480 (49.9957%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129736 / 259568 (49.9815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73702-&gt;50040</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200014 / 400320 (49.9635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117648 / 235072 (50.0476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47682-&gt;54119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190465 / 381456 (49.9311%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131540 / 262600 (50.0914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69610-&gt;64478</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257611 / 515824 (49.9416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175751 / 352720 (49.8273%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56402-&gt;58847</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225788 / 451216 (50.0399%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147538 / 295880 (49.8641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98610-&gt;51123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205076 / 408984 (50.1428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169535 / 339528 (49.9326%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69449-&gt;42145</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169079 / 337160 (50.1480%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108744 / 217688 (49.9541%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53888-&gt;56858</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215671 / 431104 (50.0276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136695 / 273072 (50.0582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47947-&gt;45655</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182701 / 365240 (50.0222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121812 / 243496 (50.0263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61894-&gt;41543</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166543 / 332344 (50.1116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108288 / 216184 (50.0907%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77897-&gt;43963</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175678 / 351704 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131799 / 264200 (49.8861%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63248-&gt;46125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184385 / 369000 (49.9688%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140857 / 281672 (50.0075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53677-&gt;41007</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164147 / 328056 (50.0363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97221 / 195384 (49.7589%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82982-&gt;41192</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165113 / 329536 (50.1047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124169 / 248688 (49.9296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67166-&gt;65988</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263865 / 527904 (49.9835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177355 / 354480 (50.0324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77638-&gt;50682</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202849 / 405456 (50.0298%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155939 / 312304 (49.9318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67851-&gt;64367</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257426 / 514936 (49.9918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157899 / 316296 (49.9213%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58702-&gt;68489</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234488 / 469616 (49.9319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149446 / 298928 (49.9940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61486-&gt;47662</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190818 / 381296 (50.0446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149422 / 298880 (49.9940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46441-&gt;90734</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185714 / 371528 (49.9865%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158987 / 317864 (50.0173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47003-&gt;55289</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187729 / 376024 (49.9247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135735 / 271720 (49.9540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51545-&gt;62945</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206534 / 412360 (50.0858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125467 / 250824 (50.0219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55602-&gt;85474</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221957 / 444816 (49.8986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170858 / 341824 (49.9842%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62126-&gt;86881</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248772 / 497008 (50.0539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175765 / 351536 (49.9991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49985-&gt;61745</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200075 / 399880 (50.0338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130003 / 260984 (49.8126%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62822-&gt;49031</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195819 / 392248 (49.9222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121370 / 242808 (49.9860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54160-&gt;43674</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174982 / 349392 (50.0819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122651 / 245328 (49.9947%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75268-&gt;64299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257267 / 514392 (50.0138%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195689 / 390368 (50.1294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85468-&gt;112006</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341689 / 683744 (49.9732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265738 / 531904 (49.9598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75432-&gt;62804</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251303 / 502432 (50.0173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179473 / 359760 (49.8869%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71474-&gt;70409</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281453 / 563272 (49.9675%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170448 / 340800 (50.0141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47307-&gt;80853</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188850 / 378456 (49.9001%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130841 / 260744 (50.1799%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98034-&gt;85979</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">344121 / 687832 (50.0298%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241342 / 481896 (50.0818%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47100-&gt;61329</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188645 / 376800 (50.0650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139816 / 278496 (50.2040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83511-&gt;59787</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238761 / 478296 (49.9191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179222 / 357992 (50.0631%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86182-&gt;60746</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242895 / 485968 (49.9817%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140755 / 282096 (49.8961%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47029-&gt;89862</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188104 / 376232 (49.9968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151450 / 303608 (49.8834%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73841-&gt;39364</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157848 / 314912 (50.1245%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116708 / 232720 (50.1495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73367-&gt;64256</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256443 / 514048 (49.8870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183252 / 367016 (49.9302%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63809-&gt;65686</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255308 / 510472 (50.0141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168582 / 337112 (50.0077%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56283-&gt;68805</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224925 / 450264 (49.9540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165848 / 331320 (50.0567%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62757-&gt;52001</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208304 / 416008 (50.0721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126192 / 252136 (50.0492%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-16, 18-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41299-&gt;63965</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164627 / 330392 (49.8278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112986 / 226200 (49.9496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68696-&gt;87546</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274978 / 549568 (50.0353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190697 / 381136 (50.0338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49583-&gt;53124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198174 / 396664 (49.9602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131049 / 262576 (49.9090%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91567-&gt;64615</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258315 / 516920 (49.9719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214483 / 428664 (50.0352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50185-&gt;64644</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200967 / 401480 (50.0565%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152892 / 306312 (49.9138%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70127-&gt;72105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281097 / 561016 (50.1050%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181354 / 361192 (50.2099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75000-&gt;76909</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299956 / 600000 (49.9927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191107 / 382024 (50.0249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83496-&gt;68821</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274976 / 550568 (49.9441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205407 / 411192 (49.9540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40984-&gt;59176</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163050 / 327872 (49.7298%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102628 / 205344 (49.9786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49587-&gt;73629</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198374 / 396696 (50.0066%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148991 / 297768 (50.0359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59311-&gt;50467</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202163 / 403736 (50.0731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134147 / 268232 (50.0116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64235-&gt;93641</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256967 / 513880 (50.0053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203453 / 407368 (49.9433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83524-&gt;70184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281011 / 561472 (50.0490%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209475 / 418096 (50.1021%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87495-&gt;54324</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217721 / 434592 (50.0978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165911 / 332336 (49.9227%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70820-&gt;83886</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283121 / 566560 (49.9719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207983 / 416208 (49.9709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53557-&gt;87501</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213813 / 428456 (49.9031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157235 / 314360 (50.0175%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82369-&gt;89347</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329333 / 658952 (49.9783%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247537 / 494712 (50.0366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91931-&gt;83726</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334681 / 669808 (49.9667%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277989 / 554432 (50.1394%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66859-&gt;61471</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246162 / 491768 (50.0565%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170705 / 341624 (49.9687%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51522-&gt;63971</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206685 / 412176 (50.1448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114964 / 229008 (50.2009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58592-&gt;70326</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234547 / 468736 (50.0382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152891 / 306096 (49.9487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69583-&gt;64393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258161 / 515144 (50.1143%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159639 / 318456 (50.1291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76530-&gt;60066</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240674 / 480528 (50.0853%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171871 / 344464 (49.8952%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86566-&gt;58136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232346 / 465088 (49.9574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158329 / 316368 (50.0458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51055-&gt;54037</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203934 / 408440 (49.9300%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145178 / 290008 (50.0600%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53163-&gt;77859</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212695 / 425304 (50.0101%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136405 / 271784 (50.1888%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51101-&gt;63195</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204865 / 408808 (50.1128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116581 / 233192 (49.9936%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51882-&gt;46465</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185886 / 371720 (50.0070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120275 / 239848 (50.1463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57238-&gt;41623</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166428 / 332984 (49.9808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128125 / 255928 (50.0629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-13, 15-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90842-&gt;56064</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224311 / 448512 (50.0123%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153039 / 307312 (49.7992%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65931-&gt;85654</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264139 / 527448 (50.0787%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184046 / 367448 (50.0876%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72269-&gt;49303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197382 / 394424 (50.0431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135994 / 272152 (49.9699%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66105-&gt;60374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241618 / 482992 (50.0253%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122551 / 245568 (49.9051%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79372-&gt;55742</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222562 / 445936 (49.9090%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156012 / 312816 (49.8734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76224-&gt;63675</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254749 / 509400 (50.0096%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157338 / 314760 (49.9867%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45006-&gt;55545</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180028 / 360048 (50.0011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125147 / 249792 (50.1005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80399-&gt;61146</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244851 / 489168 (50.0546%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176489 / 353280 (49.9573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75138-&gt;92041</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300268 / 601104 (49.9528%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237195 / 475304 (49.9039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-16, 18-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72141-&gt;71800</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287439 / 574400 (50.0416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192533 / 384456 (50.0793%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46190-&gt;71158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184867 / 369520 (50.0290%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154099 / 308928 (49.8818%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61692-&gt;39819</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159542 / 318552 (50.0835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130612 / 261944 (49.8626%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82228-&gt;63931</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255764 / 511448 (50.0078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163488 / 327256 (49.9572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84534-&gt;78531</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313915 / 628248 (49.9667%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225917 / 452232 (49.9560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49850-&gt;71690</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199421 / 398800 (50.0053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148579 / 296896 (50.0441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48041-&gt;55653</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192149 / 384328 (49.9961%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149419 / 298984 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77307-&gt;47117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188371 / 376936 (49.9743%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141704 / 283320 (50.0155%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65072-&gt;51377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205384 / 411016 (49.9698%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160846 / 320600 (50.1703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53348-&gt;69177</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213295 / 426784 (49.9773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153505 / 307008 (50.0003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64713-&gt;75906</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258557 / 517704 (49.9430%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186530 / 373344 (49.9620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80569-&gt;81516</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321657 / 644552 (49.9040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206486 / 412760 (50.0257%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66148-&gt;62356</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248977 / 498848 (49.9104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172213 / 343920 (50.0736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44494-&gt;55087</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177912 / 355952 (49.9820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116094 / 233024 (49.8206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53519-&gt;50300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200846 / 402400 (49.9120%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128640 / 257352 (49.9860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68744-&gt;75873</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275151 / 549952 (50.0318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203708 / 407208 (50.0255%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61467-&gt;52142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208773 / 417136 (50.0491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185930 / 372496 (49.9146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46296-&gt;45044</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179752 / 360352 (49.8823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104316 / 208672 (49.9904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65778-&gt;71438</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263202 / 526224 (50.0171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181993 / 364800 (49.8884%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76241-&gt;82267</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305539 / 609928 (50.0943%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216519 / 432536 (50.0580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43755-&gt;37272</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148846 / 298176 (49.9188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97485 / 195472 (49.8716%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77911-&gt;81564</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310964 / 623288 (49.8909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215423 / 429896 (50.1105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46648-&gt;71327</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186520 / 373184 (49.9807%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140615 / 281392 (49.9712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40903-&gt;100602</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163791 / 327224 (50.0547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128588 / 257320 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50176-&gt;92887</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200970 / 401408 (50.0663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135525 / 271072 (49.9959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82603-&gt;66394</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265430 / 531152 (49.9725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177433 / 355424 (49.9215%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73839-&gt;60308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241736 / 482464 (50.1045%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174844 / 349488 (50.0286%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76655-&gt;76695</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306521 / 613240 (49.9839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224298 / 448088 (50.0567%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69014-&gt;77968</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276091 / 552112 (50.0063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211461 / 422976 (49.9936%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46526-&gt;61212</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186310 / 372208 (50.0553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131915 / 263664 (50.0315%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47653-&gt;57130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191035 / 381224 (50.1110%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153580 / 307376 (49.9649%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54160-&gt;97962</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216470 / 433280 (49.9608%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167749 / 335632 (49.9800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83023-&gt;84842</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331493 / 664184 (49.9098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226096 / 450904 (50.1428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51154-&gt;94164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204465 / 409232 (49.9631%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162261 / 323504 (50.1573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56611-&gt;82154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226084 / 452888 (49.9205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176935 / 354712 (49.8813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49150-&gt;70137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196279 / 393200 (49.9184%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126703 / 253296 (50.0217%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83741-&gt;65645</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262685 / 525160 (50.0200%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179814 / 358952 (50.0942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46409-&gt;58927</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185468 / 371272 (49.9548%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119849 / 239416 (50.0589%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48794-&gt;57834</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195080 / 390352 (49.9754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136416 / 272624 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65092-&gt;64038</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255422 / 512304 (49.8575%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197360 / 394944 (49.9716%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58855-&gt;58280</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232981 / 466240 (49.9702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148983 / 298120 (49.9742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62616-&gt;54112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216892 / 432896 (50.1026%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148675 / 297440 (49.9849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55645-&gt;41346</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165954 / 330768 (50.1723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124362 / 248720 (50.0008%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68319-&gt;71244</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272562 / 546552 (49.8694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176350 / 353248 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79752-&gt;46041</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184077 / 368328 (49.9764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126087 / 252504 (49.9347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71152-&gt;89622</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285278 / 569216 (50.1177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200106 / 400256 (49.9945%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92659-&gt;58926</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235463 / 471408 (49.9489%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169222 / 339008 (49.9168%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66614-&gt;69783</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266389 / 532912 (49.9874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171913 / 344488 (49.9039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-8, 10-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72496-&gt;85171</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290225 / 579968 (50.0416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186402 / 372544 (50.0349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71290-&gt;67762</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270692 / 542096 (49.9343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199169 / 399776 (49.8201%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54162-&gt;65063</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216592 / 433296 (49.9871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151278 / 302496 (50.0099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-13, 15-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53459-&gt;72850</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213958 / 427672 (50.0285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185255 / 370312 (50.0267%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78516-&gt;49303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196980 / 394424 (49.9412%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122651 / 244840 (50.0943%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89160-&gt;61901</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247382 / 495208 (49.9552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188490 / 377272 (49.9613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74429-&gt;79507</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298432 / 595432 (50.1202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195627 / 390888 (50.0468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69670-&gt;62200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248660 / 497600 (49.9719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168786 / 337456 (50.0172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65917-&gt;67133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263336 / 527336 (49.9370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184042 / 368328 (49.9669%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69974-&gt;94824</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279714 / 559792 (49.9675%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202436 / 403936 (50.1159%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89387-&gt;78029</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311929 / 624232 (49.9700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235181 / 470024 (50.0360%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63697-&gt;55921</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223299 / 447368 (49.9139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156627 / 312984 (50.0431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46602-&gt;46233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184737 / 369864 (49.9473%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107332 / 213888 (50.1814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80108-&gt;53813</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215376 / 430504 (50.0288%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167907 / 335384 (50.0641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75843-&gt;51379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205513 / 411032 (49.9993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128542 / 257352 (49.9479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60250-&gt;59271</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237051 / 474168 (49.9930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176247 / 351896 (50.0850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47290-&gt;72246</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189073 / 378320 (49.9770%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107284 / 214672 (49.9758%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53976-&gt;82194</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215848 / 431808 (49.9870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145627 / 292192 (49.8395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70004-&gt;64338</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257386 / 514704 (50.0066%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166563 / 333120 (50.0009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58052-&gt;76455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232721 / 464416 (50.1105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185153 / 370496 (49.9744%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60435-&gt;58068</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231882 / 464544 (49.9160%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141453 / 282256 (50.1151%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45841-&gt;96260</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183078 / 366728 (49.9220%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131207 / 262600 (49.9646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57905-&gt;54515</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218343 / 436120 (50.0649%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131086 / 262840 (49.8729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53725-&gt;83599</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215189 / 429800 (50.0672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175714 / 351192 (50.0336%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72957-&gt;77474</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292136 / 583656 (50.0528%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190126 / 380504 (49.9669%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55575-&gt;63701</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222029 / 444600 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148473 / 296648 (50.0502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63352-&gt;59311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236836 / 474488 (49.9140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151877 / 303864 (49.9819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68346-&gt;56940</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227458 / 455520 (49.9337%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138448 / 278192 (49.7671%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62614-&gt;73092</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249911 / 500912 (49.8912%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155221 / 310768 (49.9475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69731-&gt;62361</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249771 / 498888 (50.0655%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190148 / 379992 (50.0400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63763-&gt;48660</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194603 / 389280 (49.9905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135525 / 270456 (50.1098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63270-&gt;38782</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155058 / 310256 (49.9774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101636 / 203920 (49.8411%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84744-&gt;43045</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171903 / 344360 (49.9196%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113064 / 225656 (50.1046%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79235-&gt;45985</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183708 / 367880 (49.9369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116373 / 232120 (50.1348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44114-&gt;73621</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176684 / 352912 (50.0646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133746 / 267664 (49.9679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49281-&gt;63328</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197180 / 394248 (50.0142%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156855 / 313912 (49.9678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69362-&gt;42235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168643 / 337880 (49.9121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124744 / 249352 (50.0273%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42554-&gt;54658</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170187 / 340432 (49.9915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108587 / 217056 (50.0272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47341-&gt;68386</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189392 / 378728 (50.0074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143606 / 287384 (49.9701%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84035-&gt;40954</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164075 / 327632 (50.0791%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123934 / 248064 (49.9605%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78132-&gt;51704</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206938 / 413632 (50.0295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137229 / 275040 (49.8942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69687-&gt;54126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217007 / 433008 (50.1162%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116205 / 232720 (49.9334%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50388-&gt;74256</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201662 / 403104 (50.0273%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116657 / 233792 (49.8978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63831-&gt;91160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254698 / 510648 (49.8774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198438 / 395704 (50.1481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65648-&gt;61880</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247648 / 495040 (50.0259%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145339 / 290704 (49.9955%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61536-&gt;82692</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246230 / 492288 (50.0175%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163340 / 326640 (50.0061%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91510-&gt;56622</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226776 / 452976 (50.0636%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190020 / 379552 (50.0643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21, 23-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71309-&gt;64520</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257850 / 516160 (49.9554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129104 / 259408 (49.7687%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66540-&gt;86046</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266380 / 532320 (50.0413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187180 / 374256 (50.0139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56088-&gt;78661</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224691 / 448704 (50.0756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165685 / 331216 (50.0232%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41388-&gt;65397</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165640 / 331104 (50.0266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129133 / 259072 (49.8444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72510-&gt;71907</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287415 / 575256 (49.9630%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172632 / 344568 (50.1010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66909-&gt;75741</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267205 / 535272 (49.9195%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180220 / 360664 (49.9689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75034-&gt;58885</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235384 / 471080 (49.9669%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173894 / 347704 (50.0121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86015-&gt;46728</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186142 / 373824 (49.7940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145612 / 292736 (49.7417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80313-&gt;70172</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280624 / 561376 (49.9886%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223042 / 446296 (49.9762%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61344-&gt;66097</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245706 / 490752 (50.0672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158427 / 316376 (50.0755%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78169-&gt;52714</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211522 / 421712 (50.1579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144140 / 288016 (50.0458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72523-&gt;79823</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289896 / 580184 (49.9662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192932 / 386408 (49.9296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44791-&gt;76726</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179157 / 358328 (49.9980%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108679 / 216808 (50.1268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89667-&gt;49228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196730 / 393824 (49.9538%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186995 / 372912 (50.1445%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17, 19-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66857-&gt;65210</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260484 / 521680 (49.9318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160090 / 320568 (49.9395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51522-&gt;73549</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205648 / 412176 (49.8932%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153294 / 306112 (50.0777%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49643-&gt;69771</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198993 / 397144 (50.1060%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126214 / 252088 (50.0674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76371-&gt;61145</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245055 / 489160 (50.0971%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174659 / 349400 (49.9883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52716-&gt;68622</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211195 / 421728 (50.0785%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139333 / 278080 (50.1054%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77865-&gt;49726</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198899 / 397808 (49.9987%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130346 / 259632 (50.2041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86292-&gt;74691</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299226 / 597528 (50.0773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226130 / 452424 (49.9819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78219-&gt;102873</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313297 / 625752 (50.0673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258764 / 517720 (49.9815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50506-&gt;53369</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202333 / 404048 (50.0765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135736 / 271160 (50.0575%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56313-&gt;80877</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224797 / 450504 (49.8990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155928 / 311624 (50.0372%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58530-&gt;41369</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165659 / 330952 (50.0553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117407 / 234616 (50.0422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66498-&gt;55537</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222214 / 444296 (50.0149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144615 / 289064 (50.0287%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58303-&gt;55465</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222330 / 443720 (50.1059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129238 / 259064 (49.8865%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86773-&gt;49785</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199263 / 398280 (50.0309%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152132 / 304888 (49.8977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-9, 11-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67472-&gt;59596</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238691 / 476768 (50.0644%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131726 / 262992 (50.0875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-5, 7-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62273-&gt;63493</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248657 / 498184 (49.9127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188720 / 377688 (49.9672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73475-&gt;55486</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221601 / 443888 (49.9227%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181346 / 363104 (49.9433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54039-&gt;38569</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154288 / 308552 (50.0039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112695 / 225464 (49.9836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62276-&gt;80097</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248816 / 498208 (49.9422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182920 / 365520 (50.0438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59935-&gt;60448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239542 / 479480 (49.9587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124271 / 247696 (50.1708%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68216-&gt;78394</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272975 / 545728 (50.0203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207095 / 414832 (49.9226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49183-&gt;71459</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197088 / 393464 (50.0905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122721 / 245784 (49.9304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60905-&gt;34510</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138123 / 276080 (50.0301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123375 / 246256 (50.1003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86342-&gt;48167</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192946 / 385336 (50.0721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147055 / 294456 (49.9412%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57699-&gt;79125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230792 / 461592 (49.9991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164043 / 328424 (49.9485%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55566-&gt;92803</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222578 / 444528 (50.0706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169961 / 339920 (50.0003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70663-&gt;58948</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235839 / 471584 (50.0100%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158743 / 317136 (50.0552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39485-&gt;70997</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158007 / 315880 (50.0212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114238 / 229192 (49.8438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52450-&gt;92248</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209625 / 419600 (49.9583%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148200 / 295840 (50.0946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51045-&gt;60449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204402 / 408360 (50.0544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133282 / 266536 (50.0053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92362-&gt;97112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">369846 / 738896 (50.0539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286291 / 574032 (49.8737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85317-&gt;76858</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306797 / 614864 (49.8967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225854 / 451768 (49.9934%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45675-&gt;47627</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182517 / 365400 (49.9499%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118829 / 237768 (49.9769%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66035-&gt;55416</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221386 / 443328 (49.9373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160750 / 321248 (50.0392%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94524-&gt;42698</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170419 / 341584 (49.8908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116192 / 233552 (49.7499%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93862-&gt;65009</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259685 / 520072 (49.9325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183857 / 367768 (49.9927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72915-&gt;50932</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204271 / 407456 (50.1333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149065 / 297984 (50.0245%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46457-&gt;76381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185729 / 371656 (49.9734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106524 / 213208 (49.9625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33223-&gt;75524</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132712 / 265784 (49.9323%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117799 / 236008 (49.9131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58641-&gt;74568</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234764 / 469128 (50.0426%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136609 / 273000 (50.0399%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47179-&gt;56633</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188770 / 377432 (50.0143%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143014 / 285928 (50.0175%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55971-&gt;53216</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212333 / 425728 (49.8753%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127320 / 254808 (49.9670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50275-&gt;47694</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191020 / 381552 (50.0639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127854 / 255904 (49.9617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57827-&gt;48640</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194811 / 389120 (50.0645%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130094 / 259912 (50.0531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47257-&gt;74433</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188474 / 378056 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125639 / 250760 (50.1033%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48506-&gt;69034</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194217 / 388048 (50.0497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122365 / 244384 (50.0708%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73810-&gt;73521</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294419 / 588168 (50.0570%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191286 / 382600 (49.9963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64828-&gt;49293</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197257 / 394344 (50.0216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141792 / 284072 (49.9141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80029-&gt;47798</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191420 / 382384 (50.0596%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128010 / 255856 (50.0320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81194-&gt;85458</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325303 / 649552 (50.0811%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226083 / 453616 (49.8402%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85174-&gt;43566</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174263 / 348528 (49.9997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140466 / 281920 (49.8248%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56238-&gt;60172</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225149 / 449904 (50.0438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186394 / 372240 (50.0736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66215-&gt;68791</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264330 / 529720 (49.8999%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175231 / 350216 (50.0351%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82688-&gt;77171</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308212 / 617368 (49.9235%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226430 / 453128 (49.9704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76896-&gt;67493</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269832 / 539944 (49.9741%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172734 / 345240 (50.0330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44830-&gt;47431</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179501 / 358640 (50.0505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115220 / 230448 (49.9983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72405-&gt;39489</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157654 / 315912 (49.9044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125082 / 250264 (49.9800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46533-&gt;46050</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184394 / 368400 (50.0527%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131598 / 263520 (49.9385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-10, 12-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60338-&gt;81609</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241325 / 482704 (49.9944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185904 / 371344 (50.0625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90767-&gt;54067</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216633 / 432536 (50.0844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165002 / 330008 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62256-&gt;43114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172041 / 344912 (49.8797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128862 / 258304 (49.8877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70926-&gt;66030</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264067 / 528240 (49.9900%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183969 / 367760 (50.0242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69765-&gt;53360</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213400 / 426880 (49.9906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149148 / 298448 (49.9745%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83882-&gt;82247</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">328178 / 657976 (49.8769%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207789 / 416664 (49.8697%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-11, 13-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44737-&gt;40885</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163109 / 327080 (49.8682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105176 / 210424 (49.9829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55996-&gt;50939</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203971 / 407512 (50.0528%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132641 / 266248 (49.8186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44602-&gt;56124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179066 / 356816 (50.1844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127933 / 255664 (50.0395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84568-&gt;81108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324513 / 648864 (50.0125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226828 / 452656 (50.1105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57638-&gt;69948</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230949 / 461104 (50.0861%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157901 / 316224 (49.9333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55284-&gt;56062</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221223 / 442272 (50.0197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152902 / 305728 (50.0124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73477-&gt;37325</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149865 / 298600 (50.1892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112791 / 226232 (49.8563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45607-&gt;77917</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182485 / 364856 (50.0156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120111 / 240328 (49.9779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48773-&gt;68264</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195023 / 390184 (49.9823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126762 / 253672 (49.9708%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-13, 15-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72654-&gt;51744</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207263 / 413952 (50.0693%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161519 / 322864 (50.0269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68213-&gt;63437</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254270 / 507496 (50.1029%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163533 / 326200 (50.1327%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63455-&gt;87166</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254273 / 507640 (50.0892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211897 / 423080 (50.0844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75070-&gt;44335</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177526 / 354680 (50.0524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127597 / 255304 (49.9785%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82825-&gt;63933</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255518 / 511464 (49.9582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178342 / 356104 (50.0814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64684-&gt;82169</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258873 / 517472 (50.0265%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182219 / 363488 (50.1307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49998-&gt;55760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200092 / 399984 (50.0250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126565 / 252752 (50.0748%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50562-&gt;71593</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202409 / 404496 (50.0398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125060 / 249408 (50.1427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71474-&gt;68799</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275240 / 550392 (50.0080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178626 / 357144 (50.0151%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59557-&gt;57282</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228723 / 458256 (49.9116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164562 / 329456 (49.9496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62810-&gt;44980</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180092 / 359840 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126359 / 253456 (49.8544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64010-&gt;66677</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256311 / 512080 (50.0529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125711 / 251328 (50.0187%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49627-&gt;77165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198299 / 397016 (49.9474%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152430 / 306392 (49.7500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86273-&gt;46734</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187259 / 373872 (50.0864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136641 / 273552 (49.9506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43857-&gt;69509</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175286 / 350856 (49.9595%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108799 / 217336 (50.0603%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64034-&gt;75363</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256059 / 512272 (49.9850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180565 / 361664 (49.9262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79175-&gt;69884</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279628 / 559072 (50.0165%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209424 / 418440 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78030-&gt;49433</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197476 / 395464 (49.9353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140353 / 280376 (50.0588%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45890-&gt;49102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183771 / 367120 (50.0575%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115783 / 231904 (49.9271%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95322-&gt;51601</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206581 / 412808 (50.0429%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166541 / 332616 (50.0701%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75129-&gt;60161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240397 / 481288 (49.9487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182530 / 365864 (49.8901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74632-&gt;81692</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298451 / 597056 (49.9871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216220 / 431456 (50.1140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64143-&gt;56901</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227865 / 455208 (50.0573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161279 / 322184 (50.0580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62125-&gt;57452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229514 / 459616 (49.9360%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160577 / 321640 (49.9244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54395-&gt;51833</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207730 / 414664 (50.0960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154558 / 309768 (49.8948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83519-&gt;55997</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224103 / 447976 (50.0257%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179760 / 358680 (50.1171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59923-&gt;64330</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239659 / 479384 (49.9931%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165323 / 330648 (49.9997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56826-&gt;68586</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227748 / 454608 (50.0977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171542 / 342800 (50.0414%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75508-&gt;80369</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301991 / 604064 (49.9932%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242170 / 485168 (49.9147%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40711-&gt;43084</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162585 / 325688 (49.9205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107663 / 215048 (50.0646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53582-&gt;72766</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214413 / 428656 (50.0198%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149182 / 298272 (50.0154%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77422-&gt;79202</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309755 / 619376 (50.0108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195892 / 391488 (50.0378%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61109-&gt;71837</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244592 / 488872 (50.0319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155629 / 311288 (49.9952%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83602-&gt;57265</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229282 / 458120 (50.0485%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139802 / 279368 (50.0422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78082-&gt;63488</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254675 / 507904 (50.1423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180751 / 361456 (50.0064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61348-&gt;59020</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236052 / 472160 (49.9941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158124 / 316032 (50.0342%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50691-&gt;70940</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203023 / 405528 (50.0639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168104 / 336504 (49.9560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62714-&gt;85836</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250686 / 501712 (49.9661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185753 / 370208 (50.1753%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50038-&gt;70221</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199698 / 400304 (49.8866%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149611 / 299232 (49.9983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44356-&gt;68526</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177450 / 354848 (50.0073%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143709 / 287888 (49.9184%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89771-&gt;57358</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229638 / 458864 (50.0449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170481 / 341728 (49.8879%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62509-&gt;54895</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219548 / 439160 (49.9927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154861 / 311192 (49.7638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65606-&gt;44820</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178890 / 358560 (49.8912%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137912 / 276448 (49.8871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49026-&gt;32817</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131332 / 262536 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112168 / 223736 (50.1341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48321-&gt;55635</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193361 / 386568 (50.0199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110706 / 221752 (49.9233%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49161-&gt;84033</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197032 / 393288 (50.0987%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133245 / 267144 (49.8776%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65192-&gt;44812</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179240 / 358496 (49.9978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110378 / 221120 (49.9177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77158-&gt;56253</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225079 / 450024 (50.0149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174460 / 349656 (49.8948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60836-&gt;77898</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243839 / 486688 (50.1017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176700 / 353536 (49.9808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66008-&gt;56294</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225015 / 450352 (49.9643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162944 / 326512 (49.9044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64195-&gt;49627</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198303 / 397016 (49.9484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108445 / 217256 (49.9158%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87751-&gt;62810</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251061 / 502480 (49.9644%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159688 / 318672 (50.1105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85654-&gt;88724</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">342968 / 685232 (50.0514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233875 / 467536 (50.0229%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87896-&gt;57415</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229340 / 459320 (49.9303%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140039 / 279400 (50.1213%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47925-&gt;50888</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191351 / 383400 (49.9090%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129558 / 259672 (49.8929%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88507-&gt;70474</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282021 / 563792 (50.0222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189069 / 377568 (50.0755%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71133-&gt;54406</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218078 / 435248 (50.1043%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167797 / 335520 (50.0110%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76141-&gt;53007</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212278 / 424056 (50.0590%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136299 / 272408 (50.0349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83372-&gt;79413</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317786 / 635304 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226252 / 453040 (49.9408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62640-&gt;64282</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250510 / 501120 (49.9900%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170712 / 342256 (49.8785%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57125-&gt;63941</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228817 / 457000 (50.0694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138930 / 277688 (50.0310%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83130-&gt;45200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180139 / 361600 (49.8172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140023 / 279936 (50.0196%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78564-&gt;68820</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275048 / 550560 (49.9579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171961 / 344208 (49.9585%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46447-&gt;69512</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185947 / 371576 (50.0428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153977 / 308216 (49.9575%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48065-&gt;55675</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192064 / 384520 (49.9490%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151811 / 302104 (50.2512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90604-&gt;66295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265179 / 530360 (49.9998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209319 / 418872 (49.9721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77279-&gt;76434</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305806 / 611472 (50.0114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210893 / 422120 (49.9604%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80843-&gt;62921</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251876 / 503368 (50.0381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167577 / 335480 (49.9514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74360-&gt;67748</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270539 / 541984 (49.9164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173739 / 346848 (50.0908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57996-&gt;68615</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232005 / 463968 (50.0045%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159482 / 318968 (49.9994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65999-&gt;63181</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252651 / 505448 (49.9856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162026 / 323208 (50.1306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79219-&gt;42493</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170109 / 339944 (50.0403%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104859 / 209752 (49.9919%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84197-&gt;60976</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244033 / 487808 (50.0264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157298 / 314496 (50.0159%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67856-&gt;74837</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271390 / 542848 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197367 / 394720 (50.0018%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71509-&gt;49370</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197561 / 394960 (50.0205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135506 / 271296 (49.9477%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56592-&gt;60353</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226303 / 452736 (49.9856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146021 / 291544 (50.0854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55827-&gt;63917</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223140 / 446616 (49.9624%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105736 / 212040 (49.8661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49620-&gt;85978</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198154 / 396960 (49.9179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150123 / 299184 (50.1775%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71857-&gt;70423</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281541 / 563384 (49.9732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188264 / 376808 (49.9628%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52288-&gt;68628</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209060 / 418304 (49.9780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153939 / 307856 (50.0036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45066-&gt;88102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179991 / 360528 (49.9243%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132475 / 264384 (50.1070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84184-&gt;98816</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336878 / 673472 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254109 / 508208 (50.0010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83590-&gt;77342</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309353 / 618736 (49.9976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231297 / 461600 (50.1077%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49746-&gt;86396</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198570 / 397968 (49.8960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148812 / 297936 (49.9476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77436-&gt;62280</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249078 / 498240 (49.9916%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158476 / 316656 (50.0467%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81555-&gt;79233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317000 / 633864 (50.0107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222343 / 445480 (49.9109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89360-&gt;82963</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331084 / 663704 (49.8843%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247566 / 494408 (50.0732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48390-&gt;71758</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193953 / 387120 (50.1015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126179 / 252352 (50.0012%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57350-&gt;84345</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229653 / 458800 (50.0551%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178123 / 354928 (50.1857%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77073-&gt;82623</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309088 / 616584 (50.1291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218131 / 437000 (49.9156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50348-&gt;61783</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201819 / 402784 (50.1060%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130675 / 260840 (50.0978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62983-&gt;82160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251546 / 503864 (49.9234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184293 / 368360 (50.0307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62611-&gt;71733</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250133 / 500888 (49.9379%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198314 / 397784 (49.8547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57481-&gt;45166</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180393 / 361328 (49.9250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137359 / 274112 (50.1105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66720-&gt;87164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266849 / 533760 (49.9942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171402 / 343040 (49.9656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73918-&gt;50779</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203079 / 406232 (49.9909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157552 / 314968 (50.0216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80887-&gt;74302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297084 / 594416 (49.9791%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215304 / 430440 (50.0195%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40688-&gt;70788</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162619 / 325504 (49.9591%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131295 / 261664 (50.1769%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86720-&gt;61329</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245264 / 490632 (49.9894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185478 / 370440 (50.0696%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94108-&gt;49745</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199278 / 397960 (50.0749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161723 / 322584 (50.1336%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-11, 13-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90528-&gt;65278</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261667 / 522224 (50.1063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181697 / 363296 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47389-&gt;43990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175765 / 351920 (49.9446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128618 / 257440 (49.9604%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60789-&gt;73307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243455 / 486312 (50.0615%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178388 / 356296 (50.0674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78788-&gt;43856</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175107 / 350848 (49.9096%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123617 / 247488 (49.9487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52636-&gt;84362</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210829 / 421088 (50.0677%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142718 / 285680 (49.9573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45247-&gt;51712</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180873 / 361976 (49.9682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123000 / 246352 (49.9286%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79053-&gt;69371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277199 / 554968 (49.9486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198738 / 397352 (50.0156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58355-&gt;75850</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233149 / 466840 (49.9420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153081 / 306040 (50.0199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52123-&gt;44701</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179004 / 357608 (50.0559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138682 / 278328 (49.8268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56447-&gt;64502</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225923 / 451576 (50.0299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157392 / 314760 (50.0038%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67360-&gt;71942</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268848 / 538880 (49.8901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191729 / 383600 (49.9815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70595-&gt;92858</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282953 / 564760 (50.1015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212367 / 424120 (50.0724%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64539-&gt;53559</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213943 / 428472 (49.9316%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130892 / 261832 (49.9908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98761-&gt;53175</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212602 / 425400 (49.9770%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179013 / 358344 (49.9556%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50876-&gt;59460</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203737 / 407008 (50.0572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141793 / 283648 (49.9891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76328-&gt;77602</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304967 / 610624 (49.9435%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191735 / 383616 (49.9810%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91150-&gt;37567</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150815 / 300536 (50.1820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116706 / 233720 (49.9341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61678-&gt;91667</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246687 / 493424 (49.9949%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208631 / 417984 (49.9136%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75721-&gt;55547</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222115 / 444376 (49.9836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164865 / 330040 (49.9530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82912-&gt;72197</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288483 / 577576 (49.9472%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177473 / 355304 (49.9496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83272-&gt;54695</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218639 / 437560 (49.9678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138275 / 277000 (49.9188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79674-&gt;76280</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304883 / 610240 (49.9612%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193431 / 385648 (50.1574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52456-&gt;73928</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210123 / 419648 (50.0713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137101 / 274752 (49.8999%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85348-&gt;72762</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291011 / 582096 (49.9936%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209188 / 419392 (49.8789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61356-&gt;60681</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242276 / 485448 (49.9077%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172131 / 344464 (49.9707%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65059-&gt;84189</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260180 / 520472 (49.9892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181001 / 362168 (49.9771%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53785-&gt;49771</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199360 / 398168 (50.0693%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143081 / 285432 (50.1279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54169-&gt;66841</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216709 / 433352 (50.0076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144104 / 288488 (49.9515%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72493-&gt;83474</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289392 / 579944 (49.9000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197179 / 394464 (49.9866%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64843-&gt;77102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259217 / 518744 (49.9701%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170911 / 342296 (49.9308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47163-&gt;63644</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188936 / 377304 (50.0753%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121202 / 242472 (49.9860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40795-&gt;46644</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162956 / 326360 (49.9314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103606 / 207360 (49.9643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52481-&gt;68030</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209649 / 419848 (49.9345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152897 / 304936 (50.1407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71950-&gt;54444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217821 / 435552 (50.0103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149401 / 298496 (50.0513%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78646-&gt;58680</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234229 / 469440 (49.8954%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171945 / 343856 (50.0049%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71622-&gt;56392</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225973 / 451136 (50.0898%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129992 / 260144 (49.9692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64409-&gt;60859</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243144 / 486872 (49.9400%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164066 / 327976 (50.0238%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90048-&gt;73407</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293612 / 587256 (49.9973%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207287 / 414272 (50.0364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55459-&gt;74171</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221899 / 443672 (50.0142%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133839 / 268904 (49.7720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61564-&gt;64987</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246449 / 492512 (50.0392%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139354 / 278432 (50.0496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77815-&gt;53813</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215147 / 430504 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164527 / 329176 (49.9815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81536-&gt;72041</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287985 / 576328 (49.9689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188048 / 376008 (50.0117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89758-&gt;73849</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294908 / 590792 (49.9174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223163 / 446184 (50.0159%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-9, 11-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80109-&gt;68968</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275608 / 551744 (49.9522%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193563 / 387440 (49.9595%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64899-&gt;44442</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177891 / 355536 (50.0346%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120104 / 240256 (49.9900%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77987-&gt;64842</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260040 / 518736 (50.1295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215689 / 430968 (50.0476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-13, 15-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56671-&gt;56328</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224895 / 450624 (49.9075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140675 / 280528 (50.1465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76787-&gt;75664</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302903 / 605312 (50.0408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199495 / 399384 (49.9507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59129-&gt;74801</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235916 / 473032 (49.8732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164219 / 327080 (50.2076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75240-&gt;72580</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290096 / 580640 (49.9614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207986 / 415488 (50.0582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84097-&gt;54672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218720 / 437376 (50.0073%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173955 / 347872 (50.0055%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52841-&gt;69024</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211282 / 422728 (49.9806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165636 / 332056 (49.8819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56844-&gt;71872</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227631 / 454752 (50.0561%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174309 / 348240 (50.0543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91628-&gt;41157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164006 / 329256 (49.8111%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118291 / 236904 (49.9320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81486-&gt;84811</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325840 / 651888 (49.9840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225084 / 449688 (50.0534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57643-&gt;75054</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230614 / 461144 (50.0091%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170483 / 342216 (49.8174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75189-&gt;32087</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127947 / 256696 (49.8438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93194 / 186344 (50.0118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57785-&gt;44360</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177908 / 354880 (50.1319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159687 / 318568 (50.1265%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66976-&gt;67284</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268190 / 535808 (50.0534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173893 / 347472 (50.0452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73829-&gt;57730</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230930 / 461840 (50.0022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149814 / 299328 (50.0501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61717-&gt;76911</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246591 / 493736 (49.9439%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194285 / 388712 (49.9817%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75362-&gt;53097</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212350 / 424776 (49.9911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150936 / 301368 (50.0836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79266-&gt;76522</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306242 / 612176 (50.0252%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199454 / 398768 (50.0176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66445-&gt;80355</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265889 / 531560 (50.0205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181620 / 362872 (50.0507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84634-&gt;57618</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230078 / 460944 (49.9145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144751 / 288416 (50.1883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88295-&gt;72510</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290229 / 580080 (50.0326%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202974 / 405536 (50.0508%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66402-&gt;48667</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195318 / 389336 (50.1670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102831 / 205416 (50.0599%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59464-&gt;53479</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213879 / 427832 (49.9914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128391 / 258056 (49.7532%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46271-&gt;61068</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185302 / 370168 (50.0589%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157353 / 316040 (49.7890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44121-&gt;84793</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176330 / 352968 (49.9564%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137377 / 274856 (49.9814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55208-&gt;89214</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220364 / 441664 (49.8940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164931 / 330336 (49.9283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92908-&gt;49847</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199549 / 398776 (50.0404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140567 / 280824 (50.0552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75938-&gt;54784</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219251 / 438272 (50.0262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164422 / 329232 (49.9411%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70627-&gt;40071</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160538 / 320568 (50.0792%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113117 / 226728 (49.8911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60029-&gt;74827</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240224 / 480232 (50.0225%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164834 / 329304 (50.0553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69263-&gt;72778</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276857 / 554104 (49.9648%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192721 / 385672 (49.9702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67012-&gt;53261</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213267 / 426088 (50.0523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153877 / 306968 (50.1280%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53358-&gt;74593</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213536 / 426864 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149788 / 299456 (50.0200%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77173-&gt;72477</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289758 / 579816 (49.9741%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197204 / 393160 (50.1587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85636-&gt;73585</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293992 / 588680 (49.9409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199702 / 399080 (50.0406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43581-&gt;50894</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173577 / 348648 (49.7857%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85468 / 171016 (49.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70182-&gt;75246</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280587 / 561456 (49.9749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172333 / 344624 (50.0061%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71109-&gt;58123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232056 / 464984 (49.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162346 / 324056 (50.0981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-5, 7-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84782-&gt;63946</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255963 / 511568 (50.0350%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175726 / 351424 (50.0040%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45732-&gt;55516</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182757 / 365856 (49.9533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134300 / 267984 (50.1149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73936-&gt;86079</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295699 / 591488 (49.9924%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236044 / 471912 (50.0186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64410-&gt;49828</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199283 / 398624 (49.9927%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128057 / 256096 (50.0035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50361-&gt;83804</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201778 / 402888 (50.0829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126704 / 252888 (50.1028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74004-&gt;82012</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295856 / 592032 (49.9730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211219 / 421920 (50.0614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67970-&gt;74578</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271732 / 543760 (49.9728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181375 / 362304 (50.0616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53978-&gt;58681</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216274 / 431824 (50.0838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124793 / 249488 (50.0196%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57577-&gt;83393</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229985 / 460616 (49.9299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170289 / 341400 (49.8796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48752-&gt;55520</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194358 / 390016 (49.8333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133832 / 267952 (49.9463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56392-&gt;65187</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226141 / 451136 (50.1270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159341 / 318504 (50.0279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48162-&gt;75184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192804 / 385296 (50.0405%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139535 / 278224 (50.1520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71775-&gt;86648</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287261 / 574200 (50.0280%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206659 / 413544 (49.9727%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88679-&gt;40550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161991 / 324400 (49.9356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116502 / 232640 (50.0782%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65207-&gt;70585</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261008 / 521656 (50.0345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181890 / 363736 (50.0060%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72815-&gt;92660</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291145 / 582520 (49.9803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222355 / 445608 (49.8992%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49739-&gt;73058</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198849 / 397912 (49.9731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123539 / 247512 (49.9123%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41516-&gt;53112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166260 / 332128 (50.0590%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91132 / 181936 (50.0901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37480-&gt;49748</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149975 / 299840 (50.0183%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94609 / 188992 (50.0598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47658-&gt;70228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190497 / 381264 (49.9646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123787 / 247616 (49.9915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
</tbody>
</table>

