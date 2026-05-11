use aes_gcm::Aes256Gcm;
use aes_gcm::aead::{
    AeadCore, AeadInPlace, KeyInit,
    consts::{U12, U16},
    generic_array::GenericArray,
};
use chacha20poly1305::ChaCha20Poly1305;
use rand::{RngCore, rngs::OsRng};
use sha3::{
    Shake256,
    digest::{ExtendableOutput, Update, XofReader},
};
use std::env;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DEFAULT_REPORT_DIR: &str = "tests/reports";
const DEFAULT_WORK_DIR: &str = "target/rotorcipher_aead_cipher_benchmark";
const KEY_BYTES: usize = 32;
const NONCE_PREFIX_BYTES: usize = 4;
const NONCE_BYTES: usize = 12;
const TAG_BYTES: u64 = 16;
const KB: u64 = 1024;
const MB: u64 = 1024 * KB;
const GB: u64 = 1024 * MB;
const INPUT_CHUNK_BYTES: usize = 1024 * 1024;
const INPUT_DOMAIN: &[u8] = b"ROTORCIPHER-FILE-BENCHMARK-INPUT-V1";

const BENCH_SIZES: &[BenchSize] = &[
    BenchSize::new("100 KB", 100 * KB),
    BenchSize::new("500 KB", 500 * KB),
    BenchSize::new("1 MB", MB),
    BenchSize::new("10 MB", 10 * MB),
    BenchSize::new("100 MB", 100 * MB),
    BenchSize::new("500 MB", 500 * MB),
    BenchSize::new("1 GB", GB),
];

const ALGORITHMS: &[Algorithm] = &[
    Algorithm::new(
        "ChaCha20-Poly1305",
        "chacha20-poly1305",
        ".chacha20poly1305.enc",
    ),
    Algorithm::new("AES-256-GCM", "aes-256-gcm", ".aes256gcm.enc"),
];

#[derive(Clone, Copy, Debug)]
struct BenchSize {
    label: &'static str,
    bytes: u64,
}

impl BenchSize {
    const fn new(label: &'static str, bytes: u64) -> Self {
        Self { label, bytes }
    }
}

#[derive(Clone, Copy, Debug)]
struct Algorithm {
    display_name: &'static str,
    aad_name: &'static [u8],
    ciphertext_extension: &'static str,
}

impl Algorithm {
    const fn new(
        display_name: &'static str,
        aad_name: &'static str,
        ciphertext_extension: &'static str,
    ) -> Self {
        Self {
            display_name,
            aad_name: aad_name.as_bytes(),
            ciphertext_extension,
        }
    }
}

#[derive(Debug)]
struct BenchSecrets {
    aes_gcm_key: [u8; KEY_BYTES],
    aes_gcm_nonce_prefix: [u8; NONCE_PREFIX_BYTES],
    chacha_key: [u8; KEY_BYTES],
    chacha_nonce_prefix: [u8; NONCE_PREFIX_BYTES],
}

#[derive(Debug)]
struct BenchResult {
    algorithm: &'static str,
    label: &'static str,
    plaintext_bytes: u64,
    ciphertext_bytes: u64,
    decrypted_bytes: u64,
    chunks: u64,
    encryption_seconds: f64,
    encryption_mib_per_second: f64,
    decryption_seconds: f64,
    decryption_mib_per_second: f64,
    input_path: PathBuf,
    ciphertext_path: PathBuf,
    decrypted_path: PathBuf,
}

