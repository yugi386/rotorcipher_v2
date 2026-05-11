#![cfg(feature = "cryptanalysis")]

// This is not a break of the production RotorCipher mode. It models the
// SIGABA-style question where the attacker observes the pre-SHAKE flow T[64]
// and the fused R1..R4 output M[1040], but not the raw rotor vectors. The test
// measures how much consistency pruning this permits against R5's control
// nibbles before any later attempt to infer the first four rotors from M.

use rand::{RngCore, rngs::OsRng};
use rotorcypher::RotorCipher;
use rotorcypher::cryptanalysis::{
    MIXED_SIZE, PRE_SHAKE_TABLE_SIZE, PreShakeBlock, R5_STEP_BYTES, final_keystream_from_table,
    next_pre_shake_block,
};
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const BLOCKS: usize = 32;
const DEFAULT_REPORT_DIR: &str = "tests/reports";
const PASSWORD_BYTES: usize = 64;
const SALT_BYTES: usize = 16;
const NONCE_BYTES: usize = 16;

#[derive(Debug)]
struct TestSecrets {
    password: [u8; PASSWORD_BYTES],
    salt: [u8; SALT_BYTES],
    nonce: [u8; NONCE_BYTES],
}

#[derive(Debug)]
struct StepSearchResult {
    prefix_candidate_counts: [u128; PRE_SHAKE_TABLE_SIZE],
    final_candidate_count: u128,
    final_position_count: usize,
    possible_step_masks: [u16; PRE_SHAKE_TABLE_SIZE],
    resolved_step_count: usize,
    resolved_r5_byte_count: usize,
}

#[derive(Debug)]
struct BlockReport {
    block_index: usize,
    after_1: u128,
    after_2: u128,
    after_4: u128,
    after_8: u128,
    after_16: u128,
    after_32: u128,
    after_64: u128,
    final_candidate_count: u128,
    final_position_count: usize,
    resolved_step_count: usize,
    resolved_r5_byte_count: usize,
    r5_output_reconstructed: bool,
}

