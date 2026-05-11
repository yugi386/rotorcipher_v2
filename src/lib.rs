#![allow(dead_code)]

#[cfg(not(test))]
include!("main.rs");

#[cfg(not(test))]
pub mod avalanche {
    use super::{
        KS_BLOCK, Rotor, RotorCipher, build_rotors_from_seed, kdf_argon2id_512, xof_read_exact,
    };
    use rand::{RngCore, rngs::OsRng};
    use sha3::{
        Shake256,
        digest::{ExtendableOutput, Update},
    };
    use std::fmt::Write as _;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};
    use std::{fs, io};

    pub const DEFAULT_TRIALS: usize = 100;
    pub const DEFAULT_REPORT_PATH: &str = "tests/reports/avalanche_effect.md";
    pub const PASSWORD_BYTES: usize = 64;
    pub const PASSWORD_BITS: usize = PASSWORD_BYTES * 8;
    pub const PASSWORD_SEED_BYTES: usize = 32;

    #[derive(Clone, Debug)]
    pub struct AvalancheReportConfig {
        pub trials: usize,
        pub output_path: PathBuf,
        pub salt: [u8; 16],
        pub nonce: [u8; 16],
        pub password_seed: [u8; PASSWORD_SEED_BYTES],
        pub timestamp_suffix: String,
    }

    impl Default for AvalancheReportConfig {
        fn default() -> Self {
            let mut rng = OsRng;
            let mut salt = [0u8; 16];
            let mut nonce = [0u8; 16];
            let mut password_seed = [0u8; PASSWORD_SEED_BYTES];

            rng.fill_bytes(&mut salt);
            rng.fill_bytes(&mut nonce);
            rng.fill_bytes(&mut password_seed);

            Self {
                trials: DEFAULT_TRIALS,
                output_path: PathBuf::from(DEFAULT_REPORT_PATH),
                salt,
                nonce,
                password_seed,
                timestamp_suffix: current_timestamp_suffix(),
            }
        }
    }

    #[derive(Clone, Copy, Debug)]
    pub struct MetricSummary {
        pub mean: f64,
        pub stddev: f64,
        pub min: f64,
        pub max: f64,
    }

    #[derive(Clone, Debug)]
    pub struct AvalancheReportSummary {
        pub trials: usize,
        pub output_path: PathBuf,
        pub seed_diff_bits: MetricSummary,
        pub seed_diff_percent: MetricSummary,
        pub output_diff_bits: MetricSummary,
        pub output_diff_percent: MetricSummary,
        pub global_rotor_data_diff_percent: MetricSummary,
        pub per_rotor_data_diff_percent: [MetricSummary; 5],
    }

    #[derive(Clone, Debug)]
    struct RunningStats {
        n: usize,
        sum: f64,
        sum_sq: f64,
        min: f64,
        max: f64,
    }

    impl RunningStats {
        fn new() -> Self {
            Self {
                n: 0,
                sum: 0.0,
                sum_sq: 0.0,
                min: f64::INFINITY,
                max: f64::NEG_INFINITY,
            }
        }

        fn push(&mut self, value: f64) {
            self.n += 1;
            self.sum += value;
            self.sum_sq += value * value;
            self.min = self.min.min(value);
            self.max = self.max.max(value);
        }

        fn summary(&self) -> MetricSummary {
            if self.n == 0 {
                return MetricSummary {
                    mean: 0.0,
                    stddev: 0.0,
                    min: 0.0,
                    max: 0.0,
                };
            }

            let n = self.n as f64;
            let mean = self.sum / n;
            let variance = (self.sum_sq / n) - (mean * mean);

            MetricSummary {
                mean,
                stddev: variance.max(0.0).sqrt(),
                min: self.min,
                max: self.max,
            }
        }
    }

    impl Default for RunningStats {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    struct RotorComparison {
        rotor_index: usize,
        vecs_a: usize,
        vecs_b: usize,
        bytes_a: usize,
        bytes_b: usize,
        data_diff_bits: usize,
        data_bits_compared: usize,
        data_diff_percent: f64,
        subrotor_diff_bits: usize,
        subrotor_bits_compared: usize,
        subrotor_diff_percent: f64,
        changed_vectors: Vec<usize>,
        len_changed_vectors: Vec<usize>,
        cursor_changed_vectors: Vec<usize>,
    }

    #[derive(Clone, Debug)]
    struct TrialResult {
        trial: usize,
        flipped_bit: usize,
        seed_diff_bits: usize,
        seed_diff_percent: f64,
        output_diff_bits: usize,
        output_diff_percent: f64,
        global_rotor_diff_bits: usize,
        global_rotor_bits_compared: usize,
        global_rotor_diff_percent: f64,
        total_vecs_a: usize,
        total_vecs_b: usize,
        total_bytes_a: usize,
        total_bytes_b: usize,
        rotors: Vec<RotorComparison>,
    }

    pub fn write_markdown_report(
        config: &AvalancheReportConfig,
    ) -> Result<AvalancheReportSummary, Box<dyn std::error::Error>> {
        let (summary, markdown) = generate_markdown_report(config)?;

        if let Some(parent) = summary.output_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        fs::write(&summary.output_path, markdown)?;
        Ok(summary)
    }

    pub fn generate_markdown_report(
        config: &AvalancheReportConfig,
    ) -> Result<(AvalancheReportSummary, String), Box<dyn std::error::Error>> {
        if config.trials == 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "trials must be > 0").into());
        }

        let output_path = timestamped_output_path(&config.output_path, &config.timestamp_suffix);
        let mut trials = Vec::with_capacity(config.trials);

        let mut seed_bits_stats = RunningStats::new();
        let mut seed_percent_stats = RunningStats::new();
        let mut output_bits_stats = RunningStats::new();
        let mut output_percent_stats = RunningStats::new();
        let mut global_rotor_percent_stats = RunningStats::new();

        let mut rotor_data_percent_stats: [RunningStats; 5] =
            std::array::from_fn(|_| RunningStats::new());
        let mut rotor_vecs_a_stats: [RunningStats; 5] =
            std::array::from_fn(|_| RunningStats::new());
        let mut rotor_vecs_b_stats: [RunningStats; 5] =
            std::array::from_fn(|_| RunningStats::new());
        let mut rotor_bytes_a_stats: [RunningStats; 5] =
            std::array::from_fn(|_| RunningStats::new());
        let mut rotor_bytes_b_stats: [RunningStats; 5] =
            std::array::from_fn(|_| RunningStats::new());
        let mut rotor_changed_vectors_stats: [RunningStats; 5] =
            std::array::from_fn(|_| RunningStats::new());
        let mut rotor_len_changed_stats: [RunningStats; 5] =
            std::array::from_fn(|_| RunningStats::new());
        let mut rotor_cursor_changed_stats: [RunningStats; 5] =
            std::array::from_fn(|_| RunningStats::new());
        let mut rotor_vec_count_changed_trials = [0usize; 5];
        let mut rotor_byte_count_changed_trials = [0usize; 5];

        for trial in 0..config.trials {
            let password_a = password_sample(&config.password_seed, trial);
            let flipped_bit = flipped_password_bit_for_trial(trial);
            let password_b = flip_password_bit(password_a, flipped_bit);

            let seed_a = kdf_argon2id_512(&password_a, &config.salt)?;
            let seed_b = kdf_argon2id_512(&password_b, &config.salt)?;
            let seed_diff_bits = hamming_bits(&seed_a, &seed_b);
            let seed_diff_percent = percent(seed_diff_bits, seed_a.len() * 8);

            let rotors_a = build_rotors_from_seed(&seed_a, &config.nonce)?;
            let rotors_b = build_rotors_from_seed(&seed_b, &config.nonce)?;

            let mut cipher_a = RotorCipher {
                rotors: rotors_a.clone(),
                block_counter: 0,
            };
            let mut cipher_b = RotorCipher {
                rotors: rotors_b.clone(),
                block_counter: 0,
            };

            let out_a = cipher_a.keystream_block_1024();
            let out_b = cipher_b.keystream_block_1024();
            let output_diff_bits = hamming_bits(&out_a, &out_b);
            let output_diff_percent = percent(output_diff_bits, KS_BLOCK * 8);

            let mut rotor_results = Vec::with_capacity(5);
            let mut global_rotor_diff_bits = 0usize;
            let mut global_rotor_bits_compared = 0usize;
            let mut total_vecs_a = 0usize;
            let mut total_vecs_b = 0usize;
            let mut total_bytes_a = 0usize;
            let mut total_bytes_b = 0usize;

            for rotor_index in 0..5 {
                let comparison = compare_rotor(
                    rotor_index + 1,
                    &rotors_a[rotor_index],
                    &rotors_b[rotor_index],
                );

                global_rotor_diff_bits += comparison.data_diff_bits;
                global_rotor_bits_compared += comparison.data_bits_compared;
                total_vecs_a += comparison.vecs_a;
                total_vecs_b += comparison.vecs_b;
                total_bytes_a += comparison.bytes_a;
                total_bytes_b += comparison.bytes_b;

                rotor_data_percent_stats[rotor_index].push(comparison.data_diff_percent);
                rotor_vecs_a_stats[rotor_index].push(comparison.vecs_a as f64);
                rotor_vecs_b_stats[rotor_index].push(comparison.vecs_b as f64);
                rotor_bytes_a_stats[rotor_index].push(comparison.bytes_a as f64);
                rotor_bytes_b_stats[rotor_index].push(comparison.bytes_b as f64);
                rotor_changed_vectors_stats[rotor_index]
                    .push(comparison.changed_vectors.len() as f64);
                rotor_len_changed_stats[rotor_index]
                    .push(comparison.len_changed_vectors.len() as f64);
                rotor_cursor_changed_stats[rotor_index]
                    .push(comparison.cursor_changed_vectors.len() as f64);

                if comparison.vecs_a != comparison.vecs_b {
                    rotor_vec_count_changed_trials[rotor_index] += 1;
                }

                if comparison.bytes_a != comparison.bytes_b {
                    rotor_byte_count_changed_trials[rotor_index] += 1;
                }

                rotor_results.push(comparison);
            }

            let global_rotor_diff_percent =
                percent(global_rotor_diff_bits, global_rotor_bits_compared);

            seed_bits_stats.push(seed_diff_bits as f64);
            seed_percent_stats.push(seed_diff_percent);
            output_bits_stats.push(output_diff_bits as f64);
            output_percent_stats.push(output_diff_percent);
            global_rotor_percent_stats.push(global_rotor_diff_percent);

            trials.push(TrialResult {
                trial,
                flipped_bit,
                seed_diff_bits,
                seed_diff_percent,
                output_diff_bits,
                output_diff_percent,
                global_rotor_diff_bits,
                global_rotor_bits_compared,
                global_rotor_diff_percent,
                total_vecs_a,
                total_vecs_b,
                total_bytes_a,
                total_bytes_b,
                rotors: rotor_results,
            });
        }

        let summary = AvalancheReportSummary {
            trials: config.trials,
            output_path: output_path.clone(),
            seed_diff_bits: seed_bits_stats.summary(),
            seed_diff_percent: seed_percent_stats.summary(),
            output_diff_bits: output_bits_stats.summary(),
            output_diff_percent: output_percent_stats.summary(),
            global_rotor_data_diff_percent: global_rotor_percent_stats.summary(),
            per_rotor_data_diff_percent: std::array::from_fn(|i| {
                rotor_data_percent_stats[i].summary()
            }),
        };

        let mut markdown = String::new();
        write_report_header(&mut markdown, config, &output_path);
        write_summary(&mut markdown, &summary);
        write_rotor_aggregate(
            &mut markdown,
            config.trials,
            &rotor_data_percent_stats,
            &rotor_vecs_a_stats,
            &rotor_vecs_b_stats,
            &rotor_bytes_a_stats,
            &rotor_bytes_b_stats,
            &rotor_changed_vectors_stats,
            &rotor_len_changed_stats,
            &rotor_cursor_changed_stats,
            &rotor_vec_count_changed_trials,
            &rotor_byte_count_changed_trials,
        );
        write_output_histogram(&mut markdown, &trials);
        write_trial_summary_table(&mut markdown, &trials);
        write_rotor_detail_table(&mut markdown, &trials);

        Ok((summary, markdown))
    }

    fn write_report_header(
        markdown: &mut String,
        config: &AvalancheReportConfig,
        output_path: &Path,
    ) {
        writeln!(markdown, "# RotorCipher - Avalanche effect report\n").unwrap();
        writeln!(markdown, "## Method\n").unwrap();
        writeln!(
            markdown,
            "- Tentativas (`trials`): `{}` amostras pseudoaleatórias de password.",
            config.trials
        )
        .unwrap();
        writeln!(
            markdown,
            "- Tamanho da password: `{}` bytes (`{}` bits).",
            PASSWORD_BYTES, PASSWORD_BITS
        )
        .unwrap();
        writeln!(
            markdown,
            "- Perturbação: um único bit da password `A` é invertido antes do Argon2id para criar a password `B`."
        )
        .unwrap();
        writeln!(
            markdown,
            "- Seleção do bit: `(trial * 73 + 19) mod {}` com numeração MSB-first.",
            PASSWORD_BITS
        )
        .unwrap();
        writeln!(
            markdown,
            "- Gerador de password: SHAKE256 com domínio `ROTORCIPHER-AVALANCHE-PASSWORD-V2`, seed aleatória do relatório e número da tentativa."
        )
        .unwrap();
        writeln!(
            markdown,
            "- Seed aleatória das passwords: `{}`.",
            hex_bytes(&config.password_seed)
        )
        .unwrap();
        writeln!(
            markdown,
            "- Salt aleatório do relatório: `{}`. Ele fica fixo dentro desta execução para isolar a mudança da password.",
            hex_bytes(&config.salt)
        )
        .unwrap();
        writeln!(
            markdown,
            "- Nonce aleatório do relatório: `{}`. Ele fica fixo dentro desta execução para isolar a mudança da password.",
            hex_bytes(&config.nonce)
        )
        .unwrap();
        writeln!(
            markdown,
            "- Saída fixa comparada depois do SHAKE256 final: `{}` bytes (`{}` bits).",
            KS_BLOCK,
            KS_BLOCK * 8
        )
        .unwrap();
        writeln!(
            markdown,
            "- Timestamp usado no nome do arquivo: `{}`.",
            config.timestamp_suffix
        )
        .unwrap();
        writeln!(markdown, "- Arquivo gerado: `{}`.\n", output_path.display()).unwrap();
    }

    fn write_summary(markdown: &mut String, summary: &AvalancheReportSummary) {
        writeln!(markdown, "## Global summary\n").unwrap();
        writeln!(
            markdown,
            "Esta seção resume todas as tentativas do teste de avalanche. Em cada tentativa, a password `A` é comparada com a password `B`, que difere em apenas um bit antes do Argon2id. Valores próximos de 50% indicam que a mudança de um bit se espalhou de forma ampla pelo material derivado.\n"
        )
        .unwrap();
        writeln!(
            markdown,
            "**Parâmetros avaliados:** `Seed diff` mede a diferença na seed de 512 bits gerada pelo Argon2id; `Rotor data diff` mede a diferença global nos bytes internos dos rotores; `Output diff` mede a diferença no bloco final de keystream de 1024 bytes.\n"
        )
        .unwrap();
        writeln!(
            markdown,
            "**Colunas da tabela:** `Metric` é a métrica medida; `Mean` é a média entre as tentativas; `Stddev` é o desvio padrão; `Min` é o menor valor observado; `Max` é o maior valor observado.\n"
        )
        .unwrap();

        let columns = [
            ("Metric", CellAlign::Left),
            ("Mean", CellAlign::Right),
            ("Stddev", CellAlign::Right),
            ("Min", CellAlign::Right),
            ("Max", CellAlign::Right),
        ];
        write_bordered_table_open(markdown, &columns);
        write_metric_row(markdown, &columns, "Seed diff bits", summary.seed_diff_bits);
        write_metric_row(markdown, &columns, "Seed diff %", summary.seed_diff_percent);
        write_metric_row(
            markdown,
            &columns,
            "Rotor data diff %",
            summary.global_rotor_data_diff_percent,
        );
        write_metric_row(
            markdown,
            &columns,
            "Output diff bits",
            summary.output_diff_bits,
        );
        write_metric_row(
            markdown,
            &columns,
            "Output diff %",
            summary.output_diff_percent,
        );
        write_bordered_table_close(markdown);
        writeln!(markdown).unwrap();
    }

    fn write_rotor_aggregate(
        markdown: &mut String,
        trials: usize,
        rotor_data_percent_stats: &[RunningStats; 5],
        rotor_vecs_a_stats: &[RunningStats; 5],
        rotor_vecs_b_stats: &[RunningStats; 5],
        rotor_bytes_a_stats: &[RunningStats; 5],
        rotor_bytes_b_stats: &[RunningStats; 5],
        rotor_changed_vectors_stats: &[RunningStats; 5],
        rotor_len_changed_stats: &[RunningStats; 5],
        rotor_cursor_changed_stats: &[RunningStats; 5],
        rotor_vec_count_changed_trials: &[usize; 5],
        rotor_byte_count_changed_trials: &[usize; 5],
    ) {
        writeln!(markdown, "## Per-rotor aggregate\n").unwrap();
        writeln!(
            markdown,
            "Esta seção agrega os resultados por rotor, considerando os cinco rotores separadamente. `A` é a máquina gerada com a password original da tentativa; `B` é a máquina gerada com a password de um bit invertido, usando o mesmo salt e o mesmo nonce daquela execução.\n"
        )
        .unwrap();
        writeln!(
            markdown,
            "**Parâmetros avaliados:** diferença percentual dos bytes internos do rotor, quantidade de vetores/subrotores, tamanho total em bytes, mudanças de quantidade, mudanças de comprimento e mudanças de cursor.\n"
        )
        .unwrap();
        writeln!(
            markdown,
            "**Colunas da tabela:** `Rotor` é o índice do rotor; `Data diff % mean` é a média da porcentagem de bits diferentes nos dados do rotor; `Data diff % min-max` mostra menor e maior porcentagem observada; `Avg vecs A->B` mostra a média de vetores em `A` e em `B`; `Avg bytes A->B` mostra a média de bytes internos em `A` e em `B`; `Vec count changed` conta em quantas tentativas a quantidade de vetores mudou; `Byte count changed` conta em quantas tentativas o tamanho em bytes mudou; `Avg changed vectors` é a média de vetores com alguma alteração; `Avg length changes` é a média de vetores cujo comprimento mudou; `Avg cursor changes` é a média de vetores cujo cursor mudou.\n"
        )
        .unwrap();

        let columns = [
            ("Rotor", CellAlign::Right),
            ("Data diff % mean", CellAlign::Right),
            ("Data diff % min-max", CellAlign::Right),
            ("Avg vecs A->B", CellAlign::Right),
            ("Avg bytes A->B", CellAlign::Right),
            ("Vec count changed", CellAlign::Right),
            ("Byte count changed", CellAlign::Right),
            ("Avg changed vectors", CellAlign::Right),
            ("Avg length changes", CellAlign::Right),
            ("Avg cursor changes", CellAlign::Right),
        ];
        write_bordered_table_open(markdown, &columns);

        for rotor_index in 0..5 {
            let data = rotor_data_percent_stats[rotor_index].summary();
            let vecs_a = rotor_vecs_a_stats[rotor_index].summary();
            let vecs_b = rotor_vecs_b_stats[rotor_index].summary();
            let bytes_a = rotor_bytes_a_stats[rotor_index].summary();
            let bytes_b = rotor_bytes_b_stats[rotor_index].summary();
            let changed = rotor_changed_vectors_stats[rotor_index].summary();
            let len_changed = rotor_len_changed_stats[rotor_index].summary();
            let cursor_changed = rotor_cursor_changed_stats[rotor_index].summary();

            let cells = [
                (rotor_index + 1).to_string(),
                format!("{:.4}", data.mean),
                format!("{:.4}-{:.4}", data.min, data.max),
                format!("{:.2}->{:.2}", vecs_a.mean, vecs_b.mean),
                format!("{:.2}->{:.2}", bytes_a.mean, bytes_b.mean),
                format!("{}/{}", rotor_vec_count_changed_trials[rotor_index], trials),
                format!(
                    "{}/{}",
                    rotor_byte_count_changed_trials[rotor_index], trials
                ),
                format!("{:.2}", changed.mean),
                format!("{:.2}", len_changed.mean),
                format!("{:.2}", cursor_changed.mean),
            ];
            write_bordered_table_row(markdown, &columns, &cells);
        }

        write_bordered_table_close(markdown);
        writeln!(markdown).unwrap();
    }

    fn write_output_histogram(markdown: &mut String, trials: &[TrialResult]) {
        const BIN_WIDTH_BITS: usize = 64;
        let mut bins = vec![0usize; (KS_BLOCK * 8 / BIN_WIDTH_BITS) + 1];

        for trial in trials {
            let bin = trial.output_diff_bits / BIN_WIDTH_BITS;
            bins[bin] += 1;
        }

        writeln!(markdown, "## Output Hamming-distance histogram\n").unwrap();
        writeln!(
            markdown,
            "Esta seção mostra a distribuição da distância de Hamming da saída final. A distância de Hamming é a quantidade de bits diferentes entre a saída de `A` e a saída de `B`; para uma saída de {} bits, o comportamento esperado em um bom efeito avalanche fica concentrado perto de 4096 bits.\n",
            KS_BLOCK * 8
        )
        .unwrap();
        writeln!(
            markdown,
            "**Parâmetros avaliados:** cada tentativa contribui com uma distância de Hamming da saída final, agrupada em faixas de {} bits para facilitar a leitura.\n",
            BIN_WIDTH_BITS
        )
        .unwrap();
        writeln!(
            markdown,
            "**Colunas da tabela:** `Bits range` é a faixa inclusiva de bits diferentes observados; `Trials` é a quantidade de tentativas que caíram naquela faixa.\n"
        )
        .unwrap();

        let columns = [
            ("Bits range", CellAlign::Right),
            ("Trials", CellAlign::Right),
        ];
        write_bordered_table_open(markdown, &columns);

        for (bin, count) in bins.iter().enumerate() {
            if *count == 0 {
                continue;
            }

            let start = bin * BIN_WIDTH_BITS;
            let end = (start + BIN_WIDTH_BITS - 1).min(KS_BLOCK * 8);
            let cells = [format!("{}-{}", start, end), count.to_string()];
            write_bordered_table_row(markdown, &columns, &cells);
        }

        write_bordered_table_close(markdown);
        writeln!(markdown).unwrap();
    }

    fn write_trial_summary_table(markdown: &mut String, trials: &[TrialResult]) {
        writeln!(markdown, "## Per-trial summary\n").unwrap();
        writeln!(
            markdown,
            "Esta seção lista cada tentativa individualmente para permitir auditoria dos valores agregados.\n"
        )
        .unwrap();
        writeln!(
            markdown,
            "**Colunas da tabela:** `Trial` é o índice da tentativa; `Flipped bit` é o bit invertido na password; `Seed diff` é a distância de Hamming na seed Argon2id; `Rotor data diff` é a distância global nos dados dos rotores; `Output diff` é a distância no bloco final; `Total vecs A->B` compara o total de vetores de `A` e `B`; `Total bytes A->B` compara o total de bytes internos de `A` e `B`.\n"
        )
        .unwrap();

        let columns = [
            ("Trial", CellAlign::Right),
            ("Flipped bit", CellAlign::Right),
            ("Seed diff", CellAlign::Right),
            ("Rotor data diff", CellAlign::Right),
            ("Output diff", CellAlign::Right),
            ("Total vecs A->B", CellAlign::Right),
            ("Total bytes A->B", CellAlign::Right),
        ];
        write_bordered_table_open(markdown, &columns);

        for trial in trials {
            let cells = [
                trial.trial.to_string(),
                trial.flipped_bit.to_string(),
                format!("{} ({:.4}%)", trial.seed_diff_bits, trial.seed_diff_percent),
                format!(
                    "{} ({:.4}%)",
                    trial.global_rotor_diff_bits, trial.global_rotor_diff_percent
                ),
                format!(
                    "{} ({:.4}%)",
                    trial.output_diff_bits, trial.output_diff_percent
                ),
                format!("{}->{}", trial.total_vecs_a, trial.total_vecs_b),
                format!("{}->{}", trial.total_bytes_a, trial.total_bytes_b),
            ];
            write_bordered_table_row(markdown, &columns, &cells);
        }

        write_bordered_table_close(markdown);
        writeln!(markdown).unwrap();
    }

    fn write_rotor_detail_table(markdown: &mut String, trials: &[TrialResult]) {
        writeln!(markdown, "## Per-trial rotor details\n").unwrap();
        writeln!(
            markdown,
            "Esta seção detalha cada rotor dentro de cada tentativa, útil para verificar onde a mudança apareceu na estrutura interna.\n"
        )
        .unwrap();
        writeln!(
            markdown,
            "**Colunas da tabela:** `Trial` é a tentativa; `Rotor` é o índice do rotor; `Vecs A->B` compara a quantidade de vetores; `Bytes A->B` compara o tamanho interno; `Data diff` mostra bits diferentes sobre bits comparados nos dados do rotor; `Subrotor diff` mostra bits diferentes nos segmentos comuns dos vetores; `Changed vectors` lista os vetores alterados; `Len changes` lista vetores com mudança de comprimento; `Cursor changes` lista vetores com mudança de cursor.\n"
        )
        .unwrap();

        let columns = [
            ("Trial", CellAlign::Right),
            ("Rotor", CellAlign::Right),
            ("Vecs A->B", CellAlign::Right),
            ("Bytes A->B", CellAlign::Right),
            ("Data diff", CellAlign::Right),
            ("Subrotor diff", CellAlign::Right),
            ("Changed vectors", CellAlign::Left),
            ("Len changes", CellAlign::Left),
            ("Cursor changes", CellAlign::Left),
        ];
        write_bordered_table_open(markdown, &columns);

        for trial in trials {
            for rotor in &trial.rotors {
                let cells = [
                    trial.trial.to_string(),
                    rotor.rotor_index.to_string(),
                    format!("{}->{}", rotor.vecs_a, rotor.vecs_b),
                    format!("{}->{}", rotor.bytes_a, rotor.bytes_b),
                    format!(
                        "{} / {} ({:.4}%)",
                        rotor.data_diff_bits, rotor.data_bits_compared, rotor.data_diff_percent
                    ),
                    format!(
                        "{} / {} ({:.4}%)",
                        rotor.subrotor_diff_bits,
                        rotor.subrotor_bits_compared,
                        rotor.subrotor_diff_percent
                    ),
                    format_ranges(&rotor.changed_vectors),
                    format_ranges(&rotor.len_changed_vectors),
                    format_ranges(&rotor.cursor_changed_vectors),
                ];
                write_bordered_table_row(markdown, &columns, &cells);
            }
        }

        write_bordered_table_close(markdown);
        writeln!(markdown).unwrap();
    }

    fn write_metric_row(
        markdown: &mut String,
        columns: &[TableColumn<'_>],
        name: &str,
        metric: MetricSummary,
    ) {
        let cells = [
            name.to_string(),
            format!("{:.4}", metric.mean),
            format!("{:.4}", metric.stddev),
            format!("{:.4}", metric.min),
            format!("{:.4}", metric.max),
        ];
        write_bordered_table_row(markdown, columns, &cells);
    }

    type TableColumn<'a> = (&'a str, CellAlign);

    #[derive(Clone, Copy)]
    enum CellAlign {
        Left,
        Right,
    }

    impl CellAlign {
        fn css(self) -> &'static str {
            match self {
                Self::Left => "left",
                Self::Right => "right",
            }
        }
    }

    fn write_bordered_table_open(markdown: &mut String, columns: &[TableColumn<'_>]) {
        writeln!(
            markdown,
            "<table border=\"1\" cellspacing=\"0\" cellpadding=\"4\" style=\"border-collapse: collapse; border: 1px solid #555; width: 100%;\">"
        )
        .unwrap();
        writeln!(markdown, "<thead>").unwrap();
        writeln!(markdown, "<tr>").unwrap();

        for (title, align) in columns {
            write_bordered_cell(markdown, "th", *align, title, true);
        }

        writeln!(markdown, "</tr>").unwrap();
        writeln!(markdown, "</thead>").unwrap();
        writeln!(markdown, "<tbody>").unwrap();
    }

    fn write_bordered_table_row(
        markdown: &mut String,
        columns: &[TableColumn<'_>],
        cells: &[String],
    ) {
        assert_eq!(columns.len(), cells.len());
        writeln!(markdown, "<tr>").unwrap();

        for ((_, align), cell) in columns.iter().zip(cells) {
            write_bordered_cell(markdown, "td", *align, cell, false);
        }

        writeln!(markdown, "</tr>").unwrap();
    }

    fn write_bordered_table_close(markdown: &mut String) {
        writeln!(markdown, "</tbody>").unwrap();
        writeln!(markdown, "</table>").unwrap();
    }

    fn write_bordered_cell(
        markdown: &mut String,
        tag: &str,
        align: CellAlign,
        value: &str,
        header: bool,
    ) {
        let background = if header {
            " background-color: #f2f2f2; font-weight: 600;"
        } else {
            ""
        };

        writeln!(
            markdown,
            "<{tag} style=\"border: 1px solid #555; padding: 4px 8px; text-align: {};{}\">{}</{tag}>",
            align.css(),
            background,
            escape_html(value)
        )
        .unwrap();
    }

    fn escape_html(value: &str) -> String {
        let mut escaped = String::with_capacity(value.len());

        for ch in value.chars() {
            match ch {
                '&' => escaped.push_str("&amp;"),
                '<' => escaped.push_str("&lt;"),
                '>' => escaped.push_str("&gt;"),
                '"' => escaped.push_str("&quot;"),
                _ => escaped.push(ch),
            }
        }

        escaped
    }

    fn compare_rotor(rotor_index: usize, a: &Rotor, b: &Rotor) -> RotorComparison {
        let common_data_bytes = a.data.len().min(b.data.len());
        let data_diff_bits =
            hamming_bits(&a.data[..common_data_bytes], &b.data[..common_data_bytes]);
        let data_bits_compared = common_data_bytes * 8;
        let data_diff_percent = percent(data_diff_bits, data_bits_compared);

        let common_vecs = a.vecs.len().min(b.vecs.len());
        let max_vecs = a.vecs.len().max(b.vecs.len());
        let mut changed_vectors = Vec::new();
        let mut len_changed_vectors = Vec::new();
        let mut cursor_changed_vectors = Vec::new();
        let mut subrotor_diff_bits = 0usize;
        let mut subrotor_bits_compared = 0usize;

        for vector_index in 0..common_vecs {
            let va = &a.vecs[vector_index];
            let vb = &b.vecs[vector_index];
            let common_len = va.len.min(vb.len);
            let sub_diff_bits = hamming_bits(
                &a.data[va.offset..va.offset + common_len],
                &b.data[vb.offset..vb.offset + common_len],
            );

            subrotor_diff_bits += sub_diff_bits;
            subrotor_bits_compared += common_len * 8;

            let len_changed = va.len != vb.len;
            let cursor_changed = va.cursor != vb.cursor;

            if len_changed {
                len_changed_vectors.push(vector_index + 1);
            }

            if cursor_changed {
                cursor_changed_vectors.push(vector_index + 1);
            }

            if sub_diff_bits > 0 || len_changed || cursor_changed {
                changed_vectors.push(vector_index + 1);
            }
        }

        for vector_index in (common_vecs + 1)..=max_vecs {
            changed_vectors.push(vector_index);
            len_changed_vectors.push(vector_index);
            cursor_changed_vectors.push(vector_index);
        }

        RotorComparison {
            rotor_index,
            vecs_a: a.vecs.len(),
            vecs_b: b.vecs.len(),
            bytes_a: a.data.len(),
            bytes_b: b.data.len(),
            data_diff_bits,
            data_bits_compared,
            data_diff_percent,
            subrotor_diff_bits,
            subrotor_bits_compared,
            subrotor_diff_percent: percent(subrotor_diff_bits, subrotor_bits_compared),
            changed_vectors,
            len_changed_vectors,
            cursor_changed_vectors,
        }
    }

    fn password_sample(
        password_seed: &[u8; PASSWORD_SEED_BYTES],
        trial: usize,
    ) -> [u8; PASSWORD_BYTES] {
        let mut shake = Shake256::default();
        shake.update(b"ROTORCIPHER-AVALANCHE-PASSWORD-V2");
        shake.update(password_seed);
        shake.update(&(trial as u64).to_be_bytes());

        let mut reader = shake.finalize_xof();
        let mut password = [0u8; PASSWORD_BYTES];
        xof_read_exact(&mut reader, &mut password);
        password
    }

    fn flipped_password_bit_for_trial(trial: usize) -> usize {
        (trial * 73 + 19) % PASSWORD_BITS
    }

    fn flip_password_bit(
        mut password: [u8; PASSWORD_BYTES],
        bit_index: usize,
    ) -> [u8; PASSWORD_BYTES] {
        let byte_index = bit_index / 8;
        let bit_in_byte = 7 - (bit_index % 8);
        password[byte_index] ^= 1u8 << bit_in_byte;
        password
    }

    fn hamming_bits(a: &[u8], b: &[u8]) -> usize {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x ^ y).count_ones() as usize)
            .sum()
    }

    fn percent(diff_bits: usize, total_bits: usize) -> f64 {
        if total_bits == 0 {
            0.0
        } else {
            (diff_bits as f64 / total_bits as f64) * 100.0
        }
    }

    fn hex_bytes(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            write!(out, "{:02x}", byte).unwrap();
        }
        out
    }

    fn format_ranges(values: &[usize]) -> String {
        if values.is_empty() {
            return "-".to_string();
        }

        let mut values = values.to_vec();
        values.sort_unstable();
        values.dedup();

        let mut out = String::new();
        let mut start = values[0];
        let mut previous = values[0];

        for &value in &values[1..] {
            if value == previous + 1 {
                previous = value;
                continue;
            }

            push_range(&mut out, start, previous);
            start = value;
            previous = value;
        }

        push_range(&mut out, start, previous);
        out
    }

    fn push_range(out: &mut String, start: usize, end: usize) {
        if !out.is_empty() {
            out.push_str(", ");
        }

        if start == end {
            write!(out, "{}", start).unwrap();
        } else {
            write!(out, "{}-{}", start, end).unwrap();
        }
    }

    fn timestamped_output_path(base_path: &Path, timestamp_suffix: &str) -> PathBuf {
        let stem = base_path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("avalanche_effect");
        let extension = base_path.extension().and_then(|value| value.to_str());
        let mut file_name = format!("{}_{}", stem, timestamp_suffix);

        if let Some(extension) = extension {
            if !extension.is_empty() {
                file_name.push('.');
                file_name.push_str(extension);
            }
        }

        match base_path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.join(file_name),
            _ => PathBuf::from(file_name),
        }
    }

    fn current_timestamp_suffix() -> String {
        let duration = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        duration.as_millis().to_string()
    }
}