#[test]
#[ignore = "benchmark grande: execute explicitamente em modo release"]
fn aead_file_encryption_benchmark_report() -> Result<(), Box<dyn std::error::Error>> {
    ensure_release_mode()?;

    let run_id = current_timestamp_millis().to_string();
    let work_dir = benchmark_work_dir().join(&run_id);
    fs::create_dir_all(&work_dir)?;

    let report_path = benchmark_report_path(&run_id);
    let secrets = random_bench_secrets();
    let mut results = Vec::with_capacity(BENCH_SIZES.len() * ALGORITHMS.len());

    for (index, size) in BENCH_SIZES.iter().enumerate() {
        let input_path = work_dir.join(format!("plain_{index:02}.bin"));
        write_deterministic_input_file(&input_path, size.bytes, index as u64)?;

        for algorithm in ALGORITHMS {
            let ciphertext_path = ciphertext_path(&input_path, algorithm);
            let decrypted_path = decrypted_path(&ciphertext_path);

            let encryption_started = Instant::now();
            encrypt_file(
                algorithm,
                &secrets,
                &input_path,
                &ciphertext_path,
                size.bytes,
            )?;
            sync_file(&ciphertext_path)?;
            let encryption_elapsed = encryption_started.elapsed();

            let decryption_started = Instant::now();
            decrypt_file(
                algorithm,
                &secrets,
                &ciphertext_path,
                &decrypted_path,
                size.bytes,
            )?;
            sync_file(&decrypted_path)?;
            let decryption_elapsed = decryption_started.elapsed();

            let plaintext_bytes = fs::metadata(&input_path)?.len();
            let ciphertext_bytes = fs::metadata(&ciphertext_path)?.len();
            let decrypted_bytes = fs::metadata(&decrypted_path)?.len();
            let chunks = chunk_count(size.bytes);

            assert_eq!(
                plaintext_bytes, size.bytes,
                "arquivo de entrada com tamanho inesperado para {}",
                size.label
            );
            assert_eq!(
                ciphertext_bytes,
                size.bytes + chunks * TAG_BYTES,
                "ciphertext AEAD deve conter uma tag de 16 bytes por bloco"
            );
            assert_eq!(
                decrypted_bytes, size.bytes,
                "arquivo decifrado com tamanho inesperado para {} usando {}",
                size.label, algorithm.display_name
            );

            results.push(BenchResult {
                algorithm: algorithm.display_name,
                label: size.label,
                plaintext_bytes,
                ciphertext_bytes,
                decrypted_bytes,
                chunks,
                encryption_seconds: encryption_elapsed.as_secs_f64(),
                encryption_mib_per_second: mib_per_second(size.bytes, encryption_elapsed),
                decryption_seconds: decryption_elapsed.as_secs_f64(),
                decryption_mib_per_second: mib_per_second(size.bytes, decryption_elapsed),
                input_path: input_path.clone(),
                ciphertext_path: ciphertext_path.clone(),
                decrypted_path: decrypted_path.clone(),
            });

            cleanup_file(&ciphertext_path)?;
            cleanup_file(&decrypted_path)?;
        }

        cleanup_file(&input_path)?;
    }

    write_benchmark_report(&report_path, &work_dir, &secrets, &results)?;
    println!("Relatório escrito em {}", report_path.display());

    Ok(())
}

fn ensure_release_mode() -> Result<(), Box<dyn std::error::Error>> {
    if cfg!(debug_assertions) {
        return Err(io::Error::other(
            "este benchmark deve ser executado em release: cargo test --release --test aead_cipher_benchmark -- --ignored --nocapture",
        )
        .into());
    }

    Ok(())
}

fn random_bench_secrets() -> BenchSecrets {
    let mut rng = OsRng;
    let mut aes_gcm_key = [0u8; KEY_BYTES];
    let mut aes_gcm_nonce_prefix = [0u8; NONCE_PREFIX_BYTES];
    let mut chacha_key = [0u8; KEY_BYTES];
    let mut chacha_nonce_prefix = [0u8; NONCE_PREFIX_BYTES];

    rng.fill_bytes(&mut aes_gcm_key);
    rng.fill_bytes(&mut aes_gcm_nonce_prefix);
    rng.fill_bytes(&mut chacha_key);
    rng.fill_bytes(&mut chacha_nonce_prefix);

    BenchSecrets {
        aes_gcm_key,
        aes_gcm_nonce_prefix,
        chacha_key,
        chacha_nonce_prefix,
    }
}