#[test]
fn sigaba_style_known_plaintext_report() -> Result<(), Box<dyn std::error::Error>> {
    let secrets = random_test_secrets();
    let mut cipher =
        RotorCipher::new(&secrets.password, &secrets.salt, &secrets.nonce).expect("cipher init");
    let plaintext = repeated_plaintext(BLOCKS * PRE_SHAKE_TABLE_SIZE);

    let mut blocks = Vec::with_capacity(BLOCKS);
    let mut reduced_ciphertext = Vec::with_capacity(plaintext.len());

    for block_index in 0..BLOCKS {
        let block = next_pre_shake_block(&mut cipher);
        let pt = plaintext_chunk(&plaintext, block_index);

        for (&p, &t) in pt.iter().zip(block.table.iter()) {
            reduced_ciphertext.push(p ^ t);
        }

        blocks.push(block);
    }

    let mut unique_step_path_blocks = 0usize;
    let mut tightly_pruned_position_blocks = 0usize;
    let mut max_final_candidates = 0u128;
    let mut max_final_positions = 0usize;
    let mut block_reports = Vec::with_capacity(BLOCKS);

    println!("=== SIGABA-style known-plaintext consistency test ===");
    println!("Model        : attacker observes pre-SHAKE T[64] and fused M[1040]");
    println!("Blocks       : {BLOCKS}");
    println!("Observation  : plaintext XOR reduced-ciphertext = T[64]");
    println!("Assumption   : M[1040] is the fused output after R1, R2, R3 and R4");
    println!("Restriction  : raw R1, R2, R3, R4 and R5 vectors are not available");

    for (block_index, block) in blocks.iter().enumerate() {
        let pt = plaintext_chunk(&plaintext, block_index);
        let ct = plaintext_chunk(&reduced_ciphertext, block_index);
        let observed_t = xor_chunks_to_table(pt, ct);
        let observed_m = &block.mixed;

        assert_eq!(
            observed_t, block.table,
            "known plaintext should recover the pre-SHAKE table in the reduced model"
        );

        let search = count_consistent_r5_step_paths(observed_m, &observed_t);
        assert!(
            search.final_candidate_count >= 1,
            "the real R5 step path must survive consistency pruning"
        );
        assert!(
            actual_steps_match_observation(block, observed_m, &observed_t),
            "actual R5 steps should reproduce the observed T table using M[1040]"
        );
        assert!(
            actual_steps_remain_possible(block, &search.possible_step_masks),
            "actual R5 nibbles must remain in the candidate masks"
        );

        let reconstructed_r5 = reconstruct_r5_bytes(&search.possible_step_masks);
        if let Some(reconstructed_r5) = reconstructed_r5 {
            assert_eq!(
                reconstructed_r5, block.r5_bytes,
                "a uniquely reconstructed R5 output must match the instrumented test value"
            );
        }

        if search.final_candidate_count == 1 {
            unique_step_path_blocks += 1;
        }
        if search.final_position_count <= 2 {
            tightly_pruned_position_blocks += 1;
        }
        max_final_candidates = max_final_candidates.max(search.final_candidate_count);
        max_final_positions = max_final_positions.max(search.final_position_count);

        block_reports.push(BlockReport {
            block_index,
            after_1: search.prefix_candidate_counts[0],
            after_2: search.prefix_candidate_counts[1],
            after_4: search.prefix_candidate_counts[3],
            after_8: search.prefix_candidate_counts[7],
            after_16: search.prefix_candidate_counts[15],
            after_32: search.prefix_candidate_counts[31],
            after_64: search.prefix_candidate_counts[63],
            final_candidate_count: search.final_candidate_count,
            final_position_count: search.final_position_count,
            resolved_step_count: search.resolved_step_count,
            resolved_r5_byte_count: search.resolved_r5_byte_count,
            r5_output_reconstructed: reconstructed_r5.is_some(),
        });

        println!(
            "block {:02}: candidates after 1/2/4/8/16/32/64 bytes = {}/{}/{}/{}/{}/{}/{}; final positions = {}; resolved R5 nibbles = {}/64",
            block_index,
            search.prefix_candidate_counts[0],
            search.prefix_candidate_counts[1],
            search.prefix_candidate_counts[3],
            search.prefix_candidate_counts[7],
            search.prefix_candidate_counts[15],
            search.prefix_candidate_counts[31],
            search.prefix_candidate_counts[63],
            search.final_position_count,
            search.resolved_step_count,
        );
    }

    println!("Unique final R5-step path blocks : {unique_step_path_blocks}/{BLOCKS}");
    println!("Blocks with <=2 final positions  : {tightly_pruned_position_blocks}/{BLOCKS}");
    println!("Max final candidate count        : {max_final_candidates}");
    println!("Max final position count         : {max_final_positions}");

    let report_path = sigaba_report_path();
    write_sigaba_markdown_report(
        &report_path,
        unique_step_path_blocks,
        tightly_pruned_position_blocks,
        max_final_candidates,
        max_final_positions,
        &block_reports,
        &secrets.password,
        &secrets.salt,
        &secrets.nonce,
    )?;
    println!("Report written to {}", report_path.display());

    assert_eq!(block_reports.len(), BLOCKS);

    Ok(())
}

#[test]
fn pre_shake_analysis_hook_matches_public_keystream_block() {
    let secrets = random_test_secrets();

    let mut public_cipher =
        RotorCipher::new(&secrets.password, &secrets.salt, &secrets.nonce).expect("cipher init");
    let mut analysis_cipher =
        RotorCipher::new(&secrets.password, &secrets.salt, &secrets.nonce).expect("cipher init");

    for _ in 0..4 {
        let public_block = public_cipher.keystream_block_1024();
        let pre_shake = next_pre_shake_block(&mut analysis_cipher);
        let rebuilt = final_keystream_from_table(&pre_shake.table, pre_shake.counter);

        assert_eq!(
            public_block, rebuilt,
            "analysis hook must match the production SHAKE256(T || counter) block"
        );
    }
}

fn repeated_plaintext(len: usize) -> Vec<u8> {
    let phrase = b"KNOWN PLAINTEXT CRIB INSPIRED BY SIGABA CONSISTENCY SEARCH. ";
    let mut out = Vec::with_capacity(len);

    while out.len() < len {
        out.extend_from_slice(phrase);
    }

    out.truncate(len);
    out
}

