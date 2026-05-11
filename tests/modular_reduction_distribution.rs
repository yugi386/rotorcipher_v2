use rayon::prelude::*;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const BYTE_VALUES: usize = 256;
const FORMULA_COUNT: usize = 3;
const PAIR_VALUES: usize = BYTE_VALUES * BYTE_VALUES;
const DEFAULT_REPORT_DIR: &str = "tests/reports";
const TOTAL_COMBINATIONS: u64 = 256_u64.pow(4);
const CURRENT_FORMULA_INDEX: usize = 0;

const FORMULAS: [FormulaInfo; FORMULA_COUNT] = [
    FormulaInfo {
        name: "Formula atual",
        expression: "M_i = (((mul_65537(R1_i, R2_i) mod 256) xor R3_i) + rotl8(R4_i, 1)) mod 256",
        note: "Formula implementada em `mix_rotor_bytes`; equilibrada por construcao, pois para R1_i, R2_i e R4_i fixos, R3_i percorre todos os 256 bytes exatamente uma vez.",
    },
    FormulaInfo {
        name: "Formula anterior",
        expression: "M_i = (mul_65537(R1_i, R2_i) + mul_65537(R3_i, R4_i)) mod 256",
        note: "Referencia historica; soma duas distribuicoes enviesadas antes de reduzir para byte.",
    },
    FormulaInfo {
        name: "Alternativa - misturador byte-bijetivo",
        expression: "x = R1_i; x = x + R2_i; x = x xor rotl8(R3_i, 1); x = rotl8(x, 3); x = 45*x + rotl8(R4_i, 5); M_i = x xor rotl8(R2_i, 7)",
        note: "Equilibrada por construcao: para R2_i, R3_i e R4_i fixos, a transformacao de R1_i e uma composicao de bijecoes em bytes.",
    },
];

#[derive(Clone, Copy)]
struct FormulaInfo {
    name: &'static str,
    expression: &'static str,
    note: &'static str,
}

#[test]
#[ignore = "expensive exhaustive 256^4 rotor-mixer distribution test"]
fn current_rotor_mixer_distribution_report() -> Result<(), Box<dyn std::error::Error>> {
    ensure_release_mode()?;

    let started = Instant::now();
    let pair_residues = pair_residue_table();
    let counts_by_formula = exhaustive_formula_counts(&pair_residues);
    let elapsed = started.elapsed();

    for (formula, counts) in FORMULAS.iter().zip(counts_by_formula.iter()) {
        let total: u64 = counts.iter().sum();
        assert_eq!(
            total, TOTAL_COMBINATIONS,
            "a varredura de {} deve cobrir exatamente 256^4 combinacoes",
            formula.name
        );
    }

    let expected_count = TOTAL_COMBINATIONS / BYTE_VALUES as u64;
    assert!(
        counts_by_formula[CURRENT_FORMULA_INDEX]
            .iter()
            .all(|&count| count == expected_count),
        "a formula atual deve produzir exatamente {expected_count} ocorrencias por byte"
    );

    let run_id = current_timestamp_millis().to_string();
    let report_path = report_path(&run_id);
    write_report(&report_path, &counts_by_formula, elapsed.as_secs_f64())?;

    println!("Relatorio escrito em {}", report_path.display());
    println!(
        "Combinacoes percorridas por formula: {}",
        TOTAL_COMBINATIONS
    );
    println!("Tempo total: {:.3}s", elapsed.as_secs_f64());

    Ok(())
}

fn ensure_release_mode() -> Result<(), Box<dyn std::error::Error>> {
    if cfg!(debug_assertions) {
        return Err(io::Error::other(
            "este teste deve ser executado em release: cargo test --release --test modular_reduction_distribution -- --ignored --nocapture",
        )
        .into());
    }

    Ok(())
}

