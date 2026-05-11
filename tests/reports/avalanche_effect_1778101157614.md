# RotorCipher - Avalanche effect report

## Method

- Tentativas (`trials`): `100` amostras pseudoaleatórias de password.
- Tamanho da password: `64` bytes (`512` bits).
- Perturbação: um único bit da password `A` é invertido antes do Argon2id para criar a password `B`.
- Seleção do bit: `(trial * 73 + 19) mod 512` com numeração MSB-first.
- Gerador de password: SHAKE256 com domínio `ROTORCIPHER-AVALANCHE-PASSWORD-V2`, seed aleatória do relatório e número da tentativa.
- Seed aleatória das passwords: `78a1d75dea9e31ea0c7aec581b1944e73295febf30825507592c639d3bff5e4e`.
- Salt aleatório do relatório: `6a364d1ac260f5d2f051b9e3e054f181`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Nonce aleatório do relatório: `75d6efbbf469f705c6db594cd4176629`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Saída fixa comparada depois do SHAKE256 final: `1024` bytes (`8192` bits).
- Timestamp usado no nome do arquivo: `1778101157614`.
- Arquivo gerado: `tests/reports/avalanche_effect_1778101157614.md`.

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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255.8200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11.0647</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Seed diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9648</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2.1611</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45.7031</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55.8594</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Rotor data diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0003</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.0401</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9082</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0888</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff bits</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4095.1500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47.8350</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3983.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4217.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9896</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.5839</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48.6206</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51.4771</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0008</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8023-50.1821</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.78-&gt;25.45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66400.64-&gt;67140.43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.72</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9880</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7789-50.2023</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.80-&gt;24.54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66420.98-&gt;65646.76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9961</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7940-50.1759</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.12-&gt;24.11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64463.28-&gt;64498.99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.60</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0027</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7840-50.1634</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.12-&gt;24.91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64667.52-&gt;65653.63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.01</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.00</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0166</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7423-50.2713</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.17-&gt;24.67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63648.73-&gt;65842.11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.39</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4032-4095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096-4159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160-4223</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">953939 (49.9664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4146 (50.6104%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283809-&gt;311511</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1185758 (49.9917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4047 (49.4019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304804-&gt;334155</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1313407 (49.9353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4103 (50.0854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371648-&gt;338734</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286 (55.8594%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1146037 (50.0523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4101 (50.0610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">396420-&gt;286210</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1247960 (50.0250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4059 (49.5483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;150</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311834-&gt;397426</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1096369 (50.0484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4104 (50.0977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341478-&gt;307215</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">457</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239 (46.6797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1048561 (49.9835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4129 (50.4028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294117-&gt;337839</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1296935 (50.0399%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380335-&gt;347993</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1112421 (50.0200%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4136 (50.4883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326315-&gt;294659</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1199466 (49.9197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4180 (51.0254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341168-&gt;349811</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1366421 (50.0046%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4063 (49.5972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361183-&gt;390417</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1274999 (49.9838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4141 (50.5493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355154-&gt;341389</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1112747 (50.0116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4133 (50.4517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291961-&gt;322393</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1220875 (50.0670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4088 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;141</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323432-&gt;362077</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1273797 (50.0368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">360352-&gt;343073</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1151520 (50.0059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4131 (50.4272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332213-&gt;325045</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1085015 (50.0452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4080 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338825-&gt;316417</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1078843 (49.9920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310654-&gt;299973</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285 (55.6641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">931528 (50.0019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4166 (50.8545%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245886-&gt;336572</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1225139 (50.0483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">345186-&gt;343724</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1230973 (49.9398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4057 (49.5239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;147</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308114-&gt;380467</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272 (53.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1188371 (50.0111%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4129 (50.4028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">342995-&gt;334199</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1142528 (49.9598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4074 (49.7314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334586-&gt;329412</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1232525 (49.9799%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4148 (50.6348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316603-&gt;370870</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1314610 (49.9928%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4192 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334520-&gt;379910</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">980469 (50.0282%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4079 (49.7925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291152-&gt;293092</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1115914 (49.9997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4135 (50.4761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329499-&gt;323898</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">921047 (50.0560%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4036 (49.2676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286319-&gt;298128</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1086085 (50.0070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4123 (50.3296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320165-&gt;327256</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1322229 (50.0327%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4004 (48.8770%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335764-&gt;365517</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1160289 (49.9809%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4103 (50.0854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372251-&gt;308999</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1208278 (49.9523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4169 (50.8911%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">390402-&gt;329257</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1061826 (50.0888%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4063 (49.5972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300267-&gt;288635</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1234361 (49.9709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4113 (50.2075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346242-&gt;328590</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1144197 (50.0160%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4061 (49.5728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353287-&gt;320280</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1139684 (50.0126%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4071 (49.6948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330106-&gt;316732</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1196269 (49.9817%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330546-&gt;361396</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1142334 (50.0209%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4040 (49.3164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320105-&gt;304488</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1069058 (49.9728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4047 (49.4019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339821-&gt;315616</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1005621 (49.9506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4102 (50.0732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257794-&gt;344468</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1090198 (50.0094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4088 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303647-&gt;292682</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1138425 (49.9995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4136 (50.4883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327846-&gt;382599</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1196163 (49.9197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4058 (49.5361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308407-&gt;309749</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1238816 (49.9281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4158 (50.7568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">358272-&gt;340432</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1082901 (50.0692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292419-&gt;326783</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1129784 (50.0461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4153 (50.6958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338227-&gt;328563</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1147842 (50.0519%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4069 (49.6704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319986-&gt;323664</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272 (53.1250%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1131104 (49.9082%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4038 (49.2920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331858-&gt;365573</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">451</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1206066 (50.0539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4050 (49.4385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;140</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305738-&gt;357274</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1138573 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4100 (50.0488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312485-&gt;306608</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266 (51.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1088879 (49.9895%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4217 (51.4771%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380911-&gt;298716</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1174267 (49.9370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4133 (50.4517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321996-&gt;306282</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1331281 (50.0342%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4007 (48.9136%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">387852-&gt;357045</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1163293 (49.9813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4021 (49.0845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">334974-&gt;328209</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1127933 (50.0071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3983 (48.6206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337953-&gt;281943</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239 (46.6797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1177929 (50.0478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4076 (49.7559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">339596-&gt;341511</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1278514 (49.9655%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4130 (50.4150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">408385-&gt;333790</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1116620 (49.9996%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4064 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">343781-&gt;293355</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1196277 (49.9832%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4108 (50.1465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332565-&gt;336615</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1090181 (49.9725%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4001 (48.8403%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">368919-&gt;274602</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1044655 (50.0419%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4143 (50.5737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">323069-&gt;298985</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1400228 (50.0214%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4048 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;140</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">365614-&gt;393386</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1042228 (50.0432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4031 (49.2065%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341523-&gt;298201</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1030307 (49.9441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4107 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303524-&gt;284970</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1155890 (49.9933%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4046 (49.3896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303933-&gt;360246</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274 (53.5156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1040219 (49.9692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4120 (50.2930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359562-&gt;294868</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1088504 (49.9923%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4001 (48.8403%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314737-&gt;316522</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1129481 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4156 (50.7324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300806-&gt;357522</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1161889 (49.9978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4047 (49.4019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340770-&gt;309001</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1219633 (50.0115%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4145 (50.5981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346200-&gt;331030</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1067905 (50.0484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4057 (49.5239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304056-&gt;274262</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1050193 (50.0014%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4072 (49.7070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303838-&gt;360322</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265 (51.7578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1052635 (49.9620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4133 (50.4517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302586-&gt;298636</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1219982 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4075 (49.7437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317133-&gt;352213</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1037344 (50.0183%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4136 (50.4883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302952-&gt;303278</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1218104 (50.0131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4156 (50.7324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341424-&gt;305208</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">447</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239 (46.6797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1012478 (50.0711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4110 (50.1709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292057-&gt;321128</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1005255 (49.9427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4134 (50.4639%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267125-&gt;296714</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1307514 (50.0093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4088 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359718-&gt;379453</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1097672 (50.0354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4013 (48.9868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310844-&gt;290195</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1163991 (50.0015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4054 (49.4873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330773-&gt;325693</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281 (54.8828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1045242 (50.0198%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289973-&gt;297495</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1081814 (50.0221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4079 (49.7925%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327744-&gt;306814</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">991510 (49.9165%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4069 (49.6704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257423-&gt;352863</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">980317 (49.9945%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4017 (49.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306564-&gt;271161</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1120495 (50.0284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4190 (51.1475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">313989-&gt;323816</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1244558 (49.9869%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4131 (50.4272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">345775-&gt;335766</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1114587 (49.9870%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4084 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301285-&gt;325499</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1211946 (49.9880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4036 (49.2676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">343272-&gt;335728</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1076598 (50.0393%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4147 (50.6226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306083-&gt;335038</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1157606 (49.9757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4090 (49.9268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289542-&gt;381521</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269 (52.5391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1109287 (49.9879%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4112 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307114-&gt;361708</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1328052 (49.9358%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4075 (49.7437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;142</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351064-&gt;399540</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1074611 (50.0154%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4093 (49.9634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314948-&gt;309880</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1240247 (50.0713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4159 (50.7690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;138</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321870-&gt;383418</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1008677 (49.9777%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4111 (50.1831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277256-&gt;308884</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1191432 (50.0738%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4152 (50.6836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302952-&gt;332487</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1023026 (50.0091%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4095 (49.9878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309816-&gt;330622</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1139281 (49.9558%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4073 (49.7192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327280-&gt;296419</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1165741 (49.9094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4090 (49.9268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320792-&gt;343862</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55681-&gt;36901</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147408 / 295208 (49.9336%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100249 / 201432 (49.7682%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68203-&gt;41819</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166793 / 334552 (49.8556%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135949 / 272360 (49.9152%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61150-&gt;80713</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244241 / 489200 (49.9266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166496 / 333520 (49.9208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56013-&gt;74147</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224595 / 448104 (50.1212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174947 / 349192 (50.1005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42762-&gt;77931</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170902 / 342096 (49.9573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120485 / 240608 (50.0752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60468-&gt;67757</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242026 / 483744 (50.0318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154710 / 310208 (49.8730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88480-&gt;80165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">320230 / 641320 (49.9330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228353 / 456536 (50.0186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56313-&gt;73867</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224745 / 450504 (49.8875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175430 / 350088 (50.1103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46343-&gt;50369</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185880 / 370744 (50.1370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112605 / 225880 (49.8517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53200-&gt;61997</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212877 / 425600 (50.0181%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135035 / 269704 (50.0679%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83369-&gt;63532</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253975 / 508256 (49.9699%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188344 / 377584 (49.8814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71296-&gt;76520</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284663 / 570368 (49.9087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197757 / 395984 (49.9407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-9, 11-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80947-&gt;57913</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231445 / 463304 (49.9553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157750 / 315544 (49.9930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76042-&gt;79606</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303449 / 608336 (49.8818%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214681 / 427648 (50.2004%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59994-&gt;61163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239875 / 479952 (49.9790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150935 / 301968 (49.9838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63991-&gt;40498</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162325 / 323984 (50.1028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122440 / 244928 (49.9902%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87380-&gt;74440</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">297856 / 595520 (50.0161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226305 / 453568 (49.8944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78249-&gt;72313</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289191 / 578504 (49.9895%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211128 / 422760 (49.9404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88380-&gt;51208</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205133 / 409664 (50.0735%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163510 / 327408 (49.9407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78420-&gt;47751</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191532 / 382008 (50.1382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132405 / 263992 (50.1549%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61422-&gt;74753</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245830 / 491376 (50.0289%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169474 / 339040 (49.9864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85211-&gt;91270</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341405 / 681688 (50.0823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228168 / 455624 (50.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46628-&gt;83634</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186459 / 373024 (49.9858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140927 / 281280 (50.1020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47542-&gt;73975</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189742 / 380336 (49.8880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127689 / 255376 (50.0004%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71031-&gt;73794</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284524 / 568248 (50.0704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179167 / 357976 (50.0500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67341-&gt;56728</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227012 / 453824 (50.0220%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140819 / 282288 (49.8849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74111-&gt;63554</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254741 / 508432 (50.1033%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209624 / 418992 (50.0305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46302-&gt;66529</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185598 / 370416 (50.1053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150104 / 300640 (49.9282%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-12, 14-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60326-&gt;73487</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241540 / 482608 (50.0489%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154276 / 307536 (50.1652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93398-&gt;46917</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187478 / 375336 (49.9494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143859 / 288360 (49.8887%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58789-&gt;73762</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234558 / 470312 (49.8729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137916 / 276200 (49.9334%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53960-&gt;69589</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215664 / 431680 (49.9592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125369 / 252112 (49.7275%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47353-&gt;66292</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189346 / 378824 (49.9826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163379 / 325688 (50.1643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48296-&gt;74367</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193588 / 386368 (50.1046%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123063 / 246976 (49.8279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85719-&gt;53829</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215405 / 430632 (50.0207%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171233 / 342824 (49.9478%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-14, 16-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75133-&gt;54813</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219912 / 438504 (50.1505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187635 / 374280 (50.1323%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85318-&gt;85912</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340971 / 682544 (49.9559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241230 / 482816 (49.9631%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57925-&gt;81349</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231971 / 463400 (50.0585%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163766 / 327064 (50.0715%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70056-&gt;54543</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218182 / 436344 (50.0023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131817 / 264008 (49.9292%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91903-&gt;71376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285899 / 571008 (50.0692%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235014 / 469200 (50.0882%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58416-&gt;62432</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233376 / 467328 (49.9384%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155497 / 311248 (49.9592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70661-&gt;54699</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218782 / 437592 (49.9968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167928 / 336344 (49.9275%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46985-&gt;59634</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188601 / 375880 (50.1759%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127630 / 254760 (50.0981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80588-&gt;53378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213240 / 427024 (49.9363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149189 / 298448 (49.9883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69665-&gt;64516</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258422 / 516128 (50.0694%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172487 / 343944 (50.1497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59900-&gt;78935</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239245 / 479200 (49.9259%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148738 / 297648 (49.9711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58612-&gt;63800</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233868 / 468896 (49.8763%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163856 / 328320 (49.9074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85625-&gt;62897</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250774 / 503176 (49.8382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180804 / 361752 (49.9801%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77277-&gt;59186</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236642 / 473488 (49.9785%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160743 / 321808 (49.9500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59754-&gt;84993</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238937 / 478032 (49.9835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187834 / 375072 (50.0795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92971-&gt;83794</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">335476 / 670352 (50.0448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250403 / 502256 (49.8557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85894-&gt;75462</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301332 / 603696 (49.9145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229433 / 458464 (50.0438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62703-&gt;78752</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250823 / 501624 (50.0022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147556 / 295512 (49.9323%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56180-&gt;78660</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224763 / 449440 (50.0096%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168332 / 337088 (49.9371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63435-&gt;73749</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254027 / 507480 (50.0566%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181293 / 362664 (49.9892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62641-&gt;64655</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250364 / 501128 (49.9601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185924 / 372120 (49.9635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69709-&gt;77061</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279078 / 557672 (50.0434%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187546 / 375144 (49.9931%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81689-&gt;72706</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290729 / 581648 (49.9837%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207304 / 415040 (49.9480%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50617-&gt;63787</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202042 / 404936 (49.8948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157546 / 314504 (50.0935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90498-&gt;63180</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252786 / 505440 (50.0131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204368 / 408608 (50.0157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63807-&gt;61293</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245473 / 490344 (50.0614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162956 / 326344 (49.9338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74111-&gt;85698</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296001 / 592888 (49.9253%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230761 / 461576 (49.9942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39059-&gt;36851</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147251 / 294808 (49.9481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78304 / 156840 (49.9260%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43150-&gt;75834</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172951 / 345200 (50.1017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156768 / 313968 (49.9312%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71834-&gt;62717</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251071 / 501736 (50.0405%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167346 / 334568 (50.0185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62875-&gt;66765</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251705 / 503000 (50.0408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167289 / 335000 (49.9370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64679-&gt;46057</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184316 / 368456 (50.0239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138838 / 277304 (50.0671%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46439-&gt;70903</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185878 / 371512 (50.0328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123760 / 247336 (50.0372%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76140-&gt;81486</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304873 / 609120 (50.0514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215513 / 430080 (50.1100%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-9, 11-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73299-&gt;96866</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294103 / 586392 (50.1547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215177 / 430248 (50.0123%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88812-&gt;80443</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321633 / 643544 (49.9784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245531 / 491240 (49.9819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64553-&gt;69712</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258185 / 516424 (49.9948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187897 / 376248 (49.9397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58617-&gt;62672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234567 / 468936 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187546 / 374144 (50.1267%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61102-&gt;76746</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244567 / 488816 (50.0325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139436 / 278416 (50.0819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87268-&gt;53500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214845 / 428000 (50.1974%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155916 / 311584 (50.0398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48746-&gt;60428</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195393 / 389968 (50.1049%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147301 / 295136 (49.9095%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85426-&gt;53287</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213510 / 426296 (50.0849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141792 / 283752 (49.9704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48027-&gt;62452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191774 / 384216 (49.9131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105580 / 211496 (49.9206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84756-&gt;72528</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289867 / 580224 (49.9578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224764 / 450208 (49.9245%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65258-&gt;76350</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260976 / 522064 (49.9893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189203 / 378512 (49.9860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87442-&gt;59897</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239498 / 479176 (49.9812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152189 / 304008 (50.0609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93573-&gt;53302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213264 / 426416 (50.0131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152300 / 304688 (49.9856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53349-&gt;77783</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213498 / 426792 (50.0239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166443 / 332760 (50.0189%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55389-&gt;66882</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222151 / 443112 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136608 / 273320 (49.9810%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49072-&gt;58553</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196604 / 392576 (50.0805%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141254 / 281664 (50.1498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69391-&gt;59233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236784 / 473864 (49.9688%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156350 / 313048 (49.9444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60860-&gt;64898</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243381 / 486880 (49.9879%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170118 / 341376 (49.8330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73955-&gt;44224</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177081 / 353792 (50.0523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122228 / 245024 (49.8841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58348-&gt;57337</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229352 / 458696 (50.0009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144476 / 289632 (49.8826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48100-&gt;74281</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192245 / 384800 (49.9597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144766 / 289136 (50.0685%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42606-&gt;77050</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170393 / 340848 (49.9909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114567 / 228832 (50.0660%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47959-&gt;82151</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191489 / 383672 (49.9096%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141293 / 282840 (49.9551%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52410-&gt;68109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209605 / 419280 (49.9917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127466 / 253856 (50.2119%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56938-&gt;43925</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175910 / 351400 (50.0598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129947 / 259624 (50.0520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45973-&gt;65337</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184131 / 367784 (50.0650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121286 / 241752 (50.1696%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56688-&gt;79636</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226828 / 453504 (50.0168%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194401 / 388640 (50.0208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100280-&gt;89896</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">360430 / 719168 (50.1176%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277902 / 556080 (49.9752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45739-&gt;49688</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183243 / 365912 (50.0784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131212 / 262584 (49.9695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73639-&gt;84477</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294244 / 589112 (49.9470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187775 / 376616 (49.8585%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68840-&gt;40027</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160394 / 320216 (50.0893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99106 / 198264 (49.9869%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60159-&gt;84022</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240546 / 481272 (49.9813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177213 / 354328 (50.0138%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65589-&gt;80752</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262272 / 524712 (49.9840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150316 / 300808 (49.9707%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77853-&gt;84364</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310371 / 622824 (49.8329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220371 / 441480 (49.9164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53908-&gt;79426</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215167 / 431264 (49.8922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151231 / 302720 (49.9574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50605-&gt;51903</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202617 / 404840 (50.0487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126845 / 253864 (49.9657%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58306-&gt;87428</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233477 / 466448 (50.0542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184662 / 369264 (50.0081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67640-&gt;54833</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219441 / 438664 (50.0248%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145666 / 291416 (49.9856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55986-&gt;64036</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223993 / 447888 (50.0109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150452 / 300560 (50.0572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82346-&gt;56956</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227479 / 455648 (49.9243%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186813 / 373376 (50.0335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78717-&gt;70946</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283981 / 567568 (50.0347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184668 / 369472 (49.9816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61594-&gt;63099</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246348 / 492752 (49.9943%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176343 / 353440 (49.8933%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68981-&gt;50128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200299 / 401024 (49.9469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148144 / 296208 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83564-&gt;53693</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214228 / 429544 (49.8734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147475 / 295128 (49.9698%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71455-&gt;88644</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285725 / 571640 (49.9834%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177067 / 354920 (49.8893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48992-&gt;73848</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195928 / 391936 (49.9898%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146401 / 293120 (49.9458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76848-&gt;102231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307193 / 614784 (49.9676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225253 / 449744 (50.0847%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37845-&gt;55658</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150887 / 302760 (49.8372%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91748 / 184376 (49.7614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74928-&gt;85240</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300070 / 599424 (50.0597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215701 / 431232 (50.0197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70359-&gt;79466</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281928 / 562872 (50.0874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197377 / 395328 (49.9274%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56623-&gt;48275</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192447 / 386200 (49.8309%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141496 / 282904 (50.0156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77833-&gt;90912</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311459 / 622664 (50.0204%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210926 / 422456 (49.9285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84858-&gt;82564</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329960 / 660512 (49.9552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225072 / 449696 (50.0498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55745-&gt;52219</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209316 / 417752 (50.1053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127640 / 254984 (50.0580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47867-&gt;61361</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191090 / 382936 (49.9013%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123747 / 247512 (49.9964%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68217-&gt;92854</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272785 / 545736 (49.9848%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190714 / 381816 (49.9492%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42556-&gt;69994</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170084 / 340448 (49.9589%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111561 / 223216 (49.9789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85421-&gt;40558</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162207 / 324464 (49.9923%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116076 / 231904 (50.0535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53619-&gt;52309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209579 / 418472 (50.0820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145918 / 292168 (49.9432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51120-&gt;64469</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204488 / 408960 (50.0020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146430 / 292864 (49.9993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58436-&gt;65762</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234111 / 467488 (50.0785%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157747 / 315440 (50.0086%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65336-&gt;74511</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261157 / 522688 (49.9642%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166159 / 332720 (49.9396%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59493-&gt;37353</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149379 / 298824 (49.9890%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109336 / 219032 (49.9178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73723-&gt;64171</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257144 / 513368 (50.0896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205365 / 411240 (49.9380%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-16, 18-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54574-&gt;90317</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217919 / 436592 (49.9136%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179311 / 359472 (49.8818%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76373-&gt;57546</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230315 / 460368 (50.0285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155576 / 312496 (49.7850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44305-&gt;67972</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177126 / 354440 (49.9735%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126292 / 252488 (50.0190%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70973-&gt;49955</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199653 / 399640 (49.9582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128085 / 256696 (49.8975%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87495-&gt;52198</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208630 / 417584 (49.9612%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164425 / 328656 (50.0295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41615-&gt;70186</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167004 / 332920 (50.1634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121064 / 241704 (50.0877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41931-&gt;57817</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168634 / 335448 (50.2713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122888 / 244216 (50.3194%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60051-&gt;53176</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212966 / 425408 (50.0616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151256 / 302080 (50.0715%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62784-&gt;88901</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250867 / 502272 (49.9464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182570 / 365760 (49.9152%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53399-&gt;83055</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213612 / 427192 (50.0037%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165224 / 330968 (49.9214%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60531-&gt;57326</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229299 / 458608 (49.9989%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162379 / 325080 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83400-&gt;44798</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179341 / 358384 (50.0416%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151471 / 303472 (49.9127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19, 21-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79408-&gt;84678</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317859 / 635264 (50.0357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234713 / 469664 (49.9747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53952-&gt;78037</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215973 / 431616 (50.0382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131854 / 263824 (49.9780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58477-&gt;55010</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219959 / 440080 (49.9816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129966 / 261024 (49.7908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69722-&gt;75543</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279049 / 557776 (50.0289%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202654 / 405488 (49.9778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74205-&gt;72249</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289389 / 577992 (50.0680%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218384 / 437880 (49.8730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93076-&gt;57462</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229377 / 459696 (49.8975%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194143 / 387456 (50.1071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64369-&gt;83185</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257174 / 514952 (49.9414%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131223 / 263656 (49.7705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76922-&gt;62027</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247705 / 496216 (49.9188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196067 / 393448 (49.8330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74588-&gt;53704</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215392 / 429632 (50.1341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178163 / 356432 (49.9851%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63296-&gt;52621</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210641 / 420968 (50.0373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151679 / 303320 (50.0063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89382-&gt;51811</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207028 / 414488 (49.9479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146740 / 292952 (50.0901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61774-&gt;73546</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247038 / 494192 (49.9883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151817 / 303824 (49.9687%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94420-&gt;60830</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243358 / 486640 (50.0078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180272 / 361328 (49.8915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76201-&gt;59318</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237212 / 474544 (49.9874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153604 / 308432 (49.8016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68625-&gt;83752</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273642 / 549000 (49.8437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178522 / 357000 (50.0062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52211-&gt;60037</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209329 / 417688 (50.1161%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117950 / 235192 (50.1505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51800-&gt;49282</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197240 / 394256 (50.0284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130819 / 261520 (50.0226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75262-&gt;47991</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192043 / 383928 (50.0206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125754 / 252056 (49.8913%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54244-&gt;70067</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217492 / 433952 (50.1189%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152081 / 304368 (49.9662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66750-&gt;61258</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245722 / 490064 (50.1408%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168892 / 338096 (49.9539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62524-&gt;56842</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227262 / 454736 (49.9767%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166953 / 334800 (49.8665%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70115-&gt;77625</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280357 / 560920 (49.9816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195981 / 391816 (50.0186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75369-&gt;55615</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222246 / 444920 (49.9519%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121741 / 243480 (50.0004%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86981-&gt;74945</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299450 / 599560 (49.9450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208726 / 418072 (49.9259%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51253-&gt;63563</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205046 / 410024 (50.0083%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123952 / 247800 (50.0210%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78484-&gt;62683</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251254 / 501464 (50.1041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163689 / 327096 (50.0431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92665-&gt;64316</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257265 / 514528 (50.0002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221528 / 443264 (49.9765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70308-&gt;47129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188372 / 377032 (49.9618%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129345 / 258616 (50.0143%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56085-&gt;66317</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224397 / 448680 (50.0127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167051 / 334120 (49.9973%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55745-&gt;79835</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222909 / 445960 (49.9841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175236 / 350856 (49.9453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88268-&gt;71255</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285283 / 570040 (50.0461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237052 / 473896 (50.0219%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44466-&gt;66588</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178130 / 355728 (50.0748%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126270 / 253040 (49.9012%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88479-&gt;60430</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241723 / 483440 (50.0006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177495 / 354592 (50.0561%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53700-&gt;63461</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214650 / 429600 (49.9651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141864 / 284752 (49.8202%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55193-&gt;54998</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219898 / 439984 (49.9786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167332 / 335520 (49.8724%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65397-&gt;69453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261049 / 523176 (49.8970%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218130 / 436232 (50.0032%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42593-&gt;63319</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170813 / 340744 (50.1294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96811 / 193576 (50.0119%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79906-&gt;60743</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242432 / 485944 (49.8889%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169265 / 337096 (50.2127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49166-&gt;86603</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197088 / 393328 (50.1078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131876 / 263312 (50.0836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93484-&gt;81278</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324887 / 650224 (49.9654%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244333 / 488464 (50.0207%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66993-&gt;49389</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197882 / 395112 (50.0825%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123963 / 248328 (49.9191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68546-&gt;81127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273932 / 548368 (49.9540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172279 / 346304 (49.7479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65522-&gt;54992</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220102 / 439936 (50.0305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130267 / 260016 (50.0996%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57796-&gt;64239</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231200 / 462368 (50.0035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153899 / 307408 (50.0634%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61248-&gt;54741</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219218 / 437928 (50.0580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126828 / 253832 (49.9653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53365-&gt;67931</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213252 / 426920 (49.9513%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161640 / 323224 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61760-&gt;73655</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247039 / 494080 (49.9998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188308 / 377104 (49.9353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-3, 5-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89309-&gt;46271</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185268 / 370168 (50.0497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129578 / 258568 (50.1137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57835-&gt;79580</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231381 / 462680 (50.0089%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171610 / 343624 (49.9412%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77552-&gt;48179</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192118 / 385432 (49.8448%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109846 / 220088 (49.9100%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55958-&gt;77960</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223878 / 447664 (50.0103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171468 / 344336 (49.7967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51739-&gt;68930</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206642 / 413912 (49.9241%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147977 / 296392 (49.9261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48089-&gt;83877</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191803 / 384712 (49.8563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145653 / 291016 (50.0498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51680-&gt;69513</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206782 / 413440 (50.0150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121425 / 242928 (49.9839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50328-&gt;44188</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176516 / 353504 (49.9332%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114042 / 228624 (49.8819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68231-&gt;59193</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236297 / 473544 (49.8997%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175764 / 352136 (49.9137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67074-&gt;47493</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190439 / 379944 (50.1229%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119687 / 239144 (50.0481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56423-&gt;69711</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225576 / 451384 (49.9743%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160292 / 319896 (50.1075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46006-&gt;52902</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183981 / 368048 (49.9883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129035 / 258064 (50.0012%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65913-&gt;63383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253905 / 507064 (50.0736%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194627 / 387160 (50.2704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51423-&gt;71040</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205810 / 411384 (50.0287%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121821 / 243144 (50.1024%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45178-&gt;71735</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181079 / 361424 (50.1015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139731 / 279184 (50.0498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42164-&gt;93980</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168734 / 337312 (50.0231%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134124 / 268640 (49.9270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99491-&gt;58471</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233473 / 467768 (49.9121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181275 / 362680 (49.9821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89590-&gt;87373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349329 / 698984 (49.9767%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216301 / 432664 (49.9928%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78078-&gt;69193</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276847 / 553544 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209390 / 419464 (49.9185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43145-&gt;43875</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171817 / 345160 (49.7789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146191 / 292936 (49.9054%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72183-&gt;78550</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288109 / 577464 (49.8921%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197683 / 396328 (49.8786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48800-&gt;50372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195244 / 390400 (50.0113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138916 / 277584 (50.0447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66201-&gt;67759</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264146 / 529608 (49.8758%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167298 / 334776 (49.9731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86438-&gt;68124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271925 / 544992 (49.8952%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171887 / 343808 (49.9951%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82652-&gt;70996</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282994 / 567968 (49.8257%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238418 / 476240 (50.0626%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50418-&gt;70683</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201942 / 403344 (50.0669%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145580 / 291008 (50.0261%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66806-&gt;48654</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194677 / 389232 (50.0157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133226 / 266608 (49.9707%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71958-&gt;81975</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">287278 / 575664 (49.9038%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201479 / 403248 (49.9640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18, 20-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60888-&gt;65327</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244212 / 487104 (50.1355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160994 / 321400 (50.0915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75971-&gt;66998</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268485 / 535984 (50.0920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190799 / 381264 (50.0438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67358-&gt;54263</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217168 / 434104 (50.0267%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147252 / 294200 (50.0517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47209-&gt;69015</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188620 / 377672 (49.9428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113457 / 227976 (49.7671%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40993-&gt;71180</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164416 / 327944 (50.1354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121622 / 242136 (50.2288%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58362-&gt;64282</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234298 / 466896 (50.1821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117216 / 233824 (50.1300%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63374-&gt;76670</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253931 / 506992 (50.0858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165120 / 330992 (49.8864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89964-&gt;54278</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217587 / 434224 (50.1094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179502 / 358992 (50.0017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69331-&gt;48976</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195413 / 391808 (49.8747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142192 / 284224 (50.0281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57196-&gt;84357</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228555 / 457568 (49.9500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156260 / 312272 (50.0397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63041-&gt;78905</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251814 / 504328 (49.9306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168095 / 335272 (50.1369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47632-&gt;55585</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191299 / 381056 (50.2023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117957 / 235680 (50.0496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67385-&gt;80569</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269790 / 539080 (50.0464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215470 / 430760 (50.0209%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67787-&gt;52639</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210997 / 421112 (50.1047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136885 / 274168 (49.9274%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74141-&gt;55966</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223942 / 447728 (50.0174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150789 / 301664 (49.9857%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80989-&gt;51351</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205348 / 410808 (49.9864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155980 / 312072 (49.9821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68657-&gt;91009</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273825 / 549256 (49.8538%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202396 / 404648 (50.0178%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70072-&gt;51148</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204290 / 409184 (49.9262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144397 / 288656 (50.0239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61390-&gt;89015</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245057 / 491120 (49.8976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175700 / 351392 (50.0011%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50750-&gt;83050</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202584 / 406000 (49.8975%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130380 / 260080 (50.1307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79697-&gt;78826</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316052 / 630608 (50.1186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216597 / 433816 (49.9283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70750-&gt;72967</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282728 / 566000 (49.9519%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183171 / 364912 (50.1959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49260-&gt;78953</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197183 / 394080 (50.0363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128333 / 256256 (50.0800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59142-&gt;55467</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222579 / 443736 (50.1602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175824 / 351424 (50.0319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46889-&gt;71061</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187524 / 375112 (49.9915%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161722 / 323816 (49.9426%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51467-&gt;50763</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202710 / 406104 (49.9158%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134058 / 268040 (50.0142%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41795-&gt;51925</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167098 / 334360 (49.9755%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113868 / 227560 (50.0387%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69512-&gt;49589</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198219 / 396712 (49.9655%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139000 / 278136 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82651-&gt;94281</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330549 / 661208 (49.9917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271502 / 542520 (50.0446%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67060-&gt;60050</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239997 / 480400 (49.9577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131247 / 261744 (50.1433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63143-&gt;39761</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158514 / 318088 (49.8334%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114909 / 229352 (50.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87250-&gt;58090</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232404 / 464720 (50.0095%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173195 / 345904 (50.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82298-&gt;61829</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247235 / 494632 (49.9836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160945 / 321464 (50.0663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90283-&gt;54660</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218896 / 437280 (50.0585%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149390 / 298944 (49.9726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57937-&gt;84376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231830 / 463496 (50.0177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163301 / 326344 (50.0395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69449-&gt;50844</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203800 / 406752 (50.1042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130187 / 260992 (49.8816%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69280-&gt;59826</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238753 / 478608 (49.8849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162963 / 326800 (49.8663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63437-&gt;69520</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253178 / 507496 (49.8877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152196 / 305672 (49.7906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55101-&gt;61346</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219665 / 440808 (49.8324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120984 / 242184 (49.9554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64729-&gt;64746</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258871 / 517832 (49.9913%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175033 / 350856 (49.8874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17, 19-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88635-&gt;60232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241328 / 481856 (50.0830%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157286 / 313568 (50.1601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87211-&gt;60822</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243152 / 486576 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161678 / 323648 (49.9549%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82929-&gt;82462</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330026 / 659696 (50.0270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219798 / 439160 (50.0496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59899-&gt;71434</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239843 / 479192 (50.0515%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169173 / 337776 (50.0844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69178-&gt;82095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276932 / 553424 (50.0398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205584 / 411352 (49.9776%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67869-&gt;60553</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242023 / 484424 (49.9610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184500 / 368744 (50.0347%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41566-&gt;65996</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165781 / 332528 (49.8547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105374 / 210896 (49.9649%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69963-&gt;61771</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247149 / 494168 (50.0132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161377 / 322840 (49.9867%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96340-&gt;67806</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271113 / 542448 (49.9795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218091 / 436800 (49.9293%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59236-&gt;72083</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237227 / 473888 (50.0597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122268 / 244256 (50.0573%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75933-&gt;67898</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271635 / 543184 (50.0079%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162958 / 326784 (49.8672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71148-&gt;54856</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219568 / 438848 (50.0328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161239 / 321872 (50.0941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55487-&gt;50654</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201889 / 405232 (49.8206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100579 / 200936 (50.0552%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74907-&gt;70246</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281155 / 561968 (50.0304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211447 / 423952 (49.8752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">2-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60478-&gt;38289</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153686 / 306312 (50.1730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110405 / 219736 (50.2444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84969-&gt;71087</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285327 / 568696 (50.1721%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212361 / 425896 (49.8622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49580-&gt;72342</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198484 / 396640 (50.0413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135660 / 272352 (49.8105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60546-&gt;43701</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174796 / 349608 (49.9977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133886 / 268248 (49.9113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85858-&gt;71190</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284806 / 569520 (50.0081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210725 / 421984 (49.9367%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58643-&gt;83191</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234516 / 469144 (49.9881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146109 / 291816 (50.0689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70035-&gt;83976</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280042 / 560280 (49.9825%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181937 / 362776 (50.1513%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97533-&gt;55053</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219385 / 440424 (49.8122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161727 / 323480 (49.9960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87969-&gt;70861</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283353 / 566888 (49.9839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198314 / 397528 (49.8868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62648-&gt;55601</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222574 / 444808 (50.0382%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164922 / 330576 (49.8893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90200-&gt;68299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273160 / 546392 (49.9934%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196577 / 393240 (49.9891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56297-&gt;59808</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225289 / 450376 (50.0224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151917 / 302632 (50.1986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46647-&gt;57334</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186488 / 373176 (49.9732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126343 / 253048 (49.9285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72539-&gt;59173</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236467 / 473384 (49.9525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147390 / 295352 (49.9032%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17, 19-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90830-&gt;48129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192669 / 385032 (50.0397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137798 / 275592 (50.0007%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77468-&gt;68911</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275707 / 551288 (50.0114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162196 / 324536 (49.9778%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62123-&gt;55664</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222837 / 445312 (50.0406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132191 / 263296 (50.2062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79550-&gt;52885</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211288 / 423080 (49.9404%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133128 / 265944 (50.0587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49804-&gt;86225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199063 / 398432 (49.9616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145601 / 292176 (49.8333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52232-&gt;51961</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207497 / 415688 (49.9165%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119692 / 239776 (49.9183%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88856-&gt;89880</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">355592 / 710848 (50.0236%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261738 / 523680 (49.9805%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68639-&gt;35627</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142414 / 285016 (49.9670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119992 / 240360 (49.9218%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79886-&gt;81793</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319416 / 639088 (49.9800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237876 / 476296 (49.9429%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60763-&gt;39384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157484 / 315072 (49.9835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127993 / 255120 (50.1697%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85264-&gt;71124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284032 / 568992 (49.9185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209763 / 420064 (49.9360%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74367-&gt;46674</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186835 / 373392 (50.0372%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147664 / 294976 (50.0597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57269-&gt;63345</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229220 / 458152 (50.0314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145577 / 292072 (49.8428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70141-&gt;55478</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222194 / 443824 (50.0635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164556 / 329680 (49.9139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55540-&gt;68364</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222240 / 444320 (50.0180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184901 / 369312 (50.0663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90412-&gt;42951</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171797 / 343608 (49.9980%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135167 / 269800 (50.0990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49707-&gt;68847</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199204 / 397656 (50.0946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132730 / 266216 (49.8580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62126-&gt;57549</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229833 / 460392 (49.9212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141963 / 283432 (50.0871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74854-&gt;85412</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299883 / 598832 (50.0780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212191 / 424320 (50.0073%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84217-&gt;92857</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">337192 / 673736 (50.0481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271790 / 544392 (49.9254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78906-&gt;67776</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270853 / 542208 (49.9537%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178279 / 356656 (49.9863%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65511-&gt;89792</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262467 / 524088 (50.0807%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218691 / 436472 (50.1042%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58316-&gt;50397</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201838 / 403176 (50.0620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131840 / 263592 (50.0167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83882-&gt;68439</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274422 / 547512 (50.1216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217850 / 435720 (49.9977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74291-&gt;46985</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187935 / 375880 (49.9987%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151301 / 302696 (49.9845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44911-&gt;82780</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179528 / 359288 (49.9677%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123473 / 247256 (49.9373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80123-&gt;49600</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198505 / 396800 (50.0265%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157867 / 315136 (50.0949%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50331-&gt;77436</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201254 / 402648 (49.9826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133087 / 265848 (50.0613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85446-&gt;56422</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225981 / 451376 (50.0649%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136850 / 273632 (50.0124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46591-&gt;40623</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162277 / 324984 (49.9338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114090 / 227752 (50.0940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59472-&gt;52771</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211113 / 422168 (50.0069%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140374 / 281056 (49.9452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61684-&gt;57718</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229682 / 461744 (49.7423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139851 / 280528 (49.8528%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">2-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48116-&gt;80528</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192437 / 384928 (49.9930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120892 / 242224 (49.9092%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41091-&gt;77409</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164083 / 328728 (49.9145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116414 / 232952 (49.9734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80638-&gt;65716</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262662 / 525728 (49.9616%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185063 / 370432 (49.9587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83024-&gt;84223</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332338 / 664192 (50.0364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212823 / 425480 (50.0195%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51064-&gt;52370</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204370 / 408512 (50.0279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146724 / 293136 (50.0532%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84795-&gt;64698</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258585 / 517584 (49.9600%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179009 / 359232 (49.8310%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52315-&gt;86968</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208617 / 418520 (49.8464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141207 / 282936 (49.9078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81936-&gt;46134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184888 / 369072 (50.0954%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138089 / 275936 (50.0439%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66159-&gt;48995</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195772 / 391960 (49.9469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100168 / 199976 (50.0900%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74357-&gt;48073</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192357 / 384584 (50.0169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111555 / 223816 (49.8423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78673-&gt;61027</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243921 / 488216 (49.9617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167753 / 335848 (49.9491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53137-&gt;67384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212526 / 425096 (49.9948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144657 / 289768 (49.9217%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58088-&gt;63251</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232448 / 464704 (50.0207%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182208 / 364336 (50.0110%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44619-&gt;69563</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178263 / 356952 (49.9403%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123622 / 246952 (50.0591%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80220-&gt;55297</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221346 / 442376 (50.0357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144877 / 289912 (49.9728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86802-&gt;91034</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">347284 / 694416 (50.0109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228712 / 457360 (50.0070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56277-&gt;75553</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224945 / 450216 (49.9638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149071 / 298344 (49.9661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41568-&gt;63891</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166274 / 332544 (50.0006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124545 / 250064 (49.8052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43191-&gt;72539</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172862 / 345528 (50.0284%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109500 / 219064 (49.9854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72968-&gt;54505</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218116 / 436040 (50.0220%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174034 / 349144 (49.8459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86436-&gt;73791</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294650 / 590328 (49.9129%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195298 / 390672 (49.9903%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61216-&gt;67020</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244758 / 489728 (49.9784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153302 / 305088 (50.2485%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64523-&gt;68508</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258473 / 516184 (50.0738%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184757 / 369824 (49.9581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77310-&gt;39670</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158884 / 317360 (50.0643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119872 / 239984 (49.9500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51285-&gt;60012</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205124 / 410280 (49.9961%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147500 / 295536 (49.9093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69521-&gt;76857</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277473 / 556168 (49.8901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207081 / 413432 (50.0883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69118-&gt;55205</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220908 / 441640 (50.0199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154929 / 309896 (49.9939%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81796-&gt;54347</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217635 / 434776 (50.0568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177054 / 354008 (50.0141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64902-&gt;66349</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260139 / 519216 (50.1023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172739 / 344936 (50.0786%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60863-&gt;78272</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243478 / 486904 (50.0053%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207938 / 416280 (49.9515%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60506-&gt;57263</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228667 / 458104 (49.9160%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171519 / 342848 (50.0277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44662-&gt;51188</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179115 / 357296 (50.1307%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128367 / 256656 (50.0152%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78995-&gt;54894</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219730 / 439152 (50.0351%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157104 / 314512 (49.9517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59214-&gt;49220</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197430 / 393760 (50.1397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138966 / 277440 (50.0887%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60679-&gt;61697</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242963 / 485432 (50.0509%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147093 / 294824 (49.8918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104323-&gt;63026</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252023 / 504208 (49.9839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195579 / 390864 (50.0376%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70554-&gt;71669</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282261 / 564432 (50.0080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187916 / 375944 (49.9851%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43547-&gt;61944</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174502 / 348376 (50.0901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129379 / 259000 (49.9533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40543-&gt;79930</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162517 / 324344 (50.1064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132544 / 264856 (50.0438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44871-&gt;83753</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178890 / 358968 (49.8345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137853 / 276184 (49.9135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74420-&gt;71670</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286881 / 573360 (50.0351%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202688 / 405536 (49.9803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56045-&gt;47501</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189656 / 380008 (49.9084%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133358 / 267288 (49.8930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50945-&gt;60121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204014 / 407560 (50.0574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141579 / 283640 (49.9150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86456-&gt;58523</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233247 / 468184 (49.8195%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174367 / 347768 (50.1389%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34720-&gt;60821</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138837 / 277760 (49.9845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119715 / 238984 (50.0933%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60664-&gt;79268</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243010 / 485312 (50.0729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152989 / 304944 (50.1695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56803-&gt;52462</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209259 / 419696 (49.8597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167818 / 335984 (49.9482%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-3, 5-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60891-&gt;81002</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243658 / 487128 (50.0193%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181784 / 363784 (49.9703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76968-&gt;69097</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276414 / 552776 (50.0047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176913 / 354008 (49.9743%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61807-&gt;70384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247641 / 494456 (50.0835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183339 / 367120 (49.9398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42399-&gt;66881</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169335 / 339192 (49.9231%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120638 / 241304 (49.9942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81268-&gt;53361</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213341 / 426888 (49.9759%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149519 / 299528 (49.9182%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70574-&gt;65480</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262077 / 523840 (50.0300%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176811 / 354464 (49.8812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39837-&gt;59392</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159523 / 318696 (50.0549%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98736 / 197336 (50.0345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68874-&gt;58164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233068 / 465312 (50.0885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127642 / 255568 (49.9444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59300-&gt;60062</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237494 / 474400 (50.0620%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149701 / 299200 (50.0338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64462-&gt;58938</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236179 / 471504 (50.0906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154121 / 307248 (50.1618%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54173-&gt;52447</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209440 / 419576 (49.9171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138166 / 275240 (50.1984%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76335-&gt;56043</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224014 / 448344 (49.9648%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164925 / 329944 (49.9858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87154-&gt;77718</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310977 / 621744 (50.0169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212447 / 424832 (50.0073%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44413-&gt;71779</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177806 / 355304 (50.0433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118299 / 236616 (49.9962%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77266-&gt;42028</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168645 / 336224 (50.1585%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129001 / 258208 (49.9601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62212-&gt;66458</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249118 / 497696 (50.0542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187634 / 375824 (49.9260%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68354-&gt;64295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257260 / 514360 (50.0156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187739 / 375096 (50.0509%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39812-&gt;76568</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159649 / 318496 (50.1259%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119618 / 239296 (49.9875%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47867-&gt;83312</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190808 / 382936 (49.8276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129620 / 258232 (50.1952%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46720-&gt;51820</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186949 / 373760 (50.0185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125459 / 249888 (50.2061%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67524-&gt;64305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256836 / 514440 (49.9254%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155356 / 311264 (49.9113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57433-&gt;45129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180715 / 361032 (50.0551%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105240 / 211208 (49.8277%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47581-&gt;52148</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189947 / 380648 (49.9010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117972 / 236616 (49.8580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81316-&gt;73083</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292353 / 584664 (50.0036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204453 / 408784 (50.0149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81566-&gt;69843</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278749 / 558744 (49.8885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222600 / 445192 (50.0009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81563-&gt;68619</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274791 / 548952 (50.0574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220399 / 440008 (50.0898%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77217-&gt;87672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309275 / 617736 (50.0659%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229193 / 457368 (50.1113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38056-&gt;80236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152346 / 304448 (50.0401%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116312 / 231872 (50.1622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49876-&gt;56925</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200062 / 399008 (50.1398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108481 / 216464 (50.1150%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74349-&gt;57650</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230123 / 461200 (49.8966%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139152 / 278032 (50.0489%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79431-&gt;70994</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284146 / 567952 (50.0299%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180588 / 360520 (50.0910%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57932-&gt;46448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185899 / 371584 (50.0288%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138295 / 276848 (49.9534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49256-&gt;58178</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197442 / 394048 (50.1061%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136526 / 273248 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63603-&gt;84333</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254442 / 508824 (50.0059%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184664 / 369048 (50.0379%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85224-&gt;81877</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">327409 / 655016 (49.9849%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207563 / 415192 (49.9921%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59605-&gt;60170</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238777 / 476840 (50.0749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170411 / 340344 (50.0702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39916-&gt;53325</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159578 / 319328 (49.9731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126703 / 253296 (50.0217%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82425-&gt;45988</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183785 / 367904 (49.9546%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123617 / 248176 (49.8102%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61841-&gt;57023</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228103 / 456184 (50.0024%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151234 / 301416 (50.1745%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18, 20-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77988-&gt;54040</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216399 / 432320 (50.0553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143104 / 286176 (50.0056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49141-&gt;53090</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196344 / 393128 (49.9440%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133337 / 266864 (49.9644%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50898-&gt;64167</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203775 / 407184 (50.0449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154083 / 309168 (49.8380%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50105-&gt;69175</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200621 / 400840 (50.0501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143188 / 286856 (49.9163%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54106-&gt;65170</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216621 / 432848 (50.0455%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180816 / 361664 (49.9956%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70095-&gt;53061</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212044 / 424488 (49.9529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153679 / 307144 (50.0348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73648-&gt;68541</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274994 / 548328 (50.1514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185574 / 370760 (50.0523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76469-&gt;41200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164646 / 329600 (49.9533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121048 / 241504 (50.1226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53426-&gt;78842</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213509 / 427408 (49.9544%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144850 / 289456 (50.0421%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51621-&gt;77576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206361 / 412968 (49.9702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160212 / 321256 (49.8705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32378-&gt;82013</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129111 / 259024 (49.8452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119252 / 238720 (49.9548%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56884-&gt;80482</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226696 / 455072 (49.8154%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144756 / 289744 (49.9600%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64945-&gt;70328</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259423 / 519560 (49.9313%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176539 / 353240 (49.9771%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-13, 15-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51595-&gt;42464</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169919 / 339712 (50.0185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122929 / 246096 (49.9516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50234-&gt;64305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200381 / 401872 (49.8619%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133104 / 266304 (49.9820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53895-&gt;45881</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183587 / 367048 (50.0172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126690 / 253864 (49.9047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51331-&gt;37536</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149868 / 300288 (49.9081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107255 / 214608 (49.9772%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61948-&gt;73932</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248236 / 495584 (50.0896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161000 / 322160 (49.9752%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89156-&gt;49507</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198245 / 396056 (50.0548%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124215 / 248264 (50.0334%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50133-&gt;69870</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200741 / 401064 (50.0521%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106695 / 213880 (49.8854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50712-&gt;58395</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202391 / 405696 (49.8874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132342 / 264672 (50.0023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64508-&gt;80939</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258700 / 516064 (50.1294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187312 / 374544 (50.0107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92441-&gt;68075</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272383 / 544600 (50.0152%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210701 / 421864 (49.9452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56195-&gt;46537</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186280 / 372296 (50.0355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130708 / 261320 (50.0184%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-16, 18-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58055-&gt;50790</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203239 / 406320 (50.0194%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129872 / 259184 (50.1080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70766-&gt;80250</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283091 / 566128 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212067 / 423360 (50.0914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60988-&gt;76049</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243910 / 487904 (49.9914%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202456 / 405440 (49.9349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72597-&gt;67253</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268604 / 538024 (49.9242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180119 / 359640 (50.0831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83369-&gt;61424</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245714 / 491392 (50.0037%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171478 / 343728 (49.8877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77108-&gt;71588</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286124 / 572704 (49.9602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193028 / 385808 (50.0321%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71128-&gt;60998</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243730 / 487984 (49.9463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173494 / 346816 (50.0248%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55709-&gt;69246</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222633 / 445672 (49.9545%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163006 / 325288 (50.1113%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60719-&gt;53803</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215395 / 430424 (50.0425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148572 / 298120 (49.8363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36621-&gt;69864</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146705 / 292968 (50.0754%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111042 / 221496 (50.1327%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82526-&gt;84108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329733 / 660208 (49.9438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233598 / 467456 (49.9722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68820-&gt;85130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275551 / 550560 (50.0492%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204664 / 409664 (49.9590%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47199-&gt;61976</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189210 / 377592 (50.1096%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79087 / 158648 (49.8506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75480-&gt;58531</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233717 / 468248 (49.9131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151195 / 302488 (49.9838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69247-&gt;45983</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183735 / 367864 (49.9464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149300 / 299256 (49.8904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73743-&gt;54619</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218746 / 436952 (50.0618%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134765 / 269752 (49.9589%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55065-&gt;60874</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220364 / 440520 (50.0236%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152997 / 305904 (50.0147%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36594-&gt;85638</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145773 / 292752 (49.7940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126499 / 253520 (49.8970%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79423-&gt;61402</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246044 / 491216 (50.0888%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161180 / 322576 (49.9665%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61258-&gt;72505</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245671 / 490064 (50.1304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148843 / 297392 (50.0494%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51207-&gt;66951</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204018 / 409656 (49.8023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141840 / 283368 (50.0551%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55400-&gt;82444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221576 / 443200 (49.9946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158199 / 315152 (50.1977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64053-&gt;85651</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256478 / 512424 (50.0519%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178375 / 356504 (50.0345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57869-&gt;58484</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231827 / 462952 (50.0758%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137292 / 275984 (49.7464%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61013-&gt;87991</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243707 / 488104 (49.9293%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157348 / 313224 (50.2350%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45701-&gt;70846</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182936 / 365608 (50.0361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93090 / 186056 (50.0333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49725-&gt;63329</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199455 / 397800 (50.1395%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145552 / 291736 (49.8917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84093-&gt;54368</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217411 / 434944 (49.9860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112736 / 225136 (50.0746%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60254-&gt;90184</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240476 / 482032 (49.8880%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182814 / 365072 (50.0761%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67341-&gt;82981</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269009 / 538728 (49.9341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193523 / 387576 (49.9316%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84816-&gt;96698</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338870 / 678528 (49.9419%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250359 / 499728 (50.0991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59196-&gt;78049</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236332 / 473568 (49.9046%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153132 / 306704 (49.9283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72397-&gt;77777</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289528 / 579176 (49.9896%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237395 / 473928 (50.0909%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88907-&gt;70283</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">280648 / 562264 (49.9139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200644 / 401192 (50.0120%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45748-&gt;76733</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182674 / 365984 (49.9131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116527 / 232976 (50.0167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56821-&gt;71345</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227345 / 454568 (50.0134%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149768 / 299256 (50.0468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19, 21-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91745-&gt;52236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209579 / 417888 (50.1520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143931 / 288000 (49.9760%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50820-&gt;67518</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203079 / 406560 (49.9506%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161808 / 323248 (50.0569%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62621-&gt;55752</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222758 / 446016 (49.9439%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163152 / 325280 (50.1574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52941-&gt;63029</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211850 / 423528 (50.0203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135463 / 270552 (50.0691%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87985-&gt;75735</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303449 / 605880 (50.0840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206745 / 413016 (50.0574%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56700-&gt;76620</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227321 / 453600 (50.1149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174789 / 348736 (50.1207%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50372-&gt;87712</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201707 / 402976 (50.0543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168956 / 338304 (49.9421%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61581-&gt;69249</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246456 / 492648 (50.0268%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162075 / 324424 (49.9578%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65232-&gt;74102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261314 / 521856 (50.0740%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203626 / 406848 (50.0496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42035-&gt;63461</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168402 / 336280 (50.0779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126884 / 253784 (49.9968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80204-&gt;55230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220666 / 441840 (49.9425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146303 / 292576 (50.0051%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50903-&gt;59745</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203148 / 407224 (49.8861%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124046 / 248824 (49.8529%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51954-&gt;66471</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207711 / 415632 (49.9747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171675 / 343408 (49.9916%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52160-&gt;63977</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208750 / 417280 (50.0264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150978 / 301200 (50.1255%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72700-&gt;67167</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269183 / 537336 (50.0958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204967 / 409232 (50.0858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51848-&gt;74002</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207950 / 414784 (50.1345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152017 / 303712 (50.0530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72478-&gt;73708</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290056 / 579824 (50.0248%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208978 / 417664 (50.0350%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63234-&gt;64823</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252850 / 505872 (49.9830%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171529 / 342080 (50.1429%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42692-&gt;52787</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171393 / 341536 (50.1830%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118027 / 236640 (49.8762%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74684-&gt;37355</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149782 / 298840 (50.1211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94679 / 188984 (50.0990%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64323-&gt;74275</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256952 / 514584 (49.9339%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161077 / 321816 (50.0525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68092-&gt;51315</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205537 / 410520 (50.0675%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139309 / 278984 (49.9344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48476-&gt;86427</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194090 / 387808 (50.0480%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136984 / 273248 (50.1317%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54241-&gt;81250</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216665 / 433928 (49.9311%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156821 / 313800 (49.9748%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69815-&gt;73277</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279042 / 558520 (49.9610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186132 / 371816 (50.0602%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76630-&gt;60531</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241497 / 484248 (49.8705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157965 / 316888 (49.8488%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58367-&gt;53429</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213597 / 427432 (49.9722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125810 / 251448 (50.0342%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52817-&gt;60702</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211382 / 422536 (50.0270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145010 / 290176 (49.9731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69651-&gt;48480</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193763 / 387840 (49.9595%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133303 / 267104 (49.9068%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-8, 10-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85612-&gt;83290</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332129 / 666320 (49.8453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222382 / 444544 (50.0247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45566-&gt;45837</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182170 / 364528 (49.9742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106832 / 213176 (50.1145%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71790-&gt;45284</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181202 / 362272 (50.0182%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150555 / 300592 (50.0862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60138-&gt;86948</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239513 / 481104 (49.7840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201383 / 403248 (49.9402%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57686-&gt;82503</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230727 / 461488 (49.9963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190210 / 380096 (50.0426%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
</tbody>
</table>