fn random_test_secrets() -> TestSecrets {
    let mut rng = OsRng;
    let mut password = [0u8; PASSWORD_BYTES];
    let mut salt = [0u8; SALT_BYTES];
    let mut nonce = [0u8; NONCE_BYTES];

    rng.fill_bytes(&mut password);
    rng.fill_bytes(&mut salt);
    rng.fill_bytes(&mut nonce);

    TestSecrets {
        password,
        salt,
        nonce,
    }
}

fn plaintext_chunk(bytes: &[u8], block_index: usize) -> &[u8] {
    let start = block_index * PRE_SHAKE_TABLE_SIZE;
    let end = start + PRE_SHAKE_TABLE_SIZE;
    &bytes[start..end]
}

fn xor_chunks_to_table(a: &[u8], b: &[u8]) -> [u8; PRE_SHAKE_TABLE_SIZE] {
    assert_eq!(a.len(), PRE_SHAKE_TABLE_SIZE);
    assert_eq!(b.len(), PRE_SHAKE_TABLE_SIZE);

    let mut out = [0u8; PRE_SHAKE_TABLE_SIZE];
    for i in 0..PRE_SHAKE_TABLE_SIZE {
        out[i] = a[i] ^ b[i];
    }
    out
}

fn count_consistent_r5_step_paths(
    mixed: &[u8],
    observed_t: &[u8; PRE_SHAKE_TABLE_SIZE],
) -> StepSearchResult {
    let mut counts_by_position = vec![0u128; mixed.len()];
    let mut forward_counts = Vec::with_capacity(PRE_SHAKE_TABLE_SIZE);
    let mut prefix_candidate_counts = [0u128; PRE_SHAKE_TABLE_SIZE];

    for step in 0..16usize {
        let pos = step % mixed.len();
        if mixed[pos] == observed_t[0] {
            counts_by_position[pos] += 1;
        }
    }
    prefix_candidate_counts[0] = counts_by_position.iter().copied().sum();
    forward_counts.push(counts_by_position.clone());

    for prefix_index in 1..PRE_SHAKE_TABLE_SIZE {
        let mut next_counts = vec![0u128; mixed.len()];

        for (pos, &count) in counts_by_position.iter().enumerate() {
            if count == 0 {
                continue;
            }

            for step in 0..16usize {
                let next_pos = (pos + step) % mixed.len();
                if mixed[next_pos] == observed_t[prefix_index] {
                    next_counts[next_pos] = next_counts[next_pos].saturating_add(count);
                }
            }
        }

        counts_by_position = next_counts;
        prefix_candidate_counts[prefix_index] = counts_by_position
            .iter()
            .copied()
            .fold(0u128, u128::saturating_add);
        forward_counts.push(counts_by_position.clone());
    }

    let final_candidate_count = prefix_candidate_counts[PRE_SHAKE_TABLE_SIZE - 1];
    let final_position_count = counts_by_position
        .iter()
        .filter(|&&count| count != 0)
        .count();
    let suffix_counts = suffix_counts_by_position(mixed, observed_t);
    let possible_step_masks = possible_step_masks(mixed, &forward_counts, &suffix_counts);
    let resolved_step_count = possible_step_masks
        .iter()
        .filter(|&&mask| mask.count_ones() == 1)
        .count();
    let resolved_r5_byte_count = possible_step_masks
        .chunks_exact(2)
        .filter(|pair| pair[0].count_ones() == 1 && pair[1].count_ones() == 1)
        .count();

    StepSearchResult {
        prefix_candidate_counts,
        final_candidate_count,
        final_position_count,
        possible_step_masks,
        resolved_step_count,
        resolved_r5_byte_count,
    }
}

fn suffix_counts_by_position(
    mixed: &[u8],
    observed_t: &[u8; PRE_SHAKE_TABLE_SIZE],
) -> Vec<Vec<u128>> {
    let mut suffix_counts = vec![vec![0u128; mixed.len()]; PRE_SHAKE_TABLE_SIZE];
    let last_index = PRE_SHAKE_TABLE_SIZE - 1;

    for (pos, &byte) in mixed.iter().enumerate() {
        if byte == observed_t[last_index] {
            suffix_counts[last_index][pos] = 1;
        }
    }

    for index in (0..last_index).rev() {
        for (pos, &byte) in mixed.iter().enumerate() {
            if byte != observed_t[index] {
                continue;
            }

            let mut count = 0u128;
            for step in 0..16usize {
                let next_pos = (pos + step) % mixed.len();
                count = count.saturating_add(suffix_counts[index + 1][next_pos]);
            }
            suffix_counts[index][pos] = count;
        }
    }

    suffix_counts
}