fn exhaustive_formula_counts(
    pair_residues: &[u8; PAIR_VALUES],
) -> [[u64; BYTE_VALUES]; FORMULA_COUNT] {
    (0u16..=255)
        .into_par_iter()
        .map(|r1| {
            let mut local = [[0u64; BYTE_VALUES]; FORMULA_COUNT];
            let r1_byte = r1 as u8;

            for r2 in 0u16..=255 {
                let left = pair_residues[pair_index(r1, r2)];
                let r2_byte = r2 as u8;

                for r3 in 0u16..=255 {
                    let row = (r3 as usize) << 8;
                    let r3_byte = r3 as u8;

                    for r4 in 0u16..=255 {
                        let right = pair_residues[row | r4 as usize];
                        let r4_byte = r4 as u8;

                        let current = (left ^ r3_byte).wrapping_add(r4_byte.rotate_left(1));
                        let previous = left.wrapping_add(right);
                        let alternative =
                            balanced_byte_bijection(r1_byte, r2_byte, r3_byte, r4_byte);

                        local[0][current as usize] += 1;
                        local[1][previous as usize] += 1;
                        local[2][alternative as usize] += 1;
                    }
                }
            }

            local
        })
        .reduce(
            || [[0u64; BYTE_VALUES]; FORMULA_COUNT],
            |mut acc, local| {
                for formula in 0..FORMULA_COUNT {
                    for byte in 0..BYTE_VALUES {
                        acc[formula][byte] += local[formula][byte];
                    }
                }

                acc
            },
        )
}

fn pair_residue_table() -> [u8; PAIR_VALUES] {
    let mut table = [0u8; PAIR_VALUES];

    for a in 0u16..=255 {
        for b in 0u16..=255 {
            table[pair_index(a, b)] = (mul_mod_65537(a, b) % 256) as u8;
        }
    }

    table
}

fn balanced_byte_bijection(r1: u8, r2: u8, r3: u8, r4: u8) -> u8 {
    let mut x = r1;
    x = x.wrapping_add(r2);
    x ^= r3.rotate_left(1);
    x = x.rotate_left(3);
    x = x.wrapping_mul(45);
    x = x.wrapping_add(r4.rotate_left(5));
    x ^ r2.rotate_left(7)
}

#[inline]
fn pair_index(a: u16, b: u16) -> usize {
    ((a as usize) << 8) | b as usize
}

#[inline]
fn mul_mod_65537(a: u16, b: u16) -> u16 {
    let aa: u64 = if a == 0 { 65_536 } else { a as u64 };
    let bb: u64 = if b == 0 { 65_536 } else { b as u64 };
    let mut product = (aa * bb) % 65_537;

    if product == 65_536 {
        product = 0;
    }

    product as u16
}

fn write_report(
    path: &Path,
    counts_by_formula: &[[u64; BYTE_VALUES]; FORMULA_COUNT],
    elapsed_seconds: f64,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let expected_uniform = TOTAL_COMBINATIONS as f64 / BYTE_VALUES as f64;

    let mut markdown = String::new();

    writeln!(markdown, "# RotorCipher - Distribuicao do misturador M_i\n")?;
    writeln!(markdown, "## Formula analisada\n")?;

    for formula in FORMULAS {
        writeln!(markdown, "### {}\n", formula.name)?;
        writeln!(markdown, "`{}`\n", formula.expression)?;
        writeln!(markdown, "{}\n", formula.note)?;
    }

    writeln!(markdown, "## Metodo\n")?;
    writeln!(
        markdown,
        "O teste percorre exaustivamente todos os valores de byte para `R1_i`, `R2_i`, `R3_i` e `R4_i`, totalizando `256^4 = {TOTAL_COMBINATIONS}` combinacoes."
    )?;
    writeln!(
        markdown,
        "`mul_65537` segue a convencao do IDEA: a palavra zero e interpretada como `2^16`, e o resultado `2^16` volta a ser representado como zero."
    )?;
    writeln!(
        markdown,
        "O teste deve ser executado em release com `cargo test --release --test modular_reduction_distribution -- --ignored --nocapture`.\n"
    )?;

    writeln!(markdown, "## Resumo comparativo\n")?;
    writeln!(
        markdown,
        "- Total observado por formula: `{TOTAL_COMBINATIONS}`."
    )?;
    writeln!(
        markdown,
        "- Frequencia esperada se uniforme: `{expected_uniform:.0}` por byte."
    )?;
    writeln!(
        markdown,
        "- Tempo de execucao: `{elapsed_seconds:.3}` segundos."
    )?;
    writeln!(markdown, "- Sistema operacional: `{}`.", env::consts::OS)?;
    writeln!(markdown, "- Arquitetura: `{}`.", env::consts::ARCH)?;
    writeln!(
        markdown,
        "- Paralelismo disponivel informado pelo sistema: `{}` threads.\n",
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    )?;

    writeln!(
        markdown,
        "| Formula | Menor frequencia | Maior frequencia | Amplitude | Qui-quadrado | Equilibrada exatamente? |"
    )?;
    writeln!(markdown, "|---|---:|---:|---:|---:|---|")?;

    for (formula, counts) in FORMULAS.iter().zip(counts_by_formula.iter()) {
        let summary = summarize_counts(counts, expected_uniform);
        writeln!(
            markdown,
            "| {} | {} | {} | {} | {:.6} | {} |",
            formula.name,
            summary.min_count,
            summary.max_count,
            summary.max_count - summary.min_count,
            summary.chi_square,
            if summary.is_exactly_balanced {
                "sim"
            } else {
                "nao"
            }
        )?;
    }

    for (formula, counts) in FORMULAS.iter().zip(counts_by_formula.iter()) {
        write_formula_tables(&mut markdown, formula, counts, expected_uniform)?;
    }

    fs::write(path, markdown)?;
    Ok(())
}

