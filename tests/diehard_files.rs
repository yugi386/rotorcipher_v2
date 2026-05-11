use rand::{RngCore, rngs::OsRng};
use rotorcypher::RotorCipher;
use sha3::{Digest, Sha3_512};
use std::env;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_FILE_COUNT: usize = 4;
const DEFAULT_FILE_MIB: u64 = 12;
const MIB: u64 = 1024 * 1024;
const PASSWORD_BYTES: usize = 64;
const SALT_BYTES: usize = 16;
const NONCE_BYTES: usize = 16;

#[derive(Debug)]
struct DiehardSampleInfo {
    index: usize,
    binary_path: PathBuf,
    size_bytes: u64,
    password_hex: String,
    salt_hex: String,
    nonce_hex: String,
    sha3_512_hex: String,
}

#[test]
#[ignore = "expensive generator for 12 MiB Diehard binary samples"]
fn generate_diehard_binary_samples() -> Result<(), Box<dyn std::error::Error>> {
    let file_count = env_usize("ROTORCIPHER_DIEHARD_FILE_COUNT", DEFAULT_FILE_COUNT)?;
    let file_mib = env_u64("ROTORCIPHER_DIEHARD_FILE_MIB", DEFAULT_FILE_MIB)?;
    let output_base = env::var("ROTORCIPHER_DIEHARD_OUTPUT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("diehard/dhfiles"));

    if file_count == 0 {
        return Err(invalid_input("ROTORCIPHER_DIEHARD_FILE_COUNT must be > 0").into());
    }

    if file_count > 1_000_000 {
        return Err(invalid_input("ROTORCIPHER_DIEHARD_FILE_COUNT must be <= 1000000").into());
    }

    if file_mib == 0 {
        return Err(invalid_input("ROTORCIPHER_DIEHARD_FILE_MIB must be > 0").into());
    }

    let run_id = short_run_id();
    let run_dir = output_base.join(&run_id);
    fs::create_dir_all(&run_dir)?;

    let size_bytes = file_mib * MIB;
    let mut samples = Vec::with_capacity(file_count);
    let mut rng = OsRng;

    for index in 0..file_count {
        let mut password = [0u8; PASSWORD_BYTES];
        let mut salt = [0u8; SALT_BYTES];
        let mut nonce = [0u8; NONCE_BYTES];
        rng.fill_bytes(&mut password);
        rng.fill_bytes(&mut salt);
        rng.fill_bytes(&mut nonce);

        let binary_path = run_dir.join(dos_file_name(index, "BIN"));
        let sha3_512_hex =
            write_rotorcipher_keystream_file(&binary_path, size_bytes, &password, &salt, &nonce)?;

        samples.push(DiehardSampleInfo {
            index,
            binary_path,
            size_bytes,
            password_hex: hex_bytes(&password),
            salt_hex: hex_bytes(&salt),
            nonce_hex: hex_bytes(&nonce),
            sha3_512_hex,
        });
    }

    let manifest_path = run_dir.join("manifest.md");
    write_manifest(&manifest_path, file_count, file_mib, size_bytes, &samples)?;

    for sample in &samples {
        assert_eq!(
            fs::metadata(&sample.binary_path)?.len(),
            size_bytes,
            "unexpected file size for {}",
            sample.binary_path.display()
        );
    }

    println!("Generated {} Diehard sample file(s).", file_count);
    println!("Run directory: {}", run_dir.display());
    println!("Manifest: {}", manifest_path.display());

    Ok(())
}

fn write_rotorcipher_keystream_file(
    path: &Path,
    size_bytes: u64,
    password: &[u8],
    salt: &[u8],
    nonce: &[u8],
) -> Result<String, Box<dyn std::error::Error>> {
    let mut cipher = RotorCipher::new(password, salt, nonce)?;
    let file = File::create(path)?;
    let mut writer = BufWriter::with_capacity(MIB as usize, file);
    let mut hasher = Sha3_512::new();
    let mut remaining = size_bytes;

    while remaining > 0 {
        let block = cipher.keystream_block_1024();
        let take = remaining.min(block.len() as u64) as usize;
        writer.write_all(&block[..take])?;
        hasher.update(&block[..take]);
        remaining -= take as u64;
    }

    writer.flush()?;
    Ok(hex_bytes(&hasher.finalize()))
}

fn write_manifest(
    path: &Path,
    file_count: usize,
    file_mib: u64,
    size_bytes: u64,
    samples: &[DiehardSampleInfo],
) -> io::Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    writeln!(writer, "# RotorCipher - arquivos para Diehard\n")?;
    writeln!(
        writer,
        "Este manifesto registra os parametros usados para gerar cada arquivo binario do experimento. Cada arquivo contem bytes de keystream do RotorCipher, produzidos com password, salt e nonce aleatorios e diferentes.\n"
    )?;
    writeln!(writer, "## Configuracao\n")?;
    writeln!(writer, "- Quantidade de arquivos: `{file_count}`.")?;
    writeln!(
        writer,
        "- Tamanho por arquivo: `{file_mib}` MiB (`{size_bytes}` bytes)."
    )?;
    writeln!(writer, "- Password por arquivo: `{PASSWORD_BYTES}` bytes.")?;
    writeln!(writer, "- Salt por arquivo: `{SALT_BYTES}` bytes.")?;
    writeln!(writer, "- Nonce por arquivo: `{NONCE_BYTES}` bytes.")?;
    writeln!(
        writer,
        "- Nomes dos arquivos binarios e de saida: formato DOS 8.3 (`RC000000.BIN`, `RC000000.TXT`, etc.)."
    )?;
    writeln!(
        writer,
        "- Conteudo: keystream gerado a partir de um buffer logico de zeros; para reproduzir, inicialize `RotorCipher::new(password, salt, nonce)` e grave os primeiros `{size_bytes}` bytes de `keystream_block_1024()`.\n"
    )?;

    writeln!(writer, "## Como rodar o diequick\n")?;
    writeln!(
        writer,
        "Copie os arquivos `.BIN` que deseja testar para a pasta `diehard`. Em seguida, rode `wine DIEQUICK.EXE` dentro da pasta `diehard`. Quando o programa pedir o arquivo binario, informe somente o nome do arquivo, sem caminho, por exemplo `RC000000.BIN`. Quando pedir o arquivo de saida, informe tambem somente um nome no formato DOS 8.3, por exemplo `RC000000.TXT`.\n"
    )?;

    writeln!(writer, "## Amostras\n")?;
    write_samples_table(&mut writer, samples)?;

    writer.flush()
}