fn possible_step_masks(
    mixed: &[u8],
    forward_counts: &[Vec<u128>],
    suffix_counts: &[Vec<u128>],
) -> [u16; PRE_SHAKE_TABLE_SIZE] {
    let mut masks = [0u16; PRE_SHAKE_TABLE_SIZE];

    for step in 0..16usize {
        let pos = step % mixed.len();
        if suffix_counts[0][pos] != 0 {
            masks[0] |= 1u16 << step;
        }
    }

    for index in 1..PRE_SHAKE_TABLE_SIZE {
        for (pos, &count) in forward_counts[index - 1].iter().enumerate() {
            if count == 0 {
                continue;
            }

            for step in 0..16usize {
                let next_pos = (pos + step) % mixed.len();
                if suffix_counts[index][next_pos] != 0 {
                    masks[index] |= 1u16 << step;
                }
            }
        }
    }

    masks
}

fn actual_steps_match_observation(
    block: &PreShakeBlock,
    observed_m: &[u8],
    observed_t: &[u8; PRE_SHAKE_TABLE_SIZE],
) -> bool {
    if block.positions.iter().any(|&pos| pos >= observed_m.len()) {
        return false;
    }

    let mut pos = (block.steps[0] as usize) % observed_m.len();
    if block.positions[0] != pos || observed_m[pos] != observed_t[0] {
        return false;
    }

    for (i, &observed_byte) in observed_t.iter().enumerate().skip(1) {
        pos = (pos + block.steps[i] as usize) % observed_m.len();
        if block.positions[i] != pos || observed_m[pos] != observed_byte {
            return false;
        }
    }

    true
}

fn actual_steps_remain_possible(
    block: &PreShakeBlock,
    possible_step_masks: &[u16; PRE_SHAKE_TABLE_SIZE],
) -> bool {
    block
        .steps
        .iter()
        .zip(possible_step_masks.iter())
        .all(|(&step, &mask)| mask & (1u16 << step) != 0)
}

fn reconstruct_r5_bytes(
    possible_step_masks: &[u16; PRE_SHAKE_TABLE_SIZE],
) -> Option<[u8; R5_STEP_BYTES]> {
    if possible_step_masks
        .iter()
        .any(|mask| mask.count_ones() != 1)
    {
        return None;
    }

    let mut r5 = [0u8; R5_STEP_BYTES];
    for (index, pair) in possible_step_masks.chunks_exact(2).enumerate() {
        let high = pair[0].trailing_zeros() as u8;
        let low = pair[1].trailing_zeros() as u8;
        r5[index] = (high << 4) | low;
    }

    Some(r5)
}

fn sigaba_report_path() -> PathBuf {
    env::var("ROTORCIPHER_SIGABA_REPORT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(DEFAULT_REPORT_DIR).join(format!(
                "sigaba_known_plaintext_{}.md",
                current_timestamp_millis()
            ))
        })
}