struct CountSummary {
    min_count: u64,
    max_count: u64,
    chi_square: f64,
    is_exactly_balanced: bool,
}

fn summarize_counts(counts: &[u64; BYTE_VALUES], expected_uniform: f64) -> CountSummary {
    let min_count = counts.iter().copied().min().unwrap_or(0);
    let max_count = counts.iter().copied().max().unwrap_or(0);
    let chi_square = counts
        .iter()
        .map(|&count| {
            let diff = count as f64 - expected_uniform;
            (diff * diff) / expected_uniform
        })
        .sum::<f64>();
    let expected_count = expected_uniform as u64;
    let is_exactly_balanced = counts.iter().all(|&count| count == expected_count);

    CountSummary {
        min_count,
        max_count,
        chi_square,
        is_exactly_balanced,
    }
}

fn write_formula_tables(
    markdown: &mut String,
    formula: &FormulaInfo,
    counts: &[u64; BYTE_VALUES],
    expected_uniform: f64,
) -> Result<(), Box<dyn std::error::Error>> {
    writeln!(markdown, "\n## {}\n", formula.name)?;
    writeln!(markdown, "`{}`\n", formula.expression)?;

    writeln!(markdown, "### Tabela de frequencias\n")?;
    writeln!(markdown, "| Byte | Quantidade | Desvio da uniformidade |")?;
    writeln!(markdown, "|---:|---:|---:|")?;

    for (byte, &count) in counts.iter().enumerate() {
        let deviation = count as i128 - expected_uniform as i128;
        writeln!(markdown, "| {byte} | {count} | {deviation:+} |")?;
    }

    let mut ranked_counts: Vec<(usize, u64)> = counts.iter().copied().enumerate().collect();
    ranked_counts.sort_unstable_by(|(byte_a, count_a), (byte_b, count_b)| {
        count_b.cmp(count_a).then_with(|| byte_a.cmp(byte_b))
    });

    writeln!(markdown, "\n### Tabela por maior frequencia\n")?;
    writeln!(
        markdown,
        "| Posicao | Byte | Quantidade | Proporcao | Desvio da uniformidade |"
    )?;
    writeln!(markdown, "|---:|---:|---:|---:|---:|")?;

    for (position, (byte, count)) in ranked_counts.iter().enumerate() {
        let proportion = (*count as f64 / TOTAL_COMBINATIONS as f64) * 100.0;
        let deviation = *count as i128 - expected_uniform as i128;
        writeln!(
            markdown,
            "| {} | {} | {} | {:.8}% | {:+} |",
            position + 1,
            byte,
            count,
            proportion,
            deviation
        )?;
    }

    Ok(())
}

fn report_path(run_id: &str) -> PathBuf {
    env::var("ROTORCIPHER_MODULAR_REDUCTION_REPORT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(DEFAULT_REPORT_DIR)
                .join(format!("modular_reduction_distribution_{run_id}.md"))
        })
}

fn current_timestamp_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
