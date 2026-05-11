use rand::{RngCore, rngs::OsRng};
use rotorcypher::RotorCipher;
use sha3::{Digest, Sha3_512};
use std::env;
use std::fs::File;
use std::io::{self, BufWriter, ErrorKind, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_PASSWORD_BYTES: usize = 64;
const DEFAULT_SALT_BYTES: usize = 16;
const DEFAULT_NONCE_BYTES: usize = 16;
const BUFFER_BYTES: usize = 1024 * 1024;

#[derive(Debug)]
struct Config {
    password: Vec<u8>,
    salt: Vec<u8>,
    nonce: Vec<u8>,
    bytes_limit: Option<u64>,
    meta_path: Option<PathBuf>,
    quiet: bool,
    show_params: bool,
}

fn main() {
    if let Err(error) = run() {
        if error.kind() != ErrorKind::BrokenPipe {
            eprintln!("rotorcipher_testu01: {error}");
            std::process::exit(1);
        }
    }
}

fn run() -> io::Result<()> {
    let config = parse_args()?;

    write_metadata(&config)?;

    let mut cipher = RotorCipher::new(&config.password, &config.salt, &config.nonce)
        .map_err(io::Error::other)?;
    let stdout = io::stdout();
    let mut writer = BufWriter::with_capacity(BUFFER_BYTES, stdout.lock());
    let mut buffer = vec![0u8; BUFFER_BYTES];
    let mut emitted = 0u64;

    loop {
        let bytes_to_write = match config.bytes_limit {
            Some(limit) if emitted >= limit => break,
            Some(limit) => (limit - emitted).min(BUFFER_BYTES as u64) as usize,
            None => BUFFER_BYTES,
        };

        fill_keystream_buffer(&mut cipher, &mut buffer[..bytes_to_write]);
        writer.write_all(&buffer[..bytes_to_write])?;
        emitted += bytes_to_write as u64;
    }

    writer.flush()
}

fn parse_args() -> io::Result<Config> {
    let mut args = env::args().skip(1);
    let mut password = None;
    let mut salt = None;
    let mut nonce = None;
    let mut bytes_limit = None;
    let mut meta_path = None;
    let mut quiet = false;
    let mut show_params = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--password-hex" => password = Some(parse_hex_arg("--password-hex", args.next())?),
            "--salt-hex" => salt = Some(parse_hex_arg("--salt-hex", args.next())?),
            "--nonce-hex" => nonce = Some(parse_hex_arg("--nonce-hex", args.next())?),
            "--bytes" => {
                let value = args
                    .next()
                    .ok_or_else(|| invalid_input("--bytes requires a value"))?;
                bytes_limit = Some(
                    value
                        .parse::<u64>()
                        .map_err(|_| invalid_input("--bytes must be a positive integer"))?,
                );
            }
            "--meta" => {
                let value = args
                    .next()
                    .ok_or_else(|| invalid_input("--meta requires a path"))?;
                meta_path = Some(PathBuf::from(value));
            }
            "--show-params" => show_params = true,
            "--quiet" => quiet = true,
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            _ => {
                return Err(invalid_input(format!("unknown argument: {arg}")));
            }
        }
    }

    if matches!(bytes_limit, Some(0)) {
        return Err(invalid_input("--bytes must be > 0"));
    }

    let mut rng = OsRng;

    Ok(Config {
        password: password.unwrap_or_else(|| random_bytes(&mut rng, DEFAULT_PASSWORD_BYTES)),
        salt: salt.unwrap_or_else(|| random_bytes(&mut rng, DEFAULT_SALT_BYTES)),
        nonce: nonce.unwrap_or_else(|| random_bytes(&mut rng, DEFAULT_NONCE_BYTES)),
        bytes_limit,
        meta_path,
        quiet,
        show_params,
    })
}

fn fill_keystream_buffer(cipher: &mut RotorCipher, out: &mut [u8]) {
    let mut offset = 0usize;

    while offset < out.len() {
        let block = cipher.keystream_block_1024();
        let take = (out.len() - offset).min(block.len());
        out[offset..offset + take].copy_from_slice(&block[..take]);
        offset += take;
    }
}