fn write_sigaba_markdown_report(
    path: &Path,
    unique_step_path_blocks: usize,
    tightly_pruned_position_blocks: usize,
    max_final_candidates: u128,
    max_final_positions: usize,
    block_reports: &[BlockReport],
    password: &[u8],
    salt: &[u8],
    nonce: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let mut markdown = String::new();

    writeln!(
        markdown,
        "# RotorCipher - Relatório de texto claro conhecido inspirado na SIGABA\n"
    )?;
    writeln!(markdown, "## Método\n")?;
    writeln!(
        markdown,
        "Este experimento modela uma versão reduzida do RotorCipher, inspirada na estratégia de cribbing e poda por consistência usada na criptoanálise da SIGABA."
    )?;
    writeln!(
        markdown,
        "Ele não representa uma quebra do modo completo de produção, pois texto claro conhecido contra o RotorCipher real revela apenas o keystream final `SHAKE256(T || counter)`."
    )?;
    writeln!(
        markdown,
        "Aqui, o teste avalia deliberadamente a tabela pré-SHAKE `T[64]`, isto é, o fluxo de 64 bytes selecionado antes da aplicação do SHAKE256."
    )?;
    writeln!(
        markdown,
        "A segunda entrada disponível ao atacante é `M[1040]`, a saída mista obtida depois da fusão dos dados oriundos dos vetores R1, R2, R3 e R4."
    )?;
    writeln!(
        markdown,
        "O atacante não tem acesso aos vetores R1, R2, R3, R4 e R5 em si, pois isso implicaria conhecimento completo do material de chave. Com `T[64]` e `M[1040]`, o objetivo é verificar se é possível reconstruir a saída de 32 bytes produzida por R5 naquela rodada, além de gerar restrições que possam orientar uma etapa posterior de inferência sobre os quatro primeiros rotores.\n"
    )?;
    writeln!(
        markdown,
        "No código atual, a fusão interna tem `{MIXED_SIZE}` bytes. Este ensaio entrega esse buffer completo ao atacante como `M[1040]` e valida que os saltos reais de R5 usados para formar `T[64]` permanecem compatíveis com ele."
    )?;
    writeln!(
        markdown,
        "Neste relatório, os 64 nibbles derivados da saída de 32 bytes de R5 são tratados como saltos de controle. Cada par de nibbles recompõe um byte dessa saída observada indiretamente. O ensaio não reconstrói o vetor interno de R5 nem seus subvetores estruturais.\n"
    )?;

    writeln!(markdown, "## Parâmetros\n")?;
    writeln!(markdown, "- Blocos avaliados: `{BLOCKS}`.")?;
    writeln!(
        markdown,
        "- Tamanho da tabela pré-SHAKE: `{PRE_SHAKE_TABLE_SIZE}` bytes."
    )?;
    writeln!(
        markdown,
        "- Tamanho de `M` conhecido pelo atacante: `{MIXED_SIZE}` bytes, correspondendo à saída pós-fusão de R1, R2, R3 e R4."
    )?;
    writeln!(
        markdown,
        "- Domínio de cada salto de R5: `0..=15` por nibble."
    )?;
    writeln!(
        markdown,
        "- Observação no modelo reduzido: `texto_claro XOR cifra_reduzida = T[64]`."
    )?;
    writeln!(
        markdown,
        "- Tamanho interno da fusão instrumentada no código: `{MIXED_SIZE}` bytes."
    )?;
    writeln!(
        markdown,
        "- Informação conhecida pelo atacante: `T[64]` e `M[1040]`."
    )?;
    writeln!(
        markdown,
        "- Informação não conhecida pelo atacante: vetores internos R1, R2, R3, R4 e R5."
    )?;
    writeln!(
        markdown,
        "- Objetivo do ensaio: verificar se os dados conhecidos permitem reconstruir a saída de 32 bytes de R5, fixar nibbles dessa saída e avaliar se essa poda cria uma base útil para inferir propriedades dos quatro primeiros rotores."
    )?;
    writeln!(
        markdown,
        "- Password aleatória usada no teste: `{}` bytes.",
        password.len()
    )?;
    writeln!(
        markdown,
        "- Password em hexadecimal: `{}`.",
        hex_bytes(password)
    )?;
    writeln!(
        markdown,
        "- Salt aleatório usado no teste: `{}` bytes.",
        salt.len()
    )?;
    writeln!(markdown, "- Salt em hexadecimal: `{}`.", hex_bytes(salt))?;
    writeln!(
        markdown,
        "- Nonce aleatório usado no teste: `{}` bytes.",
        nonce.len()
    )?;
    writeln!(markdown, "- Nonce em hexadecimal: `{}`.", hex_bytes(nonce))?;
    writeln!(
        markdown,
        "- Timestamp Unix do relatório em milissegundos: `{}`.\n",
        current_timestamp_millis()
    )?;

    writeln!(markdown, "## Resumo\n")?;
    writeln!(
        markdown,
        "A Tabela 1 resume a força da poda por consistência no cenário reduzido. A primeira linha mostra quantos blocos permitiram reconstruir integralmente a saída de 32 bytes de R5, isto é, uma única sequência completa de 64 nibbles. As linhas seguintes mostram quantos blocos terminaram com no máximo duas posições finais possíveis, os maiores valores de ambiguidade observados e quantos nibbles da saída de R5 chegaram a ficar fixados mesmo quando a saída completa não foi única.\n"
    )?;
    write_summary_table(
        &mut markdown,
        unique_step_path_blocks,
        tightly_pruned_position_blocks,
        max_final_candidates,
        max_final_positions,
        block_reports,
    )?;

    writeln!(markdown, "\n## Interpretação\n")?;
    writeln!(
        markdown,
        "A busca por consistência reduz agressivamente os caminhos de controle possíveis do quinto rotor quando `T[64]` e `M[1040]` são conhecidos."
    )?;
    writeln!(
        markdown,
        "Nesta execução, ela geralmente reduz a posição final selecionada para uma ou duas possibilidades, mas normalmente não identifica uma sequência única completa dos 64 nibbles de R5."
    )?;
    writeln!(
        markdown,
        "Portanto, o resultado é útil como criptoanálise de modelo reduzido: ele avalia a viabilidade de reconstruir a saída de 32 bytes de R5 a partir de `T` e `M`, mas não reconstrói o vetor interno de R5 nem os vetores R1, R2, R3 e R4. Essa reconstrução estrutural exigiria uma etapa adicional que partisse das restrições produzidas aqui.\n"
    )?;

    writeln!(markdown, "## Resultados por bloco\n")?;
    writeln!(
        markdown,
        "A Tabela 2 mostra a evolução da poda em cada bloco. As colunas `Após 1`, `Após 2`, `Após 4`, `Após 8`, `Após 16`, `Após 32` e `Após 64 bytes` indicam quantos caminhos candidatos de saltos de R5 permanecem compatíveis depois de comparar esse prefixo de `T` contra posições selecionadas em `M[1040]`. A coluna `Caminhos finais` repete a contagem após os 64 bytes completos. A coluna `Posições finais` conta quantas posições finais distintas em `M` ainda podem explicar o último byte observado de `T`."
    )?;
    writeln!(
        markdown,
        "A coluna `Nibbles da saída R5 fixados` mostra quantos dos 64 nibbles de controle ficam determinados por todos os caminhos sobreviventes. A coluna `Bytes da saída R5 fixados` mostra quantos dos 32 bytes produzidos por R5 ficam determinados, exigindo que os dois nibbles daquele byte estejam fixos. `Saída R5 reconstruída` indica se todos os 64 nibbles da saída ficaram únicos."
    )?;
    writeln!(
        markdown,
        "A contagem de caminhos pode aumentar entre prefixos porque ela mede sequências distintas de nibbles, não apenas posições: diferentes sequências podem convergir para bytes compatíveis quando há colisões ou repetições em `M`.\n"
    )?;
    write_block_table(&mut markdown, block_reports)?;

    fs::write(path, markdown)?;
    Ok(())
}