fn encrypt_file(
    algorithm: &Algorithm,
    secrets: &BenchSecrets,
    input_path: &Path,
    output_path: &Path,
    plaintext_len: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    match algorithm.display_name {
        "ChaCha20-Poly1305" => {
            let cipher = ChaCha20Poly1305::new_from_slice(&secrets.chacha_key)?;
            encrypt_file_with_cipher(
                algorithm,
                &cipher,
                &secrets.chacha_nonce_prefix,
                input_path,
                output_path,
                plaintext_len,
            )
        }
        "AES-256-GCM" => {
            let cipher = Aes256Gcm::new_from_slice(&secrets.aes_gcm_key)?;
            encrypt_file_with_cipher(
                algorithm,
                &cipher,
                &secrets.aes_gcm_nonce_prefix,
                input_path,
                output_path,
                plaintext_len,
            )
        }
        _ => Err(io::Error::new(io::ErrorKind::InvalidInput, "algoritmo desconhecido").into()),
    }
}

fn decrypt_file(
    algorithm: &Algorithm,
    secrets: &BenchSecrets,
    input_path: &Path,
    output_path: &Path,
    plaintext_len: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    match algorithm.display_name {
        "ChaCha20-Poly1305" => {
            let cipher = ChaCha20Poly1305::new_from_slice(&secrets.chacha_key)?;
            decrypt_file_with_cipher(
                algorithm,
                &cipher,
                &secrets.chacha_nonce_prefix,
                input_path,
                output_path,
                plaintext_len,
            )
        }
        "AES-256-GCM" => {
            let cipher = Aes256Gcm::new_from_slice(&secrets.aes_gcm_key)?;
            decrypt_file_with_cipher(
                algorithm,
                &cipher,
                &secrets.aes_gcm_nonce_prefix,
                input_path,
                output_path,
                plaintext_len,
            )
        }
        _ => Err(io::Error::new(io::ErrorKind::InvalidInput, "algoritmo desconhecido").into()),
    }
}

fn encrypt_file_with_cipher<C>(
    algorithm: &Algorithm,
    cipher: &C,
    nonce_prefix: &[u8; NONCE_PREFIX_BYTES],
    input_path: &Path,
    output_path: &Path,
    plaintext_len: u64,
) -> Result<(), Box<dyn std::error::Error>>
where
    C: AeadInPlace + AeadCore<NonceSize = U12, TagSize = U16>,
{
    let in_file = File::open(input_path)?;
    let mut reader = BufReader::with_capacity(INPUT_CHUNK_BYTES, in_file);
    let out_file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(output_path)?;
    let mut writer = BufWriter::with_capacity(INPUT_CHUNK_BYTES, out_file);
    let mut buf = vec![0u8; INPUT_CHUNK_BYTES];
    let mut chunk_index = 0u64;
    let mut remaining = plaintext_len;

    while remaining != 0 {
        let expected = remaining.min(INPUT_CHUNK_BYTES as u64) as usize;
        reader.read_exact(&mut buf[..expected])?;

        let nonce = chunk_nonce(nonce_prefix, chunk_index);
        let aad = chunk_aad(algorithm, plaintext_len, chunk_index, expected as u64);
        let tag = cipher
            .encrypt_in_place_detached(GenericArray::from_slice(&nonce), &aad, &mut buf[..expected])
            .map_err(|_| io::Error::other("falha ao cifrar bloco AEAD"))?;

        writer.write_all(&buf[..expected])?;
        writer.write_all(tag.as_ref())?;

        chunk_index += 1;
        remaining -= expected as u64;
    }

    writer.flush()?;
    Ok(())
}

