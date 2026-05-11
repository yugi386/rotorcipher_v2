# RotorCipher - Avalanche effect report

## Method

- Tentativas (`trials`): `100` amostras pseudoaleatórias de password.
- Tamanho da password: `64` bytes (`512` bits).
- Perturbação: um único bit da password `A` é invertido antes do Argon2id para criar a password `B`.
- Seleção do bit: `(trial * 73 + 19) mod 512` com numeração MSB-first.
- Gerador de password: SHAKE256 com domínio `ROTORCIPHER-AVALANCHE-PASSWORD-V2`, seed aleatória do relatório e número da tentativa.
- Seed aleatória das passwords: `11ba8ff6a737727c65d18d124bf428ded43f625343506824a118e72ec0160b09`.
- Salt aleatório do relatório: `31c3d1d8dbc45c0d2a498a51ca2dee5b`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Nonce aleatório do relatório: `be011992a55e8e5cf1dced9193029146`. Ele fica fixo dentro desta execução para isolar a mudança da password.
- Saída fixa comparada depois do SHAKE256 final: `1024` bytes (`8192` bits).
- Timestamp usado no nome do arquivo: `1778100905657`.
- Arquivo gerado: `tests/reports/avalanche_effect_1778100905657.md`.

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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255.3400</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10.2296</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Seed diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8711</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1.9980</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45.1172</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54.1016</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Rotor data diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0001</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.0357</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9057</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0843</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff bits</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4095.7500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39.8676</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4004.0000</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4206.0000</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">Output diff %</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9969</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0.4867</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48.8770</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51.3428</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8423-50.2038</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.59-&gt;24.03</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66148.79-&gt;65045.09</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.93</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9883</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8598-50.1878</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.14-&gt;23.77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65120.62-&gt;64031.73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26.56</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0039</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8330-50.2013</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25.05-&gt;24.56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67147.47-&gt;65514.68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.51</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.9924</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.7760-50.1381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24.62-&gt;24.44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65816.52-&gt;66559.54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50.0051</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49.8249-50.1592</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25.27-&gt;24.24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68144.41-&gt;65378.98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100/100</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27.29</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096-4159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160-4223</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276 (53.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1203515 (50.0354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4082 (49.8291%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351631-&gt;314758</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1226991 (50.0047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4154 (50.7080%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">318476-&gt;366991</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1268384 (49.9950%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4122 (50.3174%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336306-&gt;384797</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1015729 (49.9794%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4047 (49.4019%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308218-&gt;297904</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241 (47.0703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1205976 (50.0491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4153 (50.6958%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383273-&gt;302258</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246 (48.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1336550 (50.0083%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4102 (50.0732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">356802-&gt;350781</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">457</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1331876 (49.9751%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4086 (49.8779%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;144</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336575-&gt;419198</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1098117 (49.9968%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4124 (50.3418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379011-&gt;274547</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273 (53.3203%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1113976 (49.9795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4158 (50.7568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331679-&gt;315033</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1182773 (49.9845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4116 (50.2441%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379913-&gt;297090</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1225605 (49.9803%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4069 (49.6704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310272-&gt;335383</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1032158 (49.9057%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4133 (50.4517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314565-&gt;279129</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">383</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1113446 (49.9359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4152 (50.6836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312814-&gt;326716</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275 (53.7109%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1277187 (50.0288%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4097 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">367344-&gt;338563</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1202940 (49.9759%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4145 (50.5981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346800-&gt;313804</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274 (53.5156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1089863 (50.0315%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4129 (50.4028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272294-&gt;355661</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1144469 (49.9868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4159 (50.7690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311052-&gt;364746</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276 (53.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1214776 (49.9630%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4178 (51.0010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305009-&gt;343534</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1075748 (49.9469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4098 (50.0244%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">367531-&gt;279906</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245 (47.8516%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1104744 (49.9978%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4109 (50.1587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314600-&gt;347757</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1183156 (49.9983%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4070 (49.6826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325399-&gt;346982</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1051671 (49.9946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4031 (49.2065%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317889-&gt;337667</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1210436 (50.0296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4080 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341016-&gt;353570</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231 (45.1172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1267504 (50.0082%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349576-&gt;338844</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1292020 (50.0043%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4096 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324500-&gt;342382</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1188983 (49.9904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4106 (50.1221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332262-&gt;341425</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">381</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1283439 (50.0054%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4069 (49.6704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359991-&gt;330734</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">454</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1145446 (50.0020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4124 (50.3418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340428-&gt;288867</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1053763 (50.0417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4020 (49.0723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321013-&gt;286726</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1082879 (50.0144%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4051 (49.4507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142-&gt;105</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">363138-&gt;278521</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236 (46.0938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">923633 (49.9962%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4114 (50.2197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277615-&gt;289089</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1187346 (50.0637%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;144</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330699-&gt;370772</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1199137 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4055 (49.4995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374050-&gt;333732</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1172436 (49.9712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4097 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;129</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353719-&gt;350119</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1052865 (49.9995%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4081 (49.8169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301642-&gt;297526</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1182421 (49.9524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4062 (49.5850%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349593-&gt;321183</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">276 (53.9062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1081772 (50.0205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4048 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144-&gt;102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">361502-&gt;270332</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1027445 (50.0295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4101 (50.0610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108-&gt;133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296768-&gt;321905</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1110897 (49.9941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4206 (51.3428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111-&gt;110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305071-&gt;301416</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">306</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1154687 (50.0228%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4074 (49.7314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312035-&gt;339070</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1105080 (50.0422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309496-&gt;342669</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">452</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1110560 (49.9876%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4054 (49.4873%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309115-&gt;356978</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268 (52.3438%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1091029 (50.0843%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4021 (49.0845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305384-&gt;286105</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1286935 (50.0210%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4140 (50.5371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">393024-&gt;327767</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1323804 (49.9869%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4068 (49.6582%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">345152-&gt;344521</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1138480 (50.0287%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4103 (50.0854%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133-&gt;108</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">343545-&gt;291692</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244 (47.6562%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1212029 (49.9814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4143 (50.5737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">350620-&gt;310848</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">378</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1095864 (50.0539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4080 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295352-&gt;326650</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">451</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1247728 (49.9707%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4091 (49.9390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;113</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341107-&gt;312115</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255 (49.8047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1232962 (50.0498%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4115 (50.2319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346815-&gt;323330</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1184565 (50.0205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4075 (49.7437%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321088-&gt;359668</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1062721 (50.0217%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4137 (50.5005%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321346-&gt;303843</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1091889 (49.9687%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4113 (50.2075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273143-&gt;353630</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1105732 (50.0420%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4151 (50.6714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;101</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312179-&gt;283739</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">377</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1095748 (49.9863%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">351990-&gt;287083</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">450</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">961167 (49.9748%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250770-&gt;311531</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1191606 (50.0199%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4061 (49.5728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359126-&gt;312135</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263 (51.3672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1182741 (50.0263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4097 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;122</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340752-&gt;314392</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1416483 (50.0320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4076 (49.7559%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376113-&gt;376272</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257 (50.1953%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1015971 (49.9543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4108 (50.1465%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">266055-&gt;315237</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1145449 (50.0352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4149 (50.6470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113-&gt;107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315955-&gt;291003</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">376</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243 (47.4609%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1110891 (49.9793%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4021 (49.0845%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292366-&gt;357565</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">449</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1090862 (49.9788%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4136 (50.4883%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112-&gt;132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304414-&gt;344538</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258 (50.3906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1037657 (50.0576%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4123 (50.3296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311863-&gt;299211</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1188201 (50.0216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4110 (50.1709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">347463-&gt;341170</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1189905 (49.9701%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4110 (50.1709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">363316-&gt;334005</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1124191 (49.9756%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4087 (49.8901%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">115-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">309245-&gt;324548</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264 (51.5625%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1262994 (49.9858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4049 (49.4263%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322194-&gt;350790</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1052306 (49.9149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4101 (50.0610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143-&gt;102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">370225-&gt;266662</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">448</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259 (50.5859%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1307834 (49.9920%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4119 (50.2808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;150</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">329245-&gt;401966</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1145092 (49.9597%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4101 (50.0610%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321518-&gt;307830</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1186694 (49.9790%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4081 (49.8169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">319049-&gt;315021</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234 (45.7031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1367590 (50.0789%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4084 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">379817-&gt;382321</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1251368 (50.0318%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4107 (50.1343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122-&gt;119</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353020-&gt;315631</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249 (48.6328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1283227 (49.9470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4131 (50.4272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346292-&gt;329830</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">374</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1069955 (49.9283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4018 (49.0479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">346356-&gt;276177</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">447</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1247506 (49.9974%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4020 (49.0723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135-&gt;118</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353285-&gt;348184</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1168084 (50.0180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4058 (49.5361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119-&gt;131</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324709-&gt;357945</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1296841 (50.0270%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4066 (49.6338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;135</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324035-&gt;389379</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248 (48.4375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1116667 (49.9946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4092 (49.9512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;101</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">348186-&gt;279197</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1071300 (50.0052%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4081 (49.8169%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124-&gt;120</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331632-&gt;318998</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">300</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262 (51.1719%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1085134 (50.0018%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4119 (50.2808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310805-&gt;334962</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261 (50.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1050160 (49.9418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4160 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">102-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283188-&gt;354105</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267 (52.1484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1109843 (49.9798%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4088 (49.9023%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;115</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">363074-&gt;287569</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242 (47.2656%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1259477 (49.9338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4056 (49.5117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;126</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">330055-&gt;370412</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238 (46.4844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1008463 (50.0549%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4077 (49.7681%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260572-&gt;334883</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1116721 (49.9918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4106 (50.1221%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332713-&gt;295681</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1229128 (50.0409%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4198 (51.2451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">359833-&gt;328131</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253 (49.4141%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1073703 (49.9676%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4065 (49.6216%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131-&gt;109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">350275-&gt;299915</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1296866 (49.9208%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4110 (50.1709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150-&gt;139</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">394498-&gt;361109</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260 (50.7812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1157936 (49.9898%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4152 (50.6836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">126-&gt;114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353036-&gt;320284</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271 (52.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1266124 (50.0107%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4040 (49.3164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;140</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316463-&gt;376584</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250 (48.8281%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1175970 (49.9872%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4056 (49.5117%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">317805-&gt;312627</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231 (45.1172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1196483 (49.9864%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4083 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128-&gt;123</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322602-&gt;340183</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251 (49.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1185913 (50.0353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4123 (50.3296%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142-&gt;124</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">373964-&gt;304338</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277 (54.1016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1217490 (50.0412%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4004 (48.8770%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">130-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">353990-&gt;347013</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">371</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254 (49.6094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1197627 (50.0401%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4074 (49.7314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121-&gt;106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331475-&gt;305512</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247 (48.2422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1015741 (49.9747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4120 (50.2930%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125-&gt;117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">324139-&gt;297191</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252 (49.2188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1103818 (50.0601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4066 (49.6338%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127-&gt;130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">349877-&gt;335950</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270 (52.7344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1177085 (50.0298%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4045 (49.3774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117-&gt;125</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340989-&gt;324959</td>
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
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60575-&gt;48773</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195021 / 390184 (49.9818%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112549 / 225448 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86535-&gt;64582</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257981 / 516656 (49.9328%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189197 / 378912 (49.9316%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49734-&gt;63826</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199480 / 397872 (50.1367%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154981 / 309328 (50.1025%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79719-&gt;74361</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">298052 / 594888 (50.1022%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213020 / 425384 (50.0771%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">0</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75068-&gt;63216</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252981 / 505728 (50.0231%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166780 / 333568 (49.9988%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81975-&gt;77013</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">308127 / 616104 (50.0122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245043 / 490648 (49.9427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24, 26-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58953-&gt;62528</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236164 / 471624 (50.0746%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139696 / 280264 (49.8444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50258-&gt;73823</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201216 / 402064 (50.0458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135590 / 271584 (49.9256%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56027-&gt;89159</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223956 / 448216 (49.9661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194320 / 388824 (49.9763%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71263-&gt;64468</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257528 / 515744 (49.9333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180364 / 360312 (50.0577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73578-&gt;93823</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294127 / 588624 (49.9686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217737 / 436608 (49.8701%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78630-&gt;63017</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252463 / 504136 (50.0784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182597 / 364824 (50.0507%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70654-&gt;67089</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268236 / 536712 (49.9776%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183764 / 366776 (50.1025%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73358-&gt;75170</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293172 / 586864 (49.9557%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207876 / 415792 (49.9952%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40086-&gt;85698</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160386 / 320688 (50.0131%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116502 / 233008 (49.9991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87806-&gt;49577</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198232 / 396616 (49.9808%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157719 / 316312 (49.8618%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67317-&gt;53306</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213149 / 426448 (49.9824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146650 / 292992 (50.0526%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50539-&gt;51147</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202080 / 404312 (49.9812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110790 / 221704 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52223-&gt;95482</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208627 / 417784 (49.9366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134161 / 268120 (50.0377%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50333-&gt;48392</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193641 / 387136 (50.0189%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134572 / 268312 (50.1550%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78844-&gt;50003</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200290 / 400024 (50.0695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119662 / 238792 (50.1114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73383-&gt;60524</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242611 / 484192 (50.1064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167485 / 334944 (50.0039%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87709-&gt;60428</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242053 / 483424 (50.0705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164722 / 328560 (50.1345%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68368-&gt;55274</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221353 / 442192 (50.0581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128976 / 257008 (50.1837%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74969-&gt;76029</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299669 / 599752 (49.9655%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213999 / 427560 (50.0512%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75219-&gt;65339</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261483 / 522712 (50.0243%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207351 / 415144 (49.9468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81876-&gt;71059</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283914 / 568472 (49.9434%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200704 / 402376 (49.8797%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65261-&gt;68147</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260448 / 522088 (49.8858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159206 / 318728 (49.9504%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59697-&gt;57674</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231333 / 461392 (50.1381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169731 / 339056 (50.0599%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74749-&gt;88562</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299372 / 597992 (50.0629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185515 / 370936 (50.0127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-10, 12-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63150-&gt;70603</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252941 / 505200 (50.0675%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171539 / 342832 (50.0359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95654-&gt;92214</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">367999 / 737712 (49.8838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263699 / 527504 (49.9900%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56111-&gt;74858</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224122 / 448888 (49.9283%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146485 / 293336 (49.9376%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55097-&gt;86809</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220867 / 440776 (50.1087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146110 / 291336 (50.1517%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">6</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66563-&gt;94714</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265947 / 532504 (49.9427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210544 / 421048 (50.0048%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54338-&gt;51577</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206514 / 412616 (50.0499%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159570 / 318728 (50.0646%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75148-&gt;54716</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">218358 / 437728 (49.8844%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147805 / 294944 (50.1129%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85254-&gt;60876</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243723 / 487008 (50.0450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199364 / 398560 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91900-&gt;53902</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215646 / 431216 (50.0088%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142404 / 283872 (50.1649%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">7</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72371-&gt;53476</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213876 / 427808 (49.9935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155343 / 310752 (49.9894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81789-&gt;80502</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">322195 / 644016 (50.0290%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227753 / 454528 (50.1076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69020-&gt;48637</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194096 / 389096 (49.8838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125070 / 249848 (50.0584%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73803-&gt;58812</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235731 / 470496 (50.1027%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173485 / 347472 (49.9278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41679-&gt;78104</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166359 / 333432 (49.8929%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103518 / 206984 (50.0126%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">8</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65388-&gt;48978</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195595 / 391824 (49.9191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132492 / 264112 (50.1651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88552-&gt;41222</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164583 / 329776 (49.9075%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119066 / 238064 (50.0143%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59359-&gt;57523</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230616 / 460184 (50.1139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177431 / 354280 (50.0821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72473-&gt;45873</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183178 / 366984 (49.9144%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">118910 / 237448 (50.0783%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74868-&gt;76173</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">299245 / 598944 (49.9621%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206213 / 413384 (49.8841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">9</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84661-&gt;76299</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305151 / 610392 (49.9926%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215820 / 431400 (50.0278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79077-&gt;78985</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">316107 / 631880 (50.0264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223391 / 446984 (49.9774%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53339-&gt;51238</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204714 / 409904 (49.9419%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124238 / 249008 (49.8932%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56743-&gt;80968</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227021 / 453944 (50.0108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182546 / 365432 (49.9535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63666-&gt;62109</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">248227 / 496872 (49.9579%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125146 / 250264 (50.0056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">10</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57447-&gt;62083</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229536 / 459576 (49.9452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136418 / 273208 (49.9319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43253-&gt;48647</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172910 / 346024 (49.9705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134040 / 267128 (50.1782%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62160-&gt;44354</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177262 / 354832 (49.9566%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111119 / 222736 (49.8882%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60344-&gt;61800</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240724 / 482752 (49.8649%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120552 / 241552 (49.9073%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88277-&gt;50045</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199713 / 400360 (49.8834%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148070 / 296008 (50.0223%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">11</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60531-&gt;74283</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241549 / 484248 (49.8813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175399 / 351336 (49.9234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41507-&gt;83591</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165738 / 332056 (49.9127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119115 / 238072 (50.0332%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50791-&gt;56704</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202764 / 406328 (49.9016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142251 / 284536 (49.9940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59453-&gt;46001</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183869 / 368008 (49.9633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147046 / 294424 (49.9436%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81926-&gt;77188</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">307967 / 617504 (49.8729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198688 / 396816 (50.0706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">12</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79137-&gt;63232</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253108 / 505856 (50.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170050 / 339760 (50.0500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88147-&gt;49902</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199599 / 399216 (49.9977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137356 / 274912 (49.9636%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52919-&gt;63627</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211875 / 423352 (50.0470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162433 / 324728 (50.0212%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71886-&gt;80628</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">288118 / 575088 (50.0998%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210107 / 420064 (50.0179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86589-&gt;79009</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">315821 / 632072 (49.9660%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213928 / 428280 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">13</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67803-&gt;65397</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261774 / 523176 (50.0356%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150746 / 301736 (49.9596%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78992-&gt;59629</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238170 / 477032 (49.9275%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152787 / 306184 (49.9004%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65653-&gt;69545</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262955 / 525224 (50.0653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179174 / 358808 (49.9359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78439-&gt;55015</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220100 / 440120 (50.0091%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166083 / 332344 (49.9732%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55145-&gt;64177</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220322 / 441160 (49.9415%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150644 / 300936 (50.0585%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">14</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68571-&gt;65438</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261393 / 523504 (49.9314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169365 / 339024 (49.9566%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66066-&gt;76055</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264598 / 528528 (50.0632%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185641 / 371464 (49.9755%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53750-&gt;61917</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215646 / 430000 (50.1502%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156968 / 313968 (49.9949%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49613-&gt;68375</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198078 / 396904 (49.9058%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107655 / 215832 (49.8791%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42647-&gt;68705</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170678 / 341176 (50.0264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97160 / 193896 (50.1093%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">15</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60218-&gt;80609</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240863 / 481744 (49.9981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162926 / 325152 (50.1076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66206-&gt;75389</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265323 / 529648 (50.0942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171852 / 343760 (49.9919%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87746-&gt;62887</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251500 / 503096 (49.9905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203201 / 406920 (49.9364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44843-&gt;83233</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179490 / 358744 (50.0329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127595 / 255256 (49.9871%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55520-&gt;60830</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221840 / 444160 (49.9460%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155313 / 310736 (49.9823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">16</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56737-&gt;82407</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226316 / 453896 (49.8608%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178015 / 356456 (49.9402%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58613-&gt;67770</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234575 / 468904 (50.0262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154674 / 310120 (49.8755%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44855-&gt;53789</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179480 / 358840 (50.0167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103167 / 206920 (49.8584%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65721-&gt;74629</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262944 / 525768 (50.0114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168111 / 335992 (50.0342%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46302-&gt;58918</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185011 / 370416 (49.9468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103744 / 207200 (50.0695%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89518-&gt;88428</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">352766 / 707424 (49.8663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253128 / 507744 (49.8535%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72758-&gt;76536</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290513 / 582064 (49.9108%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194317 / 388928 (49.9622%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84842-&gt;58920</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235301 / 471360 (49.9196%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161222 / 322720 (49.9572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57876-&gt;44860</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179067 / 358880 (49.8961%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131350 / 263392 (49.8686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55942-&gt;62847</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224140 / 447536 (50.0831%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178485 / 355552 (50.1994%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96113-&gt;36743</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146727 / 293944 (49.9167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131954 / 264872 (49.8180%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50043-&gt;61048</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200011 / 400344 (49.9598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156077 / 312312 (49.9747%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58588-&gt;51530</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206043 / 412240 (49.9813%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76968 / 154080 (49.9533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80458-&gt;49114</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196554 / 392912 (50.0249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152413 / 304384 (50.0726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59855-&gt;94621</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239605 / 478840 (50.0386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185372 / 370552 (50.0259%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65656-&gt;91444</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262531 / 525248 (49.9823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215881 / 431952 (49.9780%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45707-&gt;55588</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182960 / 365656 (50.0361%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121030 / 242056 (50.0008%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69560-&gt;67549</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269922 / 540392 (49.9493%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171205 / 341168 (50.1820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56639-&gt;73691</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227099 / 453112 (50.1198%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135680 / 271752 (49.9279%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68062-&gt;92312</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272099 / 544496 (49.9726%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204907 / 409728 (50.0105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85431-&gt;57842</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231076 / 462736 (49.9369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174686 / 349616 (49.9651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60793-&gt;76628</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243407 / 486344 (50.0483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155975 / 312600 (49.8960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59999-&gt;44855</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179430 / 358840 (50.0028%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124268 / 248568 (49.9936%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65984-&gt;91511</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263452 / 527872 (49.9083%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209326 / 418800 (49.9823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86345-&gt;46546</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186190 / 372368 (50.0016%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143428 / 286016 (50.1468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44768-&gt;78127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179192 / 358144 (50.0335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139707 / 278624 (50.1418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65647-&gt;82380</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263274 / 525176 (50.1306%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176232 / 351224 (50.1765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73906-&gt;50716</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202893 / 405728 (50.0071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146928 / 294016 (49.9728%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72753-&gt;57357</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229392 / 458856 (49.9922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141930 / 283128 (50.1293%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58739-&gt;84020</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235074 / 469912 (50.0251%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179156 / 358264 (50.0067%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69971-&gt;79097</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279803 / 559768 (49.9855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209170 / 418184 (50.0187%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70975-&gt;60612</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242120 / 484896 (49.9324%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146486 / 293136 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78064-&gt;60112</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240591 / 480896 (50.0297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161123 / 322800 (49.9142%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70343-&gt;86506</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281447 / 562744 (50.0133%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192566 / 384488 (50.0837%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71403-&gt;66966</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268008 / 535728 (50.0269%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197944 / 395376 (50.0647%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58791-&gt;64648</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235338 / 470328 (50.0370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166117 / 332536 (49.9546%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80012-&gt;78489</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314029 / 627912 (50.0116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222408 / 445760 (49.8941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58596-&gt;59347</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234750 / 468768 (50.0781%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157637 / 315208 (50.0105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73991-&gt;77369</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295391 / 591928 (49.9032%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181177 / 361912 (50.0611%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55391-&gt;69775</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221668 / 443128 (50.0235%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">109855 / 219832 (49.9723%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56510-&gt;57402</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226182 / 452080 (50.0314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149490 / 299360 (49.9365%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42115-&gt;47093</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168337 / 336920 (49.9635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123791 / 247336 (50.0497%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94120-&gt;59161</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236566 / 473288 (49.9835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161571 / 323304 (49.9749%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78243-&gt;82230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312869 / 625944 (49.9835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232467 / 466296 (49.8540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73957-&gt;96883</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295960 / 591656 (50.0223%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210087 / 420040 (50.0160%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43827-&gt;56058</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175251 / 350616 (49.9837%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131198 / 262136 (50.0496%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63980-&gt;59826</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239659 / 478608 (50.0742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186022 / 372288 (49.9672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75819-&gt;60811</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243291 / 486488 (50.0097%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181144 / 362584 (49.9592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81916-&gt;65016</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260271 / 520128 (50.0398%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175062 / 350224 (49.9857%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68004-&gt;64900</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259146 / 519200 (49.9126%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192220 / 384880 (49.9428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70272-&gt;80181</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281072 / 562176 (49.9972%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193504 / 388480 (49.8105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70893-&gt;67783</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">271207 / 542264 (50.0138%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183568 / 367080 (50.0076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55214-&gt;50774</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202620 / 406192 (49.8828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146903 / 294000 (49.9670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74949-&gt;53143</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212833 / 425144 (50.0614%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147350 / 294008 (50.1177%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70523-&gt;73040</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281928 / 564184 (49.9709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187986 / 377608 (49.7834%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68849-&gt;44127</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176858 / 353016 (50.0991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136738 / 273720 (49.9554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83521-&gt;50880</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203586 / 407040 (50.0162%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143417 / 287168 (49.9418%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65041-&gt;86654</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260474 / 520328 (50.0596%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196121 / 392728 (49.9381%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49714-&gt;51606</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198950 / 397712 (50.0236%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">104879 / 209968 (49.9500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57444-&gt;48341</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193216 / 386728 (49.9617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139424 / 279736 (49.8413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65293-&gt;49245</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197537 / 393960 (50.1414%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153079 / 305864 (50.0481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54251-&gt;62130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217005 / 434008 (50.0002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143691 / 287760 (49.9343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77860-&gt;58223</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232936 / 465784 (50.0094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163102 / 327128 (49.8588%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72849-&gt;44608</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178348 / 356864 (49.9765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117136 / 234240 (50.0068%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74170-&gt;55453</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221919 / 443624 (50.0241%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132676 / 266136 (49.8527%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84008-&gt;58107</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232671 / 464856 (50.0523%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152404 / 305400 (49.9031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43733-&gt;77964</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175285 / 349864 (50.1009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119376 / 238648 (50.0218%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63798-&gt;50402</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201419 / 403216 (49.9531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143363 / 286304 (50.0737%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51906-&gt;54333</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207735 / 415248 (50.0267%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133468 / 266928 (50.0015%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72566-&gt;39273</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156688 / 314184 (49.8714%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119001 / 237704 (50.0627%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45612-&gt;67117</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182506 / 364896 (50.0159%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119252 / 239168 (49.8612%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48759-&gt;76602</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195275 / 390072 (50.0613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114177 / 228264 (50.0197%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49570-&gt;73573</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198368 / 396560 (50.0222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142065 / 284064 (50.0116%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65936-&gt;81501</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">264806 / 527488 (50.2013%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148067 / 295248 (50.1500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80576-&gt;46336</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185411 / 370688 (50.0181%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139228 / 278352 (50.0187%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85858-&gt;92760</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">343486 / 686864 (50.0079%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258623 / 516304 (50.0912%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85699-&gt;49134</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196472 / 393072 (49.9837%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138633 / 276832 (50.0784%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86829-&gt;76172</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">304533 / 609376 (49.9746%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212825 / 425344 (50.0360%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57874-&gt;39906</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159405 / 319248 (49.9314%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74622 / 149264 (49.9933%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50556-&gt;84466</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202472 / 404448 (50.0613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148702 / 296768 (50.1072%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93092-&gt;84054</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">336255 / 672432 (50.0058%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246956 / 494320 (49.9587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26, 28-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89994-&gt;70983</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283880 / 567864 (49.9908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186211 / 372344 (50.0105%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79190-&gt;46121</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184362 / 368968 (49.9669%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145533 / 291400 (49.9427%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47669-&gt;85128</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190710 / 381352 (50.0089%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144481 / 288136 (50.1433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65333-&gt;84715</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">260715 / 522664 (49.8820%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186549 / 371560 (50.2070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19, 21-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">33</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71533-&gt;63172</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252769 / 505376 (50.0160%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157649 / 315608 (49.9509%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59404-&gt;37487</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149969 / 299896 (50.0070%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100965 / 202664 (49.8189%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57525-&gt;81372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230244 / 460200 (50.0313%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141210 / 281640 (50.1385%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46713-&gt;53247</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186799 / 373704 (49.9858%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120653 / 241128 (50.0369%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47427-&gt;51353</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189211 / 379416 (49.8690%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114143 / 228472 (49.9593%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">34</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90573-&gt;74067</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296642 / 592536 (50.0631%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222155 / 445400 (49.8776%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53642-&gt;59559</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214432 / 429136 (49.9683%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142662 / 285608 (49.9503%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77275-&gt;57239</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228710 / 457912 (49.9463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149462 / 297992 (50.1564%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67772-&gt;54847</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219183 / 438776 (49.9533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147725 / 295464 (49.9976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72965-&gt;92344</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291523 / 583720 (49.9423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228890 / 458664 (49.9036%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">35</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77939-&gt;57194</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228573 / 457552 (49.9556%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175189 / 350432 (49.9923%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69563-&gt;65766</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">262696 / 526128 (49.9301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175297 / 349264 (50.1904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66860-&gt;50327</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201367 / 402616 (50.0147%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112553 / 224840 (50.0592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67288-&gt;50630</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202817 / 405040 (50.0733%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136074 / 272624 (49.9127%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76237-&gt;60599</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242972 / 484792 (50.1188%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170314 / 340088 (50.0794%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">36</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81554-&gt;43010</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171920 / 344080 (49.9651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116355 / 233056 (49.9258%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56890-&gt;68295</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227992 / 455120 (50.0949%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136368 / 272400 (50.0617%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49964-&gt;70317</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199515 / 399712 (49.9147%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149118 / 298064 (50.0289%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47563-&gt;56132</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190675 / 380504 (50.1112%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116980 / 234392 (49.9078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87301-&gt;47243</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189162 / 377944 (50.0503%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169281 / 338424 (50.0204%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">37</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55050-&gt;79918</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220101 / 440400 (49.9775%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137560 / 275504 (49.9303%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56219-&gt;49220</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196672 / 393760 (49.9472%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125825 / 252432 (49.8451%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40341-&gt;36271</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144880 / 290168 (49.9297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100947 / 202456 (49.8612%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82073-&gt;70214</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">281161 / 561712 (50.0543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185879 / 372336 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70738-&gt;66352</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265504 / 530816 (50.0181%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211320 / 422544 (50.0114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55700-&gt;79359</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222680 / 445600 (49.9731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178274 / 357168 (49.9132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57263-&gt;61587</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228930 / 458104 (49.9734%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149654 / 300296 (49.8355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45490-&gt;68568</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182170 / 363920 (50.0577%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137400 / 275168 (49.9331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67569-&gt;80776</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270470 / 540552 (50.0359%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187567 / 374872 (50.0349%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-4, 6-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70852-&gt;80773</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283170 / 566816 (49.9580%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190642 / 380736 (50.0720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">39</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70861-&gt;47366</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189947 / 378928 (50.1275%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146164 / 293056 (49.8758%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64766-&gt;52203</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208986 / 417624 (50.0417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159621 / 319592 (49.9452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75163-&gt;69548</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277990 / 556384 (49.9637%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217354 / 434288 (50.0484%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50790-&gt;87182</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203523 / 406320 (50.0893%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112299 / 224704 (49.9764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45320-&gt;75560</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181557 / 362560 (50.0764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119026 / 238016 (50.0076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73457-&gt;58176</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233024 / 465408 (50.0688%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146252 / 293344 (49.8568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63197-&gt;47353</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188896 / 378824 (49.8638%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146102 / 292168 (50.0062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83771-&gt;68209</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273179 / 545672 (50.0629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190588 / 381432 (49.9664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54521-&gt;90868</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217915 / 436168 (49.9613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161227 / 322952 (49.9229%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">38839-&gt;62418</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155185 / 310712 (49.9450%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">123191 / 246520 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68787-&gt;88130</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275385 / 550296 (50.0431%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174229 / 348664 (49.9705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57652-&gt;45990</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184710 / 367920 (50.2038%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119510 / 238320 (50.1469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57007-&gt;53165</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212877 / 425320 (50.0510%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157025 / 314088 (49.9940%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50769-&gt;64576</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203296 / 406152 (50.0542%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119200 / 238032 (50.0773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64080-&gt;61468</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246370 / 491744 (50.1013%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160923 / 321792 (50.0084%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-3, 5-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75876-&gt;60906</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243776 / 487248 (50.0312%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175872 / 352032 (49.9591%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86410-&gt;85729</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">343469 / 685832 (50.0806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250270 / 500672 (49.9868%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81316-&gt;76003</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303625 / 608024 (49.9364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216203 / 432792 (49.9554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94858-&gt;52412</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210076 / 419296 (50.1021%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139124 / 278720 (49.9153%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75631-&gt;52646</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210462 / 421168 (49.9710%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143305 / 286912 (49.9474%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">43</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54809-&gt;60977</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">219303 / 438472 (50.0153%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145889 / 291800 (49.9962%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58018-&gt;47027</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188441 / 376216 (50.0885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145222 / 291008 (49.9031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54230-&gt;58757</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216417 / 433840 (49.8841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155722 / 311880 (49.9301%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85044-&gt;90395</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340491 / 680352 (50.0463%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221470 / 442736 (50.0230%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73364-&gt;76969</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293157 / 586912 (49.9491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206034 / 411656 (50.0500%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">44</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74496-&gt;71373</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285298 / 570984 (49.9660%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205329 / 409864 (50.0969%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74166-&gt;55243</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221128 / 441944 (50.0353%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133847 / 267880 (49.9653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49821-&gt;57056</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199220 / 398568 (49.9839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107521 / 214600 (50.1030%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63636-&gt;60900</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">243763 / 487200 (50.0335%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127473 / 254640 (50.0601%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85777-&gt;60605</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242685 / 484840 (50.0547%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182567 / 365032 (50.0140%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70145-&gt;57888</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231684 / 463104 (50.0285%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164762 / 329200 (50.0492%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">2-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58445-&gt;51086</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203745 / 408688 (49.8534%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144527 / 288400 (50.1134%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1, 3-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78663-&gt;45467</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181396 / 363736 (49.8702%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117314 / 234664 (49.9923%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71317-&gt;72212</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285067 / 570536 (49.9648%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185441 / 370856 (50.0035%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88875-&gt;81930</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">328301 / 655440 (50.0886%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240493 / 480768 (50.0227%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53320-&gt;60153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213520 / 426560 (50.0563%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139942 / 280264 (49.9322%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63774-&gt;80664</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">255937 / 510192 (50.1648%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216384 / 433408 (49.9262%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45001-&gt;57293</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179896 / 360008 (49.9700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97412 / 195256 (49.8894%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57169-&gt;80966</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228241 / 457352 (49.9049%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146062 / 292744 (49.8941%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63078-&gt;61481</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246368 / 491848 (50.0903%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154430 / 308648 (50.0343%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66330-&gt;46246</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185422 / 369968 (50.1184%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125029 / 249584 (50.0950%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71131-&gt;63289</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">252772 / 506312 (49.9242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156341 / 313192 (49.9186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51316-&gt;37486</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149947 / 299888 (50.0010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">101744 / 203008 (50.1182%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60534-&gt;60473</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241776 / 483784 (49.9760%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165699 / 330720 (50.1025%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81874-&gt;81574</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">326061 / 652592 (49.9640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213579 / 427120 (50.0044%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76252-&gt;69293</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277172 / 554344 (50.0000%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179627 / 359000 (50.0354%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80954-&gt;75338</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301467 / 602704 (50.0191%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228423 / 456512 (50.0366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57033-&gt;69086</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228745 / 456264 (50.1344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155872 / 312312 (49.9091%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96332-&gt;63683</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254947 / 509464 (50.0422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214628 / 429080 (50.0205%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62322-&gt;61706</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">247054 / 493648 (50.0466%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136915 / 274016 (49.9661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50174-&gt;53517</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">200749 / 401392 (50.0132%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119311 / 239032 (49.9142%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70829-&gt;69718</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">278921 / 557744 (50.0088%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186689 / 373424 (49.9938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56798-&gt;79678</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226700 / 454384 (49.8917%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145705 / 292032 (49.8935%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72376-&gt;90512</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289719 / 579008 (50.0371%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206462 / 413296 (49.9550%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75184-&gt;51227</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205191 / 409816 (50.0691%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159388 / 319192 (49.9348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45901-&gt;68533</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184034 / 367208 (50.1171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144979 / 288824 (50.1963%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54082-&gt;41033</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164519 / 328264 (50.1179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88009 / 175112 (50.2587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87521-&gt;82911</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331360 / 663288 (49.9572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216969 / 433992 (49.9938%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55329-&gt;61510</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221703 / 442632 (50.0874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137763 / 275544 (49.9967%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78339-&gt;40217</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160784 / 321736 (49.9739%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113398 / 225976 (50.1814%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46075-&gt;78172</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184355 / 368600 (50.0149%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113435 / 227576 (49.8449%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67017-&gt;80581</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268181 / 536136 (50.0211%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187564 / 374488 (50.0855%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73667-&gt;76153</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">294376 / 589336 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190103 / 379704 (50.0661%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45187-&gt;69446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180464 / 361496 (49.9214%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119484 / 239288 (49.9331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40499-&gt;64662</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162136 / 323992 (50.0432%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117529 / 234408 (50.1386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46773-&gt;62788</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186732 / 374184 (49.9038%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129643 / 259384 (49.9811%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56902-&gt;42895</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171521 / 343160 (49.9828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132289 / 264312 (50.0503%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45345-&gt;50258</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181542 / 362760 (50.0447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112214 / 223976 (50.1009%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78794-&gt;63552</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254428 / 508416 (50.0433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186112 / 372512 (49.9613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78046-&gt;80671</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312438 / 624368 (50.0407%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230521 / 460752 (50.0315%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53092-&gt;46363</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185803 / 370904 (50.0946%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">105351 / 210232 (50.1118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53181-&gt;64546</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">212761 / 425448 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153752 / 306856 (50.1056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68934-&gt;70329</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">275321 / 551472 (49.9247%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184520 / 368744 (50.0401%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88193-&gt;58971</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235640 / 471768 (49.9483%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152666 / 305992 (49.8922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51461-&gt;51772</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205990 / 411688 (50.0355%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131763 / 264296 (49.8543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90221-&gt;41465</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166036 / 331720 (50.0531%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132377 / 264872 (49.9777%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46805-&gt;74658</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187111 / 374440 (49.9709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137827 / 276104 (49.9185%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63197-&gt;52840</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211066 / 422720 (49.9305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164102 / 328440 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46288-&gt;53455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185089 / 370304 (49.9830%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120121 / 240176 (50.0137%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52586-&gt;54472</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210223 / 420688 (49.9712%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142767 / 286448 (49.8405%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41894-&gt;76106</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167678 / 335152 (50.0304%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142475 / 284016 (50.1644%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68600-&gt;78913</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">274527 / 548800 (50.0231%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177028 / 353280 (50.1098%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78504-&gt;61022</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244008 / 488176 (49.9836%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161262 / 322416 (50.0167%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53383-&gt;57422</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213576 / 427064 (50.0103%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168341 / 336840 (49.9765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92482-&gt;51322</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205470 / 410576 (50.0443%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160000 / 320288 (49.9550%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66157-&gt;63456</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254025 / 507648 (50.0396%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174616 / 348856 (50.0539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77727-&gt;79336</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">310684 / 621816 (49.9640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207519 / 414408 (50.0760%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64133-&gt;81386</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256576 / 513064 (50.0086%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162462 / 326056 (49.8264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62780-&gt;55394</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221720 / 443152 (50.0325%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161797 / 324240 (49.9004%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58902-&gt;49057</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196258 / 392456 (50.0076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158319 / 316864 (49.9643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77210-&gt;49219</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197503 / 393752 (50.1592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132918 / 265848 (49.9977%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54419-&gt;73361</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217894 / 435352 (50.0501%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154757 / 309544 (49.9952%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84186-&gt;72264</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">289066 / 578112 (50.0017%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221143 / 442192 (50.0106%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84514-&gt;87950</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338481 / 676112 (50.0629%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185576 / 371360 (49.9720%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75823-&gt;66276</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">265392 / 530208 (50.0543%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183900 / 367568 (50.0316%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77171-&gt;76421</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305650 / 611368 (49.9944%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194197 / 388840 (49.9426%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41956-&gt;45404</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167577 / 335648 (49.9264%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">116716 / 233552 (49.9743%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72921-&gt;65629</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261965 / 525032 (49.8951%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209283 / 418952 (49.9539%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42496-&gt;60732</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170037 / 339968 (50.0156%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">106227 / 212128 (50.0768%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46937-&gt;86265</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188095 / 375496 (50.0924%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140938 / 281656 (50.0391%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61745-&gt;57207</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228297 / 457656 (49.8840%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">157890 / 315688 (50.0146%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71071-&gt;57471</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230147 / 459768 (50.0572%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">197898 / 395848 (49.9934%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21, 23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41447-&gt;44477</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">166007 / 331576 (50.0660%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98563 / 196456 (50.1705%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54185-&gt;51446</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205998 / 411568 (50.0520%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149052 / 298488 (49.9357%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73246-&gt;75058</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292793 / 585968 (49.9674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">192672 / 385552 (49.9730%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76006-&gt;62551</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250504 / 500408 (50.0600%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">183829 / 368360 (49.9047%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52565-&gt;71914</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210355 / 420520 (50.0226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">128586 / 257144 (50.0054%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53683-&gt;91672</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214333 / 429464 (49.9071%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143968 / 288216 (49.9514%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46821-&gt;58102</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187542 / 374568 (50.0689%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108606 / 216760 (50.1043%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74488-&gt;59960</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239488 / 479680 (49.9266%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156033 / 313216 (49.8164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64809-&gt;75917</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259173 / 518472 (49.9878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178632 / 356568 (50.0976%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50907-&gt;74921</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203631 / 407256 (50.0007%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171921 / 345080 (49.8206%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47680-&gt;70972</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190607 / 381440 (49.9704%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124822 / 249664 (49.9960%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85524-&gt;83137</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">332640 / 665096 (50.0138%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249563 / 499760 (49.9366%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46597-&gt;70998</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186525 / 372776 (50.0368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134184 / 268648 (49.9479%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73706-&gt;44510</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177459 / 356080 (49.8368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">119798 / 239824 (49.9525%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40030-&gt;47727</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160293 / 320240 (50.0540%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111848 / 224064 (49.9179%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42570-&gt;70813</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170480 / 340560 (50.0587%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">121058 / 242144 (49.9942%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97288-&gt;65413</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261705 / 523304 (50.0101%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210944 / 422136 (49.9706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75947-&gt;55075</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220430 / 440600 (50.0295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129591 / 259544 (49.9303%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56028-&gt;60183</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224749 / 448224 (50.1421%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149747 / 299288 (50.0344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87920-&gt;52473</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210170 / 419784 (50.0662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">154569 / 307832 (50.2121%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58686-&gt;71191</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234453 / 469488 (49.9380%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177037 / 352800 (50.1806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85603-&gt;70974</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284273 / 567792 (50.0664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191522 / 383360 (49.9588%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52245-&gt;83988</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208948 / 417960 (49.9923%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125595 / 250792 (50.0793%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63009-&gt;62544</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250357 / 500352 (50.0362%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186149 / 371792 (50.0680%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76327-&gt;95994</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305144 / 610616 (49.9731%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215935 / 430728 (50.1326%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-7, 9-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67766-&gt;45217</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180825 / 361736 (49.9881%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124592 / 249688 (49.8991%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67960-&gt;54063</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215924 / 432504 (49.9242%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160467 / 320824 (50.0171%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86887-&gt;57671</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230768 / 461368 (50.0182%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161836 / 323800 (49.9802%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64376-&gt;81060</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257244 / 515008 (49.9495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186319 / 371328 (50.1764%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-10, 12-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47029-&gt;34293</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137024 / 274344 (49.9461%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95456 / 190984 (49.9812%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-17</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74329-&gt;59005</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235705 / 472040 (49.9333%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156816 / 314280 (49.8969%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71463-&gt;76409</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284897 / 571704 (49.8330%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189087 / 377864 (50.0410%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40873-&gt;58058</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163788 / 326984 (50.0905%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113454 / 226696 (50.0468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75551-&gt;96783</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">302777 / 604408 (50.0948%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226029 / 452408 (49.9613%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73087-&gt;83495</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293045 / 584696 (50.1192%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229170 / 458008 (50.0362%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63469-&gt;62720</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">250631 / 501760 (49.9504%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169393 / 339248 (49.9319%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45750-&gt;49405</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182447 / 366000 (49.8489%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">127652 / 255800 (49.9030%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49583-&gt;70472</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">198292 / 396664 (49.9899%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114202 / 229208 (49.8246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90305-&gt;84698</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">338579 / 677584 (49.9686%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245984 / 492288 (49.9675%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91318-&gt;51669</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206024 / 413352 (49.8423%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149910 / 300056 (49.9607%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66273-&gt;63962</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">256265 / 511696 (50.0815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161418 / 322528 (50.0477%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85912-&gt;58533</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233640 / 468264 (49.8949%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173759 / 348152 (49.9089%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52354-&gt;55491</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208626 / 418832 (49.8114%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135150 / 269504 (50.1477%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74368-&gt;37007</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147751 / 296056 (49.9064%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">103155 / 206344 (49.9918%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55258-&gt;91747</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221725 / 442064 (50.1568%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167651 / 334080 (50.1829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69229-&gt;79608</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277048 / 553832 (50.0238%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208311 / 416712 (49.9892%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82564-&gt;80330</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">321406 / 642640 (50.0134%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224058 / 447008 (50.1239%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67122-&gt;85590</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267285 / 536976 (49.7760%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182347 / 365552 (49.8826%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">69</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55072-&gt;64691</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220370 / 440576 (50.0186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143182 / 286576 (49.9630%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81182-&gt;58133</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">232418 / 465064 (49.9755%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171107 / 342024 (50.0278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71189-&gt;72408</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">285209 / 569512 (50.0795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181893 / 363456 (50.0454%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56994-&gt;64754</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227334 / 455952 (49.8592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168538 / 336944 (50.0196%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50870-&gt;63217</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203550 / 406960 (50.0172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">141197 / 281760 (50.1125%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-19, 21-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61283-&gt;49318</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196581 / 394544 (49.8249%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131299 / 263248 (49.8765%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73270-&gt;91493</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">293321 / 586160 (50.0411%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202420 / 405024 (49.9773%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57889-&gt;55645</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222061 / 445160 (49.8834%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139744 / 279400 (50.0157%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77839-&gt;70013</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">279789 / 560104 (49.9530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191738 / 384216 (49.9037%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51845-&gt;50806</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">203460 / 406448 (50.0581%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">139943 / 279720 (50.0297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58206-&gt;47064</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188063 / 376512 (49.9487%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144102 / 287584 (50.1078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71153-&gt;73254</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">284648 / 569224 (50.0063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184307 / 368456 (50.0214%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67374-&gt;101364</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">270451 / 538992 (50.1772%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195669 / 391344 (49.9992%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-6, 8-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60726-&gt;44566</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178885 / 356528 (50.1742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">100089 / 200784 (49.8491%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95464-&gt;73166</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292743 / 585328 (50.0135%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228691 / 455792 (50.1744%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85100-&gt;89971</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">340863 / 680800 (50.0680%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">239292 / 478136 (50.0468%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94564-&gt;59180</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237150 / 473440 (50.0908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171205 / 342608 (49.9711%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61320-&gt;59382</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237575 / 475056 (50.0099%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174886 / 350016 (49.9651%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46322-&gt;43412</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173830 / 347296 (50.0524%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98903 / 198080 (49.9308%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75198-&gt;78186</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301213 / 601584 (50.0700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205632 / 411712 (49.9456%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75616-&gt;75471</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">301600 / 603768 (49.9530%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">204924 / 409824 (50.0029%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54131-&gt;42445</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169731 / 339560 (49.9856%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">107620 / 214920 (50.0744%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85465-&gt;85749</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">341098 / 683720 (49.8886%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238091 / 475736 (50.0469%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72235-&gt;58776</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">235164 / 470208 (50.0128%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">159356 / 318480 (50.0364%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71061-&gt;76630</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283990 / 568488 (49.9553%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196507 / 392800 (50.0272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63400-&gt;66230</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253244 / 507200 (49.9298%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148787 / 297680 (49.9822%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18, 20-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71994-&gt;54479</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217680 / 435832 (49.9459%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167415 / 335016 (49.9722%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75583-&gt;63548</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254009 / 508384 (49.9640%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">164901 / 331120 (49.8010%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56728-&gt;44372</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">177417 / 354976 (49.9800%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145379 / 290304 (50.0782%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92966-&gt;56389</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224847 / 451112 (49.8428%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170401 / 341464 (49.9031%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">49085-&gt;57389</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196002 / 392680 (49.9139%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">124883 / 250152 (49.9228%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80968-&gt;71897</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">286879 / 575176 (49.8767%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188737 / 377768 (49.9611%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66853-&gt;87251</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">267817 / 534824 (50.0757%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205113 / 410392 (49.9798%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52873-&gt;43147</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173016 / 345176 (50.1240%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">114309 / 228584 (50.0074%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77959-&gt;93852</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">311864 / 623672 (50.0045%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220151 / 439928 (50.0425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74632-&gt;52037</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207930 / 416296 (49.9476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169208 / 337896 (50.0769%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72954-&gt;95722</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">292170 / 583632 (50.0607%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213550 / 426464 (50.0746%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52124-&gt;43277</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172856 / 346216 (49.9272%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">110030 / 219768 (50.0664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75805-&gt;51859</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207543 / 414872 (50.0258%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">168016 / 335528 (50.0751%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67148-&gt;79347</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">268634 / 537184 (50.0078%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">186273 / 372096 (50.0605%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56678-&gt;87740</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226881 / 453424 (50.0373%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">136957 / 274720 (49.8533%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70346-&gt;84531</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282322 / 562768 (50.1667%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194226 / 387888 (50.0727%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65384-&gt;79285</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">261883 / 523072 (50.0663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188534 / 376928 (50.0186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50518-&gt;82384</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">201937 / 404144 (49.9666%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173480 / 346000 (50.1387%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56445-&gt;57194</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225254 / 451560 (49.8835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131960 / 264080 (49.9697%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81342-&gt;85985</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">325445 / 650736 (50.0118%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220388 / 441328 (49.9375%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65473-&gt;61156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">244593 / 489248 (49.9937%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148383 / 296848 (49.9862%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72430-&gt;52331</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209074 / 418648 (49.9403%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161596 / 323416 (49.9654%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63753-&gt;56412</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225570 / 451296 (49.9827%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">169871 / 339864 (49.9821%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73913-&gt;61695</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246566 / 493560 (49.9566%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184944 / 370040 (49.9795%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72617-&gt;47603</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190864 / 380824 (50.1187%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148007 / 296056 (49.9929%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">67414-&gt;72304</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269816 / 539312 (50.0297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">162538 / 324432 (50.0993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">45027-&gt;91338</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179987 / 360216 (49.9664%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138418 / 276888 (49.9906%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68431-&gt;38810</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155137 / 310480 (49.9668%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112605 / 226160 (49.7900%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57639-&gt;49228</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196765 / 393824 (49.9627%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120683 / 241904 (49.8888%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93121-&gt;67318</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">269595 / 538544 (50.0600%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171605 / 344208 (49.8550%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">79827-&gt;58633</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234845 / 469064 (50.0667%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175168 / 349880 (50.0652%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60075-&gt;55778</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">223080 / 446224 (49.9928%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">146885 / 292808 (50.1643%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77026-&gt;62986</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251589 / 503888 (49.9295%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193549 / 387776 (49.9126%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">46151-&gt;70200</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184905 / 369208 (50.0815%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">134236 / 267240 (50.2305%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47726-&gt;87365</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">190715 / 381808 (49.9505%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142772 / 284592 (50.1673%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52602-&gt;76156</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210340 / 420816 (49.9838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150035 / 300032 (50.0063%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50048-&gt;59441</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199858 / 400384 (49.9166%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170244 / 339912 (50.0847%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64949-&gt;84588</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">259421 / 519592 (49.9278%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193021 / 386248 (49.9733%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">40861-&gt;79534</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">163058 / 326888 (49.8819%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">111685 / 223256 (50.0255%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74728-&gt;54386</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217483 / 435088 (49.9860%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">161053 / 322832 (49.8876%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86273-&gt;38055</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">152026 / 304440 (49.9363%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120382 / 241384 (49.8716%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61663-&gt;71659</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246205 / 493304 (49.9094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">173886 / 347304 (50.0674%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82623-&gt;70524</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282226 / 564192 (50.0230%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">193739 / 388104 (49.9194%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60573-&gt;55215</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">220746 / 441720 (49.9742%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">133485 / 266184 (50.1476%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71942-&gt;52116</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">208640 / 416928 (50.0422%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">122732 / 244688 (50.1586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51737-&gt;57249</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206600 / 413896 (49.9159%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">138707 / 277544 (49.9766%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76378-&gt;89622</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305415 / 611024 (49.9841%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216360 / 432816 (49.9889%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76504-&gt;102280</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">305673 / 612032 (49.9440%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">258616 / 516992 (50.0232%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53502-&gt;64095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213632 / 428016 (49.9122%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148775 / 298616 (49.8215%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71934-&gt;57166</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">228157 / 457328 (49.8891%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158573 / 317360 (49.9663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52398-&gt;94968</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">210069 / 419184 (50.1138%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156860 / 312880 (50.1342%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">42599-&gt;58651</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">170139 / 340792 (49.9246%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131496 / 263064 (49.9863%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65930-&gt;71253</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">263973 / 527440 (50.0480%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179697 / 360128 (49.8981%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">47332-&gt;66431</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">189626 / 378656 (50.0787%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">117711 / 235824 (49.9148%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52313-&gt;43580</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174656 / 348640 (50.0964%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131626 / 263688 (49.9173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">53799-&gt;68363</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">215697 / 430392 (50.1164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151581 / 302664 (50.0823%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52499-&gt;54390</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209407 / 419992 (49.8598%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147922 / 295600 (50.0413%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74754-&gt;47065</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">188462 / 376520 (50.0536%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113247 / 226344 (50.0331%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">71386-&gt;56398</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225336 / 451184 (49.9433%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158135 / 315376 (50.1417%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">86</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80275-&gt;69465</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277819 / 555720 (49.9926%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172232 / 343976 (50.0709%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59551-&gt;80651</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">238763 / 476408 (50.1173%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">176435 / 352408 (50.0655%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">84308-&gt;58690</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234986 / 469520 (50.0481%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">187114 / 373936 (50.0390%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60323-&gt;57595</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230604 / 460760 (50.0486%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140304 / 280616 (49.9986%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81403-&gt;62969</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">251076 / 503752 (49.8412%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184089 / 368856 (49.9081%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">87</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">74248-&gt;68226</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273699 / 545808 (50.1457%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196684 / 393440 (49.9908%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">50577-&gt;81892</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202020 / 404616 (49.9288%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">148941 / 298248 (49.9386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63662-&gt;51311</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205017 / 410488 (49.9447%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">120948 / 242088 (49.9603%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80233-&gt;43095</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172113 / 344760 (49.9226%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129591 / 260056 (49.8320%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85802-&gt;78136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">312628 / 625088 (50.0134%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227257 / 453936 (50.0637%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">88</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70001-&gt;45481</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181925 / 363848 (50.0003%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">108955 / 217960 (49.9885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">27-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70673-&gt;75110</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">282253 / 565384 (49.9224%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">185295 / 370856 (49.9641%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98008-&gt;51462</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">205404 / 411696 (49.8922%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">156649 / 312800 (50.0796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72770-&gt;102750</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">290762 / 582160 (49.9454%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">199414 / 398512 (50.0396%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80017-&gt;56796</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226935 / 454368 (49.9452%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160984 / 322832 (49.8662%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">89</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73030-&gt;74991</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">291512 / 584240 (49.8959%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160398 / 320872 (49.9882%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75186-&gt;59983</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">240254 / 479864 (50.0671%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167063 / 333736 (50.0584%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59472-&gt;90213</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237619 / 475776 (49.9435%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">174609 / 348640 (50.0829%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83552-&gt;46034</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">184340 / 368272 (50.0554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129123 / 258864 (49.8806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">18-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62618-&gt;62314</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">249074 / 498512 (49.9635%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179875 / 359120 (50.0877%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">90</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72208-&gt;61740</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246649 / 493920 (49.9370%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179063 / 358112 (50.0020%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">61595-&gt;63756</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246599 / 492760 (50.0444%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">172841 / 345224 (50.0663%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57622-&gt;62342</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230238 / 460976 (49.9458%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">158401 / 315536 (50.2006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78594-&gt;86722</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">314628 / 628752 (50.0401%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">227250 / 454160 (50.0374%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54402-&gt;92324</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217490 / 435216 (49.9729%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">178998 / 357712 (50.0397%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">64250-&gt;71440</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">257169 / 514000 (50.0329%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">180051 / 359824 (50.0386%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76409-&gt;63500</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">254119 / 508000 (50.0234%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">129621 / 259088 (50.0297%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">48771-&gt;65360</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">195118 / 390168 (50.0087%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">113702 / 226632 (50.1703%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70852-&gt;72822</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">283324 / 566816 (49.9852%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">182812 / 365488 (50.0186%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">62428-&gt;56834</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226884 / 454672 (49.9006%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">165536 / 329712 (50.2062%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-22</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">92</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">23-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">59345-&gt;54111</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">216525 / 432888 (50.0187%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147307 / 295080 (49.9210%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-23</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">54502-&gt;66320</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">217865 / 436016 (49.9672%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">143754 / 287168 (50.0592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">70676-&gt;53481</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">213798 / 427848 (49.9706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">125807 / 252792 (49.7670%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">82976-&gt;85771</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">331934 / 663808 (50.0045%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">245100 / 490840 (49.9348%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">56394-&gt;82762</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">225149 / 451152 (49.9054%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167822 / 336704 (49.8426%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">93</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;17</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58054-&gt;51849</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207737 / 414792 (50.0822%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150090 / 300728 (49.9089%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73765-&gt;74136</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">295646 / 590120 (50.0993%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202185 / 404512 (49.9824%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">52925-&gt;60623</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">211701 / 423400 (50.0002%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">131262 / 261608 (50.1751%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">83444-&gt;52244</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">209221 / 417952 (50.0586%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">179414 / 359664 (49.8838%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-30</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72534-&gt;48984</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">196415 / 391872 (50.1222%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">137043 / 273216 (50.1592%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">94</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">91296-&gt;68351</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">272930 / 546808 (49.9133%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">214754 / 429656 (49.9828%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60608-&gt;85301</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">242839 / 484864 (50.0839%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">149539 / 298688 (50.0653%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">60257-&gt;78455</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">241589 / 482056 (50.1164%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175607 / 352264 (49.8510%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">80486-&gt;55637</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222292 / 445096 (49.9425%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142776 / 285736 (49.9678%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">75007-&gt;58310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">233195 / 466480 (49.9904%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">153457 / 306688 (50.0368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">95</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77632-&gt;69310</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">277575 / 554480 (50.0604%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">194912 / 390704 (49.8874%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-7, 9-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">58594-&gt;58531</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">234168 / 468248 (50.0094%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147649 / 294664 (50.1076%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">19-&gt;28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">68319-&gt;74664</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">273213 / 546552 (49.9885%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">140543 / 280328 (50.1352%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66697-&gt;59320</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">237442 / 474560 (50.0341%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">181338 / 362576 (50.0138%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-21</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">25-&gt;23</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">65457-&gt;57427</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">229916 / 459416 (50.0453%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175277 / 350760 (49.9706%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-25</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">32-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72408-&gt;55570</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">222888 / 444560 (50.1368%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">135563 / 269888 (50.2294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">31-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">73803-&gt;59331</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">236908 / 474648 (49.9124%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">150715 / 301144 (50.0475%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">29-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78193-&gt;38748</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155118 / 309984 (50.0406%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">112300 / 225424 (49.8172%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-29</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">57888-&gt;86684</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">231390 / 463104 (49.9650%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147208 / 294272 (50.0245%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">41845-&gt;56176</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">167452 / 334760 (50.0215%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">132119 / 264616 (49.9286%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-20</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">97</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">72410-&gt;56252</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">224873 / 450016 (49.9700%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">155140 / 310944 (49.8932%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">26-&gt;20</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">76168-&gt;36176</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">144645 / 289408 (49.9796%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">96712 / 193408 (50.0041%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-26</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">21-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">51513-&gt;95246</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">206826 / 412104 (50.1878%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">151777 / 303672 (49.9806%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">63496-&gt;80090</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">253838 / 507968 (49.9713%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">191712 / 383984 (49.9271%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-32</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;19</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">81596-&gt;50535</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">202396 / 404280 (50.0633%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">142445 / 283848 (50.1835%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">98</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">24-&gt;27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">77104-&gt;73903</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">296113 / 591224 (50.0847%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">207636 / 415568 (49.9644%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-27</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">1</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">28-&gt;21</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">78272-&gt;61743</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">246258 / 493944 (49.8554%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">171331 / 343112 (49.9344%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-28</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">2</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">20-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55238-&gt;86101</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">221536 / 441904 (50.1322%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">160695 / 321088 (50.0470%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">3</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">30-&gt;31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">85130-&gt;75827</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">303557 / 606616 (50.0410%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">226475 / 453520 (49.9372%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-31</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">4</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">17-&gt;18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">55681-&gt;43898</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">175689 / 351184 (50.0276%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">145007 / 290424 (49.9294%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-18</td>
</tr>
<tr>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">99</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">5</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">22-&gt;24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">66668-&gt;57390</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">230045 / 459120 (50.1056%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: right;">147347 / 294992 (49.9495%)</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
<td style="border: 1px solid #555; padding: 4px 8px; text-align: left;">1-24</td>
</tr>
</tbody>
</table>