fn write_summary_table(
    markdown: &mut String,
    unique_step_path_blocks: usize,
    tightly_pruned_position_blocks: usize,
    max_final_candidates: u128,
    max_final_positions: usize,
    block_reports: &[BlockReport],
) -> Result<(), std::fmt::Error> {
    let max_resolved_steps = block_reports
        .iter()
        .map(|block| block.resolved_step_count)
        .max()
        .unwrap_or(0);
    let max_resolved_r5_bytes = block_reports
        .iter()
        .map(|block| block.resolved_r5_byte_count)
        .max()
        .unwrap_or(0);

    writeln!(
        markdown,
        "<table border=\"1\" cellspacing=\"0\" cellpadding=\"4\" style=\"border-collapse: collapse; border: 1px solid #555; width: 100%;\">"
    )?;
    writeln!(markdown, "<thead>")?;
    writeln!(markdown, "<tr>")?;
    write_table_cell(markdown, "th", "Métrica", "left", true)?;
    write_table_cell(markdown, "th", "Valor", "right", true)?;
    writeln!(markdown, "</tr>")?;
    writeln!(markdown, "</thead>")?;
    writeln!(markdown, "<tbody>")?;
    write_table_row(
        markdown,
        "Blocos com saída de 32 bytes de R5 reconstruída",
        &format!("{unique_step_path_blocks}/{BLOCKS}"),
    )?;
    write_table_row(
        markdown,
        "Blocos com até duas posições finais",
        &format!("{tightly_pruned_position_blocks}/{BLOCKS}"),
    )?;
    write_table_row(
        markdown,
        "Maior quantidade de caminhos candidatos finais",
        &max_final_candidates.to_string(),
    )?;
    write_table_row(
        markdown,
        "Maior quantidade de posições finais",
        &max_final_positions.to_string(),
    )?;
    write_table_row(
        markdown,
        "Maior quantidade de nibbles da saída R5 fixados",
        &format!("{max_resolved_steps}/{PRE_SHAKE_TABLE_SIZE}"),
    )?;
    write_table_row(
        markdown,
        "Maior quantidade de bytes da saída R5 fixados",
        &format!("{max_resolved_r5_bytes}/{R5_STEP_BYTES}"),
    )?;
    writeln!(markdown, "</tbody>")?;
    writeln!(markdown, "</table>")?;
    Ok(())
}