fn write_samples_table(writer: &mut impl Write, samples: &[DiehardSampleInfo]) -> io::Result<()> {
    let columns = [
        ("Index", TextAlign::Right),
        ("Binary file", TextAlign::Left),
        ("Size bytes", TextAlign::Right),
        ("Password hex", TextAlign::Left),
        ("Salt hex", TextAlign::Left),
        ("Nonce hex", TextAlign::Left),
        ("SHA3-512 hex", TextAlign::Left),
    ];

    writeln!(
        writer,
        "<table border=\"1\" cellspacing=\"0\" cellpadding=\"4\" style=\"border-collapse: collapse; border: 1px solid #555; width: 100%; table-layout: fixed;\">"
    )?;
    writeln!(writer, "<thead>")?;
    writeln!(writer, "<tr>")?;

    for (title, align) in columns {
        write_html_table_cell(writer, "th", title, align, true)?;
    }

    writeln!(writer, "</tr>")?;
    writeln!(writer, "</thead>")?;
    writeln!(writer, "<tbody>")?;

    for sample in samples {
        let cells = [
            sample.index.to_string(),
            sample.binary_path.display().to_string(),
            sample.size_bytes.to_string(),
            sample.password_hex.clone(),
            sample.salt_hex.clone(),
            sample.nonce_hex.clone(),
            sample.sha3_512_hex.clone(),
        ];

        writeln!(writer, "<tr>")?;

        for ((_, align), value) in columns.iter().zip(cells.iter()) {
            write_html_table_cell(writer, "td", value, *align, false)?;
        }

        writeln!(writer, "</tr>")?;
    }

    writeln!(writer, "</tbody>")?;
    writeln!(writer, "</table>")?;
    writeln!(writer)
}

#[derive(Clone, Copy)]
enum TextAlign {
    Left,
    Right,
}

impl TextAlign {
    fn css(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

fn write_html_table_cell(
    writer: &mut impl Write,
    tag: &str,
    value: &str,
    align: TextAlign,
    header: bool,
) -> io::Result<()> {
    let header_style = if header {
        " background-color: #f2f2f2; font-weight: 600; font-family: sans-serif;"
    } else {
        " font-family: monospace;"
    };

    writeln!(
        writer,
        "<{tag} style=\"border: 1px solid #555; padding: 4px 8px; vertical-align: top; text-align: {}; overflow-wrap: anywhere; word-break: break-word;{}\">{}</{tag}>",
        align.css(),
        header_style,
        escape_html(value)
    )
}

fn escape_html(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());

    for ch in value.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(ch),
        }
    }

    escaped
}

fn env_usize(name: &str, default: usize) -> io::Result<usize> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .map_err(|_| invalid_input(format!("{name} must be a positive integer"))),
        Err(_) => Ok(default),
    }
}

fn env_u64(name: &str, default: u64) -> io::Result<u64> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .map_err(|_| invalid_input(format!("{name} must be a positive integer"))),
        Err(_) => Ok(default),
    }
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn current_timestamp_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn short_run_id() -> String {
    format!("R{:07X}", current_timestamp_millis() & 0x0FFF_FFFF)
}

fn dos_file_name(index: usize, extension: &str) -> String {
    format!("RC{index:06}.{extension}")
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);

    for byte in bytes {
        use std::fmt::Write as _;
        write!(out, "{byte:02x}").unwrap();
    }

    out
}