#[cfg(all(feature = "cryptanalysis", not(test)))]
pub mod cryptanalysis {
    use super::{KS_BLOCK, OUT_SIZE, R5_SIZE, RotorCipher, mul_mod_65537, xof_read_exact};
    use sha3::{
        Shake256,
        digest::{ExtendableOutput, Update},
    };

    pub const MIXED_SIZE: usize = OUT_SIZE;
    pub const PRE_SHAKE_TABLE_SIZE: usize = 64;
    pub const R5_STEP_BYTES: usize = R5_SIZE;
    pub const KEYSTREAM_BLOCK_SIZE: usize = KS_BLOCK;

    #[derive(Clone, Debug)]
    pub struct PreShakeBlock {
        pub counter: u64,
        pub mixed: [u8; MIXED_SIZE],
        pub r5_bytes: [u8; R5_STEP_BYTES],
        pub steps: [u8; PRE_SHAKE_TABLE_SIZE],
        pub positions: [usize; PRE_SHAKE_TABLE_SIZE],
        pub table: [u8; PRE_SHAKE_TABLE_SIZE],
    }

    /// Advances the cipher by one block and returns the rotor material that is
    /// normally hidden by the final SHAKE256 expansion.
    ///
    /// This is intentionally an analysis hook, not an encryption API. It lets
    /// tests model reduced or leakage scenarios such as known-plaintext access
    /// to the pre-SHAKE table `T`.
    pub fn next_pre_shake_block(cipher: &mut RotorCipher) -> PreShakeBlock {
        let counter = cipher.block_counter;

        let mut r1 = [0u8; MIXED_SIZE];
        let mut r2 = [0u8; MIXED_SIZE];
        let mut r3 = [0u8; MIXED_SIZE];
        let mut r4 = [0u8; MIXED_SIZE];
        let mut r5 = [0u8; R5_STEP_BYTES];

        cipher.rotors[0].generate(&mut r1);
        cipher.rotors[1].generate(&mut r2);
        cipher.rotors[2].generate(&mut r3);
        cipher.rotors[3].generate(&mut r4);
        cipher.rotors[4].generate(&mut r5);

        let mut mixed = [0u8; MIXED_SIZE];
        for i in 0..MIXED_SIZE {
            let m1 = mul_mod_65537(r1[i] as u16, r2[i] as u16) as u32;
            let m2 = mul_mod_65537(r3[i] as u16, r4[i] as u16) as u32;
            mixed[i] = ((m1 + m2) & 0xFF) as u8;
        }

        let mut steps = [0u8; PRE_SHAKE_TABLE_SIZE];
        for (i, b) in r5.iter().enumerate() {
            steps[2 * i] = (b >> 4) & 0x0F;
            steps[2 * i + 1] = b & 0x0F;
        }

        let mut table = [0u8; PRE_SHAKE_TABLE_SIZE];
        let mut positions = [0usize; PRE_SHAKE_TABLE_SIZE];
        let mut pos = (steps[0] as usize) % MIXED_SIZE;
        positions[0] = pos;
        table[0] = mixed[pos];

        for k in 1..PRE_SHAKE_TABLE_SIZE {
            pos = (pos + steps[k] as usize) % MIXED_SIZE;
            positions[k] = pos;
            table[k] = mixed[pos];
        }

        cipher.block_counter = cipher.block_counter.wrapping_add(1);

        PreShakeBlock {
            counter,
            mixed,
            r5_bytes: r5,
            steps,
            positions,
            table,
        }
    }

    pub fn final_keystream_from_table(
        table: &[u8; PRE_SHAKE_TABLE_SIZE],
        counter: u64,
    ) -> [u8; KEYSTREAM_BLOCK_SIZE] {
        let mut shake = Shake256::default();
        shake.update(table);
        shake.update(&counter.to_be_bytes());

        let mut reader = shake.finalize_xof();
        let mut keystream = [0u8; KEYSTREAM_BLOCK_SIZE];
        xof_read_exact(&mut reader, &mut keystream);
        keystream
    }
}