fn decrypt_file_with_cipher<C>(
    algorithm: &Algorithm,
    cipher: &C,
    nonce_prefix: &[u8; NONCE_PREFIX_BYTES],
    input_path: &Path,
    output_path: &Path,
    plaintext_len: u64,
) -> Result<(), Box<dyn std::error::Error>>
where
    C: AeadInPlace + AeadCore<NonceSize = U12, TagSize = U16>,
{
    let expected_ciphertext_len = plaintext_len + chunk_count(plaintext_len) * TAG_BYTES;
    let actual_ciphertext_len = fs::metadata(input_path)?.len();
    if actual_ciphertext_len != expected_ciphertext_len {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "tamanho do ciphertext AEAD incompativel com o plaintext informado",
        )
        .into());
    }

    let in_file = File::open(input_path)?;
    let mut reader = BufReader::with_capacity(INPUT_CHUNK_BYTES, in_file);
    let out_file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(output_path)?;
    let mut writer = BufWriter::with_capacity(INPUT_CHUNK_BYTES, out_file);
    let mut buf = vec![0u8; INPUT_CHUNK_BYTES];
    let mut tag = [0u8; TAG_BYTES as usize];
    let mut chunk_index = 0u64;
    let mut remaining = plaintext_len;

    while remaining != 0 {
        let expected = remaining.min(INPUT_CHUNK_BYTES as u64) as usize;
        reader.read_exact(&mut buf[..expected])?;
        reader.read_exact(&mut tag)?;

        let nonce = chunk_nonce(nonce_prefix, chunk_index);
        let aad = chunk_aad(algorithm, plaintext_len, chunk_index, expected as u64);
        cipher
            .decrypt_in_place_detached(
                GenericArray::from_slice(&nonce),
                &aad,
                &mut buf[..expected],
                GenericArray::from_slice(&tag),
            )
            .map_err(|_| io::Error::other("falha de autenticidade ao decifrar bloco AEAD"))?;

        writer.write_all(&buf[..expected])?;

        chunk_index += 1;
        remaining -= expected as u64;
    }

    writer.flush()?;
    Ok(())
}

fn chunk_nonce(prefix: &[u8; NONCE_PREFIX_BYTES], chunk_index: u64) -> [u8; NONCE_BYTES] {
    let mut nonce = [0u8; NONCE_BYTES];
    nonce[..NONCE_PREFIX_BYTES].copy_from_slice(prefix);
    nonce[NONCE_PREFIX_BYTES..].copy_from_slice(&chunk_index.to_be_bytes());
    nonce
}

fn chunk_aad(
    algorithm: &Algorithm,
    plaintext_len: u64,
    chunk_index: u64,
    plaintext_chunk_len: u64,
) -> Vec<u8> {
    let mut aad = Vec::with_capacity(algorithm.aad_name.len() + 24);
    aad.extend_from_slice(algorithm.aad_name);
    aad.extend_from_slice(&plaintext_len.to_be_bytes());
    aad.extend_from_slice(&chunk_index.to_be_bytes());
    aad.extend_from_slice(&plaintext_chunk_len.to_be_bytes());
    aad
}

fn chunk_count(plaintext_len: u64) -> u64 {
    if plaintext_len == 0 {
        0
    } else {
        plaintext_len.div_ceil(INPUT_CHUNK_BYTES as u64)
    }
}

fn write_deterministic_input_file(path: &Path, size_bytes: u64, domain: u64) -> io::Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::with_capacity(INPUT_CHUNK_BYTES, file);
    let mut shake = Shake256::default();
    shake.update(INPUT_DOMAIN);
    shake.update(&domain.to_be_bytes());
    shake.update(&size_bytes.to_be_bytes());
    let mut reader = shake.finalize_xof();
    let mut chunk = vec![0u8; INPUT_CHUNK_BYTES];
    let mut remaining = size_bytes;

    while remaining != 0 {
        let n = remaining.min(chunk.len() as u64) as usize;
        XofReader::read(&mut reader, &mut chunk[..n]);
        writer.write_all(&chunk[..n])?;
        remaining -= n as u64;
    }

    writer.flush()?;
    writer.get_ref().sync_all()
}