fn write_block_table(
    markdown: &mut String,
    block_reports: &[BlockReport],
) -> Result<(), std::fmt::Error> {
    writeln!(
        markdown,
        "<table border=\"1\" cellspacing=\"0\" cellpadding=\"4\" style=\"border-collapse: collapse; border: 1px solid #555; width: 100%;\">"
    )?;
    writeln!(markdown, "<thead>")?;
    writeln!(markdown, "<tr>")?;
    for header in [
        "Bloco",
        "Após 1 byte",
        "Após 2 bytes",
        "Após 4 bytes",
        "Após 8 bytes",
        "Após 16 bytes",
        "Após 32 bytes",
        "Após 64 bytes",
        "Caminhos finais",
        "Posições finais",
        "Nibbles da saída R5 fixados",
        "Bytes da saída R5 fixados",
        "Saída R5 reconstruída",
    ] {
        write_table_cell(markdown, "th", header, "right", true)?;
    }
    writeln!(markdown, "</tr>")?;
    writeln!(markdown, "</thead>")?;
    writeln!(markdown, "<tbody>")?;

    for block in block_reports {
        writeln!(markdown, "<tr>")?;
        for value in [
            block.block_index.to_string(),
            block.after_1.to_string(),
            block.after_2.to_string(),
            block.after_4.to_string(),
            block.after_8.to_string(),
            block.after_16.to_string(),
            block.after_32.to_string(),
            block.after_64.to_string(),
            block.final_candidate_count.to_string(),
            block.final_position_count.to_string(),
            format!("{}/{}", block.resolved_step_count, PRE_SHAKE_TABLE_SIZE),
            format!("{}/{}", block.resolved_r5_byte_count, R5_STEP_BYTES),
            if block.r5_output_reconstructed {
                "sim".to_string()
            } else {
                "não".to_string()
            },
        ] {
            write_table_cell(markdown, "td", &value, "right", false)?;
        }
        writeln!(markdown, "</tr>")?;
    }

    writeln!(markdown, "</tbody>")?;
    writeln!(markdown, "</table>")?;
    Ok(())
}

fn write_table_row(
    markdown: &mut String,
    metric: &str,
    value: &str,
) -> Result<(), std::fmt::Error> {
    writeln!(markdown, "<tr>")?;
    write_table_cell(markdown, "td", metric, "left", false)?;
    write_table_cell(markdown, "td", value, "right", false)?;
    writeln!(markdown, "</tr>")?;
    Ok(())
}

fn write_table_cell(
    markdown: &mut String,
    tag: &str,
    value: &str,
    align: &str,
    header: bool,
) -> Result<(), std::fmt::Error> {
    let header_style = if header {
        " background-color: #f2f2f2; font-weight: 600;"
    } else {
        ""
    };

    writeln!(
        markdown,
        "<{tag} style=\"border: 1px solid #555; padding: 4px 8px; text-align: {align}; vertical-align: top;{header_style}\">{value}</{tag}>"
    )
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut out, "{byte:02x}").expect("writing to String cannot fail");
    }
    out
}

fn current_timestamp_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