fn write_metadata(config: &Config) -> io::Result<()> {
    let metadata = metadata_markdown(config);

    if let Some(path) = &config.meta_path {
        let mut file = File::create(path)?;
        file.write_all(metadata.as_bytes())?;
        file.flush()?;
    }

    if config.show_params {
        eprintln!("{}", parameters_summary(config));
    } else if !config.quiet {
        eprintln!("{metadata}");
    }

    Ok(())
}

fn parameters_summary(config: &Config) -> String {
    let mut hasher = Sha3_512::new();
    hasher.update(&config.password);
    hasher.update(&config.salt);
    hasher.update(&config.nonce);

    format!(
        "\
RotorCipher TestU01 parameters:
  password_hex = {}
  nonce_hex    = {}
  salt_hex     = {}
  param_sha3_512 = {}
",
        hex_bytes(&config.password),
        hex_bytes(&config.nonce),
        hex_bytes(&config.salt),
        hex_bytes(&hasher.finalize()),
    )
}

fn metadata_markdown(config: &Config) -> String {
    let mut hasher = Sha3_512::new();
    hasher.update(&config.password);
    hasher.update(&config.salt);
    hasher.update(&config.nonce);
    let parameter_digest = hex_bytes(&hasher.finalize());

    format!(
        "\
# RotorCipher TestU01 stream metadata

- Timestamp unix ms: `{}`
- Password hex: `{}`
- Salt hex: `{}`
- Nonce hex: `{}`
- Output mode: `{}`
- Parameter SHA3-512: `{}`

Run example:

```bash
cargo run --release --bin rotorcipher_testu01 -- --password-hex {} --salt-hex {} --nonce-hex {} --show-params --quiet | ./tools/testu01_stdin crush
```
",
        current_timestamp_millis(),
        hex_bytes(&config.password),
        hex_bytes(&config.salt),
        hex_bytes(&config.nonce),
        match config.bytes_limit {
            Some(limit) => format!("{limit} bytes"),
            None => "infinite stream".to_string(),
        },
        parameter_digest,
        hex_bytes(&config.password),
        hex_bytes(&config.salt),
        hex_bytes(&config.nonce),
    )
}

fn print_help() {
    println!(
        "\
Usage:
  rotorcipher_testu01 [options] > stream.bin
  rotorcipher_testu01 --quiet | ./tools/testu01_stdin crush

Options:
  --password-hex HEX  Password bytes in hexadecimal. Default: random 64 bytes.
  --salt-hex HEX      Salt bytes in hexadecimal. Default: random 16 bytes.
  --nonce-hex HEX     Nonce bytes in hexadecimal. Default: random 16 bytes.
  --bytes N           Emit exactly N bytes, then exit. Default: infinite stream.
  --meta PATH         Write reproducibility metadata to PATH.
  --show-params       Print password, nonce and salt to stderr.
  --quiet             Do not print metadata to stderr.
  -h, --help          Show this help.

Important:
  stdout is raw binary data. Metadata and parameters are written only to stderr or --meta.
"
    );
}

fn parse_hex_arg(name: &str, value: Option<String>) -> io::Result<Vec<u8>> {
    let value = value.ok_or_else(|| invalid_input(format!("{name} requires a value")))?;
    parse_hex(&value).map_err(|message| invalid_input(format!("{name}: {message}")))
}

fn parse_hex(value: &str) -> Result<Vec<u8>, String> {
    let normalized: String = value
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect();

    if normalized.is_empty() {
        return Err("hex value must not be empty".to_string());
    }

    if normalized.len() % 2 != 0 {
        return Err("hex value must have an even number of digits".to_string());
    }

    let mut bytes = Vec::with_capacity(normalized.len() / 2);
    let mut chars = normalized.chars();

    while let (Some(high), Some(low)) = (chars.next(), chars.next()) {
        let high = high
            .to_digit(16)
            .ok_or_else(|| format!("invalid hex digit: {high}"))?;
        let low = low
            .to_digit(16)
            .ok_or_else(|| format!("invalid hex digit: {low}"))?;
        bytes.push(((high << 4) | low) as u8);
    }

    Ok(bytes)
}

fn random_bytes(rng: &mut OsRng, len: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; len];
    rng.fill_bytes(&mut bytes);
    bytes
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, message.into())
}

fn current_timestamp_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);

    for byte in bytes {
        use std::fmt::Write as _;
        write!(out, "{byte:02x}").unwrap();
    }

    out
}