fn write_benchmark_report(
    path: &Path,
    work_dir: &Path,
    secrets: &BenchSecrets,
    results: &[BenchResult],
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let mut markdown = String::new();

    writeln!(
        markdown,
        "# ChaCha20-Poly1305 e AES-256-GCM - Benchmark de arquivos\n"
    )?;
    writeln!(markdown, "## Metodo\n")?;
    writeln!(
        markdown,
        "Este benchmark mede cifragem e decifragem de arquivos usando `ChaCha20-Poly1305` e `AES-256-GCM`, para os mesmos tamanhos usados em `tests/full_cipher_benchmark.rs`."
    )?;
    writeln!(
        markdown,
        "Os arquivos sao processados em blocos de 1 MiB. Cada bloco usa um nonce unico de 96 bits formado por um prefixo aleatorio de 32 bits e pelo indice do bloco em 64 bits, e grava uma tag AEAD de 16 bytes logo apos o ciphertext do bloco."
    )?;
    writeln!(
        markdown,
        "O tempo de geracao do arquivo de entrada nao entra na medicao. O arquivo de entrada e gerado com o mesmo gerador deterministico usado pelo benchmark do RotorCipher e sincronizado com `sync_all` antes do cronometro."
    )?;
    writeln!(
        markdown,
        "Os tempos de cifragem e decifragem incluem a cifra/decifra e uma sincronizacao `sync_all` do respectivo arquivo de saida, para reduzir a transferencia de custo de escrita entre uma medicao e outra."
    )?;
    writeln!(
        markdown,
        "As unidades deste relatorio usam base binaria: `1 KB = 1024 bytes`, `1 MB = 1024 * 1024 bytes` e `1 GB = 1024 * 1024 * 1024 bytes`.\n"
    )?;

    writeln!(markdown, "## Execucao\n")?;
    writeln!(
        markdown,
        "- Comando recomendado: `cargo test --release --test aead_cipher_benchmark -- --ignored --nocapture`."
    )?;
    writeln!(markdown, "- Perfil exigido: `release`.")?;
    writeln!(
        markdown,
        "- Diretorio temporario de trabalho: `{}`.",
        work_dir.display()
    )?;
    writeln!(
        markdown,
        "- Timestamp Unix do relatorio em milissegundos: `{}`.",
        current_timestamp_millis()
    )?;
    writeln!(markdown, "- Sistema operacional: `{}`.", env::consts::OS)?;
    writeln!(markdown, "- Arquitetura: `{}`.", env::consts::ARCH)?;
    writeln!(
        markdown,
        "- Paralelismo disponivel informado pelo sistema: `{}` threads.",
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    )?;
    writeln!(markdown, "- Chave AES-256-GCM: `{}` bytes.", KEY_BYTES)?;
    writeln!(
        markdown,
        "- Chave AES-256-GCM em hexadecimal: `{}`.",
        hex_bytes(&secrets.aes_gcm_key)
    )?;
    writeln!(
        markdown,
        "- Prefixo de nonce AES-256-GCM em hexadecimal: `{}`.",
        hex_bytes(&secrets.aes_gcm_nonce_prefix)
    )?;
    writeln!(
        markdown,
        "- Chave ChaCha20-Poly1305: `{}` bytes.",
        KEY_BYTES
    )?;
    writeln!(
        markdown,
        "- Chave ChaCha20-Poly1305 em hexadecimal: `{}`.",
        hex_bytes(&secrets.chacha_key)
    )?;
    writeln!(
        markdown,
        "- Prefixo de nonce ChaCha20-Poly1305 em hexadecimal: `{}`.\n",
        hex_bytes(&secrets.chacha_nonce_prefix)
    )?;

    writeln!(markdown, "## Resultados\n")?;
    writeln!(
        markdown,
        "A Tabela 1 agrupa os dois algoritmos para comparacao direta. `Ciphertext` inclui uma tag de 16 bytes por bloco de ate 1 MiB. As taxas sao calculadas sobre o tamanho do plaintext, em MiB/s.\n"
    )?;
    write_results_table(&mut markdown, results)?;

    for algorithm in ALGORITHMS {
        writeln!(markdown, "\n### {}\n", algorithm.display_name)?;
        writeln!(
            markdown,
            "Tabela com os tempos de cifragem e decifragem para `{}` nos mesmos tamanhos de arquivo.\n",
            algorithm.display_name
        )?;
        write_results_table(
            &mut markdown,
            &results
                .iter()
                .filter(|result| result.algorithm == algorithm.display_name)
                .collect::<Vec<_>>(),
        )?;
    }

    fs::write(path, markdown)?;
    Ok(())
}

