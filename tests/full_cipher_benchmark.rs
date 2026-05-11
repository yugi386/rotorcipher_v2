use rand::{RngCore, rngs::OsRng};
use rotorcypher::RotorCipher;
use sha3::{
    Shake256,
    digest::{ExtendableOutput, Update, XofReader},
};
use std::env;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DEFAULT_REPORT_DIR: &str = "tests/reports";
const DEFAULT_WORK_DIR: &str = "target/rotorcipher_full_cipher_benchmark";
const PASSWORD_BYTES: usize = 64;
const SALT_BYTES: usize = 16;
const NONCE_BYTES: usize = 16;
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

#[derive(Debug)]
struct BenchSecrets {
    password: [u8; PASSWORD_BYTES],
    salt: [u8; SALT_BYTES],
    nonce: [u8; NONCE_BYTES],
}

#[derive(Debug)]
struct BenchResult {
    label: &'static str,
    plaintext_bytes: u64,
    ciphertext_bytes: u64,
    decrypted_bytes: u64,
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
fn full_cipher_file_encryption_benchmark_report() -> Result<(), Box<dyn std::error::Error>> {
    ensure_release_mode()?;

    let run_id = current_timestamp_millis().to_string();
    let work_dir = benchmark_work_dir().join(&run_id);
    fs::create_dir_all(&work_dir)?;

    let report_path = benchmark_report_path(&run_id);
    let secrets = random_bench_secrets();
    let mut results = Vec::with_capacity(BENCH_SIZES.len());

    for (index, size) in BENCH_SIZES.iter().enumerate() {
        let input_path = work_dir.join(format!("plain_{index:02}.bin"));
        let input_path_string = path_to_string(&input_path)?;
        let ciphertext_path = PathBuf::from(format!("{input_path_string}.enc"));

        write_deterministic_input_file(&input_path, size.bytes, index as u64)?;

        let encryption_started = Instant::now();
        RotorCipher::cifrar_arquivo(
            &secrets.password,
            &secrets.salt,
            &secrets.nonce,
            &input_path_string,
        )?;
        sync_file(&ciphertext_path)?;
        let encryption_elapsed = encryption_started.elapsed();

        let ciphertext_path_string = path_to_string(&ciphertext_path)?;
        let decrypted_path = PathBuf::from(format!("{ciphertext_path_string}.dec"));

        let decryption_started = Instant::now();
        RotorCipher::decifrar_arquivo(
            &secrets.password,
            &secrets.salt,
            &secrets.nonce,
            &ciphertext_path_string,
        )?;
        sync_file(&decrypted_path)?;
        let decryption_elapsed = decryption_started.elapsed();

        let plaintext_bytes = fs::metadata(&input_path)?.len();
        let ciphertext_bytes = fs::metadata(&ciphertext_path)?.len();
        let decrypted_bytes = fs::metadata(&decrypted_path)?.len();

        assert_eq!(
            plaintext_bytes, size.bytes,
            "arquivo de entrada com tamanho inesperado para {}",
            size.label
        );
        assert_eq!(
            ciphertext_bytes,
            size.bytes + 64,
            "ciphertext deve conter 64 bytes de HMAC seguidos da cifra"
        );
        assert_eq!(
            decrypted_bytes, size.bytes,
            "arquivo decifrado com tamanho inesperado para {}",
            size.label
        );

        results.push(BenchResult {
            label: size.label,
            plaintext_bytes,
            ciphertext_bytes,
            decrypted_bytes,
            encryption_seconds: encryption_elapsed.as_secs_f64(),
            encryption_mib_per_second: mib_per_second(size.bytes, encryption_elapsed),
            decryption_seconds: decryption_elapsed.as_secs_f64(),
            decryption_mib_per_second: mib_per_second(size.bytes, decryption_elapsed),
            input_path: input_path.clone(),
            ciphertext_path: ciphertext_path.clone(),
            decrypted_path: decrypted_path.clone(),
        });

        cleanup_file(&input_path)?;
        cleanup_file(&ciphertext_path)?;
        cleanup_file(&decrypted_path)?;
    }

    write_benchmark_report(&report_path, &work_dir, &secrets, &results)?;
    println!("Relatório escrito em {}", report_path.display());

    Ok(())
}

fn ensure_release_mode() -> Result<(), Box<dyn std::error::Error>> {
    if cfg!(debug_assertions) {
        return Err(io::Error::other(
            "este benchmark deve ser executado em release: cargo test --release --test full_cipher_benchmark -- --ignored --nocapture",
        )
        .into());
    }

    Ok(())
}

fn random_bench_secrets() -> BenchSecrets {
    let mut rng = OsRng;
    let mut password = [0u8; PASSWORD_BYTES];
    let mut salt = [0u8; SALT_BYTES];
    let mut nonce = [0u8; NONCE_BYTES];

    rng.fill_bytes(&mut password);
    rng.fill_bytes(&mut salt);
    rng.fill_bytes(&mut nonce);

    BenchSecrets {
        password,
        salt,
        nonce,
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

    writeln!(markdown, "# RotorCipher - Benchmark da cifra completa\n")?;
    writeln!(markdown, "## Método\n")?;
    writeln!(
        markdown,
        "Este benchmark mede a cifra completa de arquivos usando `RotorCipher::cifrar_arquivo`, incluindo inicialização da cifra, reserva da chave de HMAC, leitura do plaintext, XOR com o keystream, cálculo de HMAC-SHA3-512 sobre metadados autenticados e ciphertext, e gravação do arquivo `.enc` com tag de 64 bytes."
    )?;
    writeln!(
        markdown,
        "O tempo de geração do arquivo de entrada não entra na medição. O arquivo de entrada é gerado com o mesmo gerador determinístico usado pelo benchmark de ChaCha20-Poly1305/AES-256-GCM e sincronizado com `sync_all` antes do cronômetro."
    )?;
    writeln!(
        markdown,
        "Os tempos de cifragem e decifragem incluem a chamada de cifra/decifra e uma sincronização `sync_all` do respectivo arquivo de saída, para reduzir a transferência de custo de escrita entre uma medição e outra."
    )?;
    writeln!(
        markdown,
        "As unidades deste relatório usam base binária: `1 KB = 1024 bytes`, `1 MB = 1024 * 1024 bytes` e `1 GB = 1024 * 1024 * 1024 bytes`.\n"
    )?;

    writeln!(markdown, "## Execução\n")?;
    writeln!(
        markdown,
        "- Comando recomendado: `cargo test --release --test full_cipher_benchmark -- --ignored --nocapture`."
    )?;
    writeln!(markdown, "- Perfil exigido: `release`.")?;
    writeln!(
        markdown,
        "- Diretório temporário de trabalho: `{}`.",
        work_dir.display()
    )?;
    writeln!(
        markdown,
        "- Timestamp Unix do relatório em milissegundos: `{}`.",
        current_timestamp_millis()
    )?;
    writeln!(markdown, "- Sistema operacional: `{}`.", env::consts::OS)?;
    writeln!(markdown, "- Arquitetura: `{}`.", env::consts::ARCH)?;
    writeln!(
        markdown,
        "- Paralelismo disponível informado pelo sistema: `{}` threads.",
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    )?;
    writeln!(
        markdown,
        "- Password aleatória usada no benchmark: `{}` bytes.",
        secrets.password.len()
    )?;
    writeln!(
        markdown,
        "- Password em hexadecimal: `{}`.",
        hex_bytes(&secrets.password)
    )?;
    writeln!(
        markdown,
        "- Salt aleatório usado no benchmark: `{}` bytes.",
        secrets.salt.len()
    )?;
    writeln!(
        markdown,
        "- Salt em hexadecimal: `{}`.",
        hex_bytes(&secrets.salt)
    )?;
    writeln!(
        markdown,
        "- Nonce aleatório usado no benchmark: `{}` bytes.",
        secrets.nonce.len()
    )?;
    writeln!(
        markdown,
        "- Nonce em hexadecimal: `{}`.\n",
        hex_bytes(&secrets.nonce)
    )?;

    writeln!(markdown, "## Resultados\n")?;
    writeln!(
        markdown,
        "A Tabela 1 mostra o desempenho de cifragem e decifragem por tamanho de arquivo. `Plaintext` é o tamanho original do arquivo. `Ciphertext` inclui os 64 bytes iniciais da tag HMAC. `Decrypted` é o arquivo recuperado por `RotorCipher::decifrar_arquivo`. Os tempos medem separadamente `RotorCipher::cifrar_arquivo` e `RotorCipher::decifrar_arquivo`. As taxas são calculadas sobre o tamanho do plaintext, em MiB/s."
    )?;
    writeln!(
        markdown,
        "As colunas de caminho registram os nomes dos arquivos temporários usados durante a medição; por padrão, eles são removidos ao fim de cada linha do benchmark.\n"
    )?;
    write_results_table(&mut markdown, results)?;

    fs::write(path, markdown)?;
    Ok(())
}

fn write_results_table(
    markdown: &mut String,
    results: &[BenchResult],
) -> Result<(), std::fmt::Error> {
    writeln!(
        markdown,
        "<table border=\"1\" cellspacing=\"0\" cellpadding=\"4\" style=\"border-collapse: collapse; border: 1px solid #555; width: 100%;\">"
    )?;
    writeln!(markdown, "<thead>")?;
    writeln!(markdown, "<tr>")?;

    for (header, align) in [
        ("Tamanho", "left"),
        ("Plaintext bytes", "right"),
        ("Ciphertext bytes", "right"),
        ("Decrypted bytes", "right"),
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
        writeln!(markdown, "<tr>")?;
        for (value, align) in [
            (result.label.to_string(), "left"),
            (result.plaintext_bytes.to_string(), "right"),
            (result.ciphertext_bytes.to_string(), "right"),
            (result.decrypted_bytes.to_string(), "right"),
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

fn benchmark_report_path(run_id: &str) -> PathBuf {
    env::var("ROTORCIPHER_FULL_BENCH_REPORT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(DEFAULT_REPORT_DIR).join(format!("full_cipher_benchmark_{run_id}.md"))
        })
}

fn benchmark_work_dir() -> PathBuf {
    env::var("ROTORCIPHER_FULL_BENCH_WORK_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_WORK_DIR))
}

fn path_to_string(path: &Path) -> io::Result<String> {
    path.to_str()
        .map(ToOwned::to_owned)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path is not valid UTF-8"))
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