fn write_results_table<R>(markdown: &mut String, results: &[R]) -> Result<(), std::fmt::Error>
where
    R: AsRef<BenchResult>,
{
    writeln!(
        markdown,
        "<table border=\"1\" cellspacing=\"0\" cellpadding=\"4\" style=\"border-collapse: collapse; border: 1px solid #555; width: 100%;\">"
    )?;
    writeln!(markdown, "<thead>")?;
    writeln!(markdown, "<tr>")?;

    for (header, align) in [
        ("Algoritmo", "left"),
        ("Tamanho", "left"),
        ("Plaintext bytes", "right"),
        ("Ciphertext bytes", "right"),
        ("Decrypted bytes", "right"),
        ("Blocos", "right"),
        ("Tempo cif. (s)", "right"),
        ("Taxa cif. (MiB/s)", "right"),
        ("Tempo dec. (s)", "right"),
        ("Taxa dec. (MiB/s)", "right"),
        ("Arquivo de entrada", "left"),
        ("Arquivo cifrado", "left"),
        ("Arquivo decifrado", "left"),
    ] {
        write_table_cell(markdown, "th", header, align, true)?;
    }

    writeln!(markdown, "</tr>")?;
    writeln!(markdown, "</thead>")?;
    writeln!(markdown, "<tbody>")?;

    for result in results {
        let result = result.as_ref();
        writeln!(markdown, "<tr>")?;
        for (value, align) in [
            (result.algorithm.to_string(), "left"),
            (result.label.to_string(), "left"),
            (result.plaintext_bytes.to_string(), "right"),
            (result.ciphertext_bytes.to_string(), "right"),
            (result.decrypted_bytes.to_string(), "right"),
            (result.chunks.to_string(), "right"),
            (format!("{:.6}", result.encryption_seconds), "right"),
            (format!("{:.2}", result.encryption_mib_per_second), "right"),
            (format!("{:.6}", result.decryption_seconds), "right"),
            (format!("{:.2}", result.decryption_mib_per_second), "right"),
            (result.input_path.display().to_string(), "left"),
            (result.ciphertext_path.display().to_string(), "left"),
            (result.decrypted_path.display().to_string(), "left"),
        ] {
            write_table_cell(markdown, "td", &value, align, false)?;
        }
        writeln!(markdown, "</tr>")?;
    }

    writeln!(markdown, "</tbody>")?;
    writeln!(markdown, "</table>")?;
    Ok(())
}

impl AsRef<BenchResult> for BenchResult {
    fn as_ref(&self) -> &BenchResult {
        self
    }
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

fn ciphertext_path(input_path: &Path, algorithm: &Algorithm) -> PathBuf {
    PathBuf::from(format!(
        "{}{}",
        input_path.display(),
        algorithm.ciphertext_extension
    ))
}

fn decrypted_path(ciphertext_path: &Path) -> PathBuf {
    PathBuf::from(format!("{}.dec", ciphertext_path.display()))
}

fn benchmark_report_path(run_id: &str) -> PathBuf {
    env::var("ROTORCIPHER_AEAD_BENCH_REPORT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(DEFAULT_REPORT_DIR).join(format!("aead_cipher_benchmark_{run_id}.md"))
        })
}

fn benchmark_work_dir() -> PathBuf {
    env::var("ROTORCIPHER_AEAD_BENCH_WORK_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_WORK_DIR))
}

fn cleanup_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn sync_file(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}

fn mib_per_second(bytes: u64, elapsed: Duration) -> f64 {
    let seconds = elapsed.as_secs_f64();
    if seconds == 0.0 {
        return f64::INFINITY;
    }

    bytes as f64 / MB as f64 / seconds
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
