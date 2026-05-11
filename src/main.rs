use argon2::{Algorithm, Argon2, Params, Version};
use hmac::{Hmac, Mac};
use rand::RngCore;
use sha3::{
    Sha3_512, Shake256,
    digest::{ExtendableOutput, Update},
};
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::time::Instant;
use zeroize::Zeroize;

const OUT_SIZE: usize = 1040;
const R5_SIZE: usize = 32;
const KS_BLOCK: usize = 1024;

// HMAC-SHA3-512
type HmacSha3_512 = Hmac<Sha3_512>;
const FILE_MAC_DOMAIN: &[u8] = b"ROTORCIPHER-FILE-ETM-V1";

/* =========================================================
 * Erros
 * ========================================================= */

#[derive(Debug)]
pub enum RotorError {
    Argon2Params,
    Argon2Hash,
    PrimeListTooSmall,
    InvalidRotorSizes,
}

impl fmt::Display for RotorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RotorError::Argon2Params => write!(f, "Parâmetros inválidos do Argon2"),
            RotorError::Argon2Hash => write!(f, "Falha ao derivar chave com Argon2"),
            RotorError::PrimeListTooSmall => write!(f, "Lista de primos insuficiente"),
            RotorError::InvalidRotorSizes => write!(f, "Tamanhos de rotores inválidos"),
        }
    }
}
impl std::error::Error for RotorError {}

#[derive(Debug)]
pub enum FileCryptoError {
    Rotor(RotorError),
    Io(io::Error),
    IntegrityMismatch,
    InvalidCiphertextFormat,
}

impl fmt::Display for FileCryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileCryptoError::Rotor(e) => write!(f, "Erro na cifra de rotores: {}", e),
            FileCryptoError::Io(e) => write!(f, "Erro de I/O: {}", e),
            FileCryptoError::IntegrityMismatch => write!(f, "Falha de integridade (HMAC inválido)"),
            FileCryptoError::InvalidCiphertextFormat => write!(f, "Formato de ciphertext inválido"),
        }
    }
}

impl std::error::Error for FileCryptoError {}

impl From<RotorError> for FileCryptoError {
    fn from(e: RotorError) -> Self {
        FileCryptoError::Rotor(e)
    }
}
impl From<io::Error> for FileCryptoError {
    fn from(e: io::Error) -> Self {
        FileCryptoError::Io(e)
    }
}

/* =========================================================
 * Utilidades
 * ========================================================= */

/// Comparação em tempo constante (evita timing leak de MAC).
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for i in 0..a.len() {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

fn update_file_mac_domain(mac: &mut HmacSha3_512, salt: &[u8], nonce: &[u8], plaintext_len: u64) {
    Mac::update(mac, FILE_MAC_DOMAIN);
    Mac::update(mac, &(salt.len() as u64).to_be_bytes());
    Mac::update(mac, salt);
    Mac::update(mac, &(nonce.len() as u64).to_be_bytes());
    Mac::update(mac, nonce);
    Mac::update(mac, &plaintext_len.to_be_bytes());
}

#[inline]
fn mul_mod_65537(a: u16, b: u16) -> u16 {
    // IDEA-style: 0 representa 65536
    let aa: u64 = if a == 0 { 65536 } else { a as u64 };
    let bb: u64 = if b == 0 { 65536 } else { b as u64 };
    let mut m = (aa * bb) % 65537;
    if m == 65536 {
        m = 0;
    }
    m as u16
}

#[inline]
fn mix_rotor_bytes(r1: u8, r2: u8, r3: u8, r4: u8) -> u8 {
    let product = (mul_mod_65537(r1 as u16, r2 as u16) & 0x00FF) as u8;
    (product ^ r3).wrapping_add(r4.rotate_left(1))
}

/// Disambiguation helper para leitura do XOF (evita conflito com std::io::Read).
#[inline]
fn xof_read_exact<R: sha3::digest::XofReader>(reader: &mut R, out: &mut [u8]) {
    sha3::digest::XofReader::read(reader, out);
}

/* =========================================================
 * Primos + difusão
 * ========================================================= */

/// Gera lista de primos em [min..=max] (u16), retornando os primeiros `limit`.
fn primes_in_range_u16(min: u16, max: u16, limit: usize) -> Vec<u16> {
    let max_usize = max as usize;
    let mut is_prime = vec![true; max_usize + 1];

    is_prime[0] = false;

    if max_usize >= 1 {
        is_prime[1] = false;
    }

    let mut p = 2usize;
    while p * p <= max_usize {
        if is_prime[p] {
            let mut m = p * p;
            while m <= max_usize {
                is_prime[m] = false;
                m += p;
            }
        }
        p += 1;
    }

    let mut primes = Vec::new();
    for n in (min as usize)..=max_usize {
        if is_prime[n] {
            primes.push(n as u16);
            if primes.len() == limit {
                break;
            }
        }
    }
    primes
}

/// Leitor MSB-first de bits.
struct BitReader<'a> {
    bytes: &'a [u8],
    bitpos: usize, // 0..bytes.len()*8
}
impl<'a> BitReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, bitpos: 0 }
    }
    fn read_bits(&mut self, n: usize) -> u16 {
        let mut v: u16 = 0;
        for _ in 0..n {
            let byte_index = self.bitpos / 8;
            let bit_index = 7 - (self.bitpos % 8);
            let bit = (self.bytes[byte_index] >> bit_index) & 1;
            v = (v << 1) | (bit as u16);
            self.bitpos += 1;
        }
        v
    }
}

/// Permuta a lista de primos usando 640 chaves de 11 bits (extraídas de 880 bytes = 7040 bits).
fn rotor_order_from_diffusion(diff880: &[u8], primes: &[u16]) -> Vec<u16> {
    debug_assert_eq!(diff880.len(), 880);
    debug_assert_eq!(primes.len(), 640);

    let mut br = BitReader::new(diff880);
    let mut pairs: Vec<(u16, u16)> = primes
        .iter()
        .map(|&p| {
            let key = br.read_bits(11); // 0..2047
            (p, key)
        })
        .collect();

    // Desempate determinístico
    pairs.sort_unstable_by(|(pa, ka), (pb, kb)| ka.cmp(kb).then(pa.cmp(pb)));
    pairs.into_iter().map(|(p, _)| p).collect()
}

/// Extrai 5 tamanhos (17..32) a partir de 3 bytes (6 nibbles).
fn rotor_sizes_from_diffusion(diff3: &[u8]) -> Result<[usize; 5], RotorError> {
    if diff3.len() != 3 {
        return Err(RotorError::InvalidRotorSizes);
    }
    let n0 = (diff3[0] >> 4) & 0x0F;
    let n1 = diff3[0] & 0x0F;
    let n2 = (diff3[1] >> 4) & 0x0F;
    let n3 = diff3[1] & 0x0F;
    let n4 = (diff3[2] >> 4) & 0x0F;

    Ok([
        17 + n0 as usize,
        17 + n1 as usize,
        17 + n2 as usize,
        17 + n3 as usize,
        17 + n4 as usize,
    ])
}

/* =========================================================
 * Estruturas de Rotor
 * ========================================================= */

#[derive(Clone, Debug)]
struct RotorVecMeta {
    offset: usize,
    len: usize,
    cursor: usize,
}

#[derive(Clone, Debug)]
struct Rotor {
    data: Vec<u8>,
    vecs: Vec<RotorVecMeta>,
}

impl Rotor {
    /// Gera `out.len()` bytes: XOR de todos os vetores, avançando todos os cursores.
    fn generate(&mut self, out: &mut [u8]) {
        out.fill(0);

        for v in &mut self.vecs {
            let mut produced = 0usize;

            while produced < out.len() {
                let remaining = out.len() - produced;
                let cursor = v.cursor;
                let avail = v.len - cursor;
                let take = avail.min(remaining);

                let src = &self.data[v.offset + cursor..v.offset + cursor + take];
                xor_inplace(&mut out[produced..produced + take], src);

                produced += take;
                v.cursor = (v.cursor + take) % v.len;
            }
        }
    }
}

/* =========================================================
 * KDF e construção dos rotores
 * ========================================================= */

/// Gera seed 512 bits via Argon2id (parâmetros fixos e explícitos).
fn kdf_argon2id_512(password: &[u8], salt: &[u8]) -> Result<[u8; 64], RotorError> {
    let params = Params::new(
        65_536, // 64 MiB em KiB
        3,      // t_cost
        1,      // p_cost
        Some(64),
    )
    .map_err(|_| RotorError::Argon2Params)?;

    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut out = [0u8; 64];
    argon2
        .hash_password_into(password, salt, &mut out)
        .map_err(|_| RotorError::Argon2Hash)?;
    Ok(out)
}

/// Constrói os 5 rotores a partir de seed+nonce usando SHAKE256 (determinístico).
fn build_rotors_from_seed(seed512: &[u8; 64], nonce: &[u8]) -> Result<[Rotor; 5], RotorError> {
    let primes = primes_in_range_u16(300, 10_000, 640);
    if primes.len() < 640 {
        return Err(RotorError::PrimeListTooSmall);
    }

    let mut shake = Shake256::default();
    shake.update(b"ROTORCIPHER-V2");
    shake.update(seed512);
    shake.update(nonce);

    let mut reader = shake.finalize_xof();

    // 880 bytes → ordem; 3 bytes → tamanhos
    let mut cfg = [0u8; 883];
    xof_read_exact(&mut reader, &mut cfg);

    let rotor_order = rotor_order_from_diffusion(&cfg[0..880], &primes);
    let rotor_sizes = rotor_sizes_from_diffusion(&cfg[880..883])?;

    let mut order_it = rotor_order.into_iter();

    let mut rotors: Vec<Rotor> = Vec::with_capacity(5);
    for r in 0..5 {
        let nvec = rotor_sizes[r];
        let mut metas = Vec::with_capacity(nvec);

        // Comprimentos e tamanho total
        let mut lens: Vec<usize> = Vec::with_capacity(nvec);
        let mut total_len = 0usize;
        for _ in 0..nvec {
            let p = order_it.next().ok_or(RotorError::PrimeListTooSmall)? as usize;
            lens.push(p);
            total_len += p;
        }

        let mut data = vec![0u8; total_len];
        let mut offset = 0usize;

        for &len in &lens {
            // Preenche bytes do vetor (XOF)
            xof_read_exact(&mut reader, &mut data[offset..offset + len]);

            // Cursor inicial pseudo-aleatório (2 bytes, XOF)
            let mut cbytes = [0u8; 2];
            xof_read_exact(&mut reader, &mut cbytes);
            let c = u16::from_be_bytes(cbytes) as usize;
            let cursor = c % len;

            metas.push(RotorVecMeta {
                offset,
                len,
                cursor,
            });

            offset += len;
        }

        rotors.push(Rotor { data, vecs: metas });
    }

    // Vec -> array sem unwrap (evita bound Debug)
    let arr: [Rotor; 5] = rotors
        .try_into()
        .map_err(|_| RotorError::PrimeListTooSmall)?;

    Ok(arr)
}

/* =========================================================
 * RotorCipher + Keystream streaming
 * ========================================================= */

pub struct RotorCipher {
    rotors: [Rotor; 5],
    block_counter: u64,
}

impl RotorCipher {
    pub fn new(password: &[u8], salt: &[u8], nonce: &[u8]) -> Result<Self, RotorError> {
        let mut seed = kdf_argon2id_512(password, salt)?;
        let rotors = build_rotors_from_seed(&seed, nonce)?;
        seed.zeroize();
        Ok(Self {
            rotors,
            block_counter: 0,
        })
    }

    /// Gera 1024 bytes de keystream usando SHAKE256 (XOF).
    pub fn keystream_block_1024(&mut self) -> [u8; KS_BLOCK] {
        let mut r1 = [0u8; OUT_SIZE];
        let mut r2 = [0u8; OUT_SIZE];
        let mut r3 = [0u8; OUT_SIZE];
        let mut r4 = [0u8; OUT_SIZE];
        let mut r5 = [0u8; R5_SIZE];

        self.rotors[0].generate(&mut r1);
        self.rotors[1].generate(&mut r2);
        self.rotors[2].generate(&mut r3);
        self.rotors[3].generate(&mut r4);
        self.rotors[4].generate(&mut r5);

        let mut out = [0u8; OUT_SIZE];
        for i in 0..OUT_SIZE {
            out[i] = mix_rotor_bytes(r1[i], r2[i], r3[i], r4[i]);
        }

        // Rotor 5 → saltos → T[64]
        let mut steps = [0u8; 64];
        for (i, b) in r5.iter().enumerate() {
            steps[2 * i] = (b >> 4) & 0x0F;
            steps[2 * i + 1] = b & 0x0F;
        }

        let mut t = [0u8; 64];
        let mut pos = (steps[0] as usize) % OUT_SIZE;
        t[0] = out[pos];
        for k in 1..64 {
            pos = (pos + steps[k] as usize) % OUT_SIZE;
            t[k] = out[pos];
        }

        // SHAKE256(T || contador) → 1024 bytes
        let mut shake = Shake256::default();
        shake.update(&t);
        shake.update(&self.block_counter.to_be_bytes());

        let mut reader = shake.finalize_xof();
        let mut keystream = [0u8; KS_BLOCK];
        xof_read_exact(&mut reader, &mut keystream);

        self.block_counter = self.block_counter.wrapping_add(1);
        keystream
    }

    /// Gera um arquivo pseudoaleatório de tamanho arbitrário.
    pub fn gerar_arquivo_prng(&mut self, filename: &str, size_bytes: u64) -> io::Result<()> {
        let start = Instant::now();

        let file = File::create(filename)?;
        let mut writer = BufWriter::with_capacity(1024 * 1024, file);

        let mut remaining = size_bytes;
        let mut total_written: u64 = 0;

        while remaining > 0 {
            let block = self.keystream_block_1024();
            let take = remaining.min(KS_BLOCK as u64) as usize;
            writer.write_all(&block[..take])?;
            remaining -= take as u64;
            total_written += take as u64;
        }

        writer.flush()?;

        let elapsed = start.elapsed();
        let seconds = elapsed.as_secs_f64();
        let mb = total_written as f64 / (1024.0 * 1024.0);
        let speed = if seconds > 0.0 { mb / seconds } else { 0.0 };

        println!("Generated file: {}", filename);
        println!("Size: {:.2} MB", mb);
        println!("Total time: {:.3} s", seconds);
        println!("Generation rate: {:.2} MB/s", speed);

        Ok(())
    }

    /// XOR do keystream no buffer inteiro (cifra/decifra).
    /// Implementado corretamente usando 100% do keystream (sem truncar para 64 bytes).
    pub fn apply_keystream_in_place(&mut self, data: &mut [u8]) {
        let mut ks = Keystream1024::new(self);
        ks.xor_in_place(self, data);
    }

    /// Cifra um arquivo para "<arquivo>.enc" com:
    /// - primeiros 64 bytes do arquivo cifrado: TAG = HMAC-SHA3-512(metadados || ciphertext)
    /// - ciphertext: XOR keystream
    /// A chave do HMAC é derivada dos primeiros 64 bytes do keystream (reservados).
    pub fn cifrar_arquivo(
        password: &[u8],
        salt: &[u8],
        nonce: &[u8],
        input_filename: &str,
    ) -> Result<(), FileCryptoError> {
        let output_filename = format!("{input_filename}.enc");

        let mut cipher = RotorCipher::new(password, salt, nonce)?;
        let mut ks = Keystream1024::new(&mut cipher);

        // Reserva 64 bytes do keystream para MAC key (não usa para cifra)
        let mut mac_key = [0u8; 64];
        ks.take(&mut cipher, &mut mac_key);

        let mut mac = HmacSha3_512::new_from_slice(&mac_key).expect("HMAC accepts any key size");
        mac_key.zeroize();

        let in_file = File::open(input_filename)?;
        let plaintext_len = in_file.metadata()?.len();
        let mut reader = BufReader::with_capacity(1024 * 1024, in_file);
        update_file_mac_domain(&mut mac, salt, nonce, plaintext_len);

        // Abrimos File base para seek no início depois
        let mut out_file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&output_filename)?;

        // placeholder 64 bytes
        out_file.write_all(&[0u8; 64])?;

        // writer via clone
        let out_clone = out_file.try_clone()?;
        let mut writer = BufWriter::with_capacity(1024 * 1024, out_clone);

        let mut buf = vec![0u8; 1024 * 1024];
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }

            // cifra in-place (sem alocação)
            ks.xor_in_place(&mut cipher, &mut buf[..n]);

            // Encrypt-then-MAC: autentica o ciphertext, não o plaintext.
            Mac::update(&mut mac, &buf[..n]);
            writer.write_all(&buf[..n])?;
        }

        writer.flush()?;
        drop(writer);

        let tag = mac.finalize().into_bytes();
        out_file.seek(SeekFrom::Start(0))?;
        out_file.write_all(&tag)?;
        out_file.flush()?;

        Ok(())
    }

    /// Decifra um arquivo cifrado no formato:
    /// [64 bytes TAG][ciphertext...]
    /// e grava "<arquivo>.dec".
    pub fn decifrar_arquivo(
        password: &[u8],
        salt: &[u8],
        nonce: &[u8],
        input_cipher_filename: &str,
    ) -> Result<(), FileCryptoError> {
        let output_filename = format!("{input_cipher_filename}.dec");

        let in_file = File::open(input_cipher_filename)?;
        let file_len = in_file.metadata()?.len();
        let ciphertext_len = file_len
            .checked_sub(64)
            .ok_or(FileCryptoError::InvalidCiphertextFormat)?;
        let mut reader = BufReader::with_capacity(1024 * 1024, in_file);

        let mut expected_tag = [0u8; 64];
        reader
            .read_exact(&mut expected_tag)
            .map_err(|_| FileCryptoError::InvalidCiphertextFormat)?;

        let mut cipher = RotorCipher::new(password, salt, nonce)?;
        let mut ks = Keystream1024::new(&mut cipher);

        // Reserva 64 bytes do keystream para MAC key
        let mut mac_key = [0u8; 64];
        ks.take(&mut cipher, &mut mac_key);

        let mut mac = HmacSha3_512::new_from_slice(&mac_key).expect("HMAC accepts any key size");
        mac_key.zeroize();
        update_file_mac_domain(&mut mac, salt, nonce, ciphertext_len);

        let mut buf = vec![0u8; 1024 * 1024];
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }

            Mac::update(&mut mac, &buf[..n]);
        }

        let got_tag = mac.finalize().into_bytes();
        if !ct_eq(&expected_tag, &got_tag) {
            return Err(FileCryptoError::IntegrityMismatch);
        }

        let mut in_file = reader.into_inner();
        in_file.seek(SeekFrom::Start(64))?;
        let mut reader = BufReader::with_capacity(1024 * 1024, in_file);

        let out_file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&output_filename)?;
        let mut writer = BufWriter::with_capacity(1024 * 1024, out_file);

        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }

            // decifra in-place
            ks.xor_in_place(&mut cipher, &mut buf[..n]);

            writer.write_all(&buf[..n])?;
        }

        writer.flush()?;

        Ok(())
    }
}

/// Leitor de keystream em blocos de 1024 bytes (sem alocações no XOR).
struct Keystream1024 {
    buf: [u8; KS_BLOCK],
    pos: usize,
}

impl Keystream1024 {
    fn new(cipher: &mut RotorCipher) -> Self {
        let buf = cipher.keystream_block_1024();
        Self { buf, pos: 0 }
    }

    /// Extrai bytes do keystream para `out` (sem alocação).
    fn take(&mut self, cipher: &mut RotorCipher, out: &mut [u8]) {
        let mut written = 0usize;
        while written < out.len() {
            if self.pos == KS_BLOCK {
                self.buf = cipher.keystream_block_1024();
                self.pos = 0;
            }
            let avail = KS_BLOCK - self.pos;
            let need = out.len() - written;
            let take = avail.min(need);

            out[written..written + take].copy_from_slice(&self.buf[self.pos..self.pos + take]);

            self.pos += take;
            written += take;
        }
    }

    /// XOR in-place usando SIMD XOR (via `xor_inplace`) sem buffer temporário.
    fn xor_in_place(&mut self, cipher: &mut RotorCipher, data: &mut [u8]) {
        let mut offset = 0usize;
        while offset < data.len() {
            if self.pos == KS_BLOCK {
                self.buf = cipher.keystream_block_1024();
                self.pos = 0;
            }

            let avail = KS_BLOCK - self.pos;
            let need = data.len() - offset;
            let take = avail.min(need);

            xor_inplace(
                &mut data[offset..offset + take],
                &self.buf[self.pos..self.pos + take],
            );

            self.pos += take;
            offset += take;
        }
    }
}

/* =========================================================
 * Salt/nonce aleatórios
 * ========================================================= */

pub fn random_salt_nonce() -> ([u8; 16], [u8; 16]) {
    let mut salt = [0u8; 16];
    let mut nonce = [0u8; 16];
    let mut rng = rand::thread_rng();
    rng.fill_bytes(&mut salt);
    rng.fill_bytes(&mut nonce);
    (salt, nonce)
}

/* =========================================================
 * SIMD XOR
 * ========================================================= */

fn xor_inplace(dst: &mut [u8], src: &[u8]) {
    assert_eq!(dst.len(), src.len());

    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            unsafe { xor_inplace_avx2(dst, src) };
            return;
        }
        if std::is_x86_feature_detected!("sse2") {
            unsafe { xor_inplace_sse2(dst, src) };
            return;
        }
    }

    for (d, s) in dst.iter_mut().zip(src.iter()) {
        *d ^= *s;
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn xor_inplace_sse2(dst: &mut [u8], src: &[u8]) {
    use std::arch::x86_64::*;
    let mut i = 0usize;
    let n = dst.len();

    while i + 16 <= n {
        let a = unsafe { _mm_loadu_si128(dst.as_ptr().add(i) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(src.as_ptr().add(i) as *const __m128i) };
        let x = _mm_xor_si128(a, b);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(i) as *mut __m128i, x) };
        i += 16;
    }

    while i < n {
        dst[i] ^= src[i];
        i += 1;
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn xor_inplace_avx2(dst: &mut [u8], src: &[u8]) {
    use std::arch::x86_64::*;
    let mut i = 0usize;
    let n = dst.len();

    while i + 32 <= n {
        let a = unsafe { _mm256_loadu_si256(dst.as_ptr().add(i) as *const __m256i) };
        let b = unsafe { _mm256_loadu_si256(src.as_ptr().add(i) as *const __m256i) };
        let x = _mm256_xor_si256(a, b);
        unsafe { _mm256_storeu_si256(dst.as_mut_ptr().add(i) as *mut __m256i, x) };
        i += 32;
    }

    while i < n {
        dst[i] ^= src[i];
        i += 1;
    }
}

/* =========================================================
 * Exemplo
 * ========================================================= */

fn main() -> Result<(), RotorError> {
    let password = b"senha forte aqui";
    let (salt, nonce) = random_salt_nonce();

    let mut cipher = RotorCipher::new(password, &salt, &nonce)?;

    let mut msg = b"Exemplo de texto a cifrar com RotorCipher".to_vec();
    let original = msg.clone();

    cipher.apply_keystream_in_place(&mut msg); // encrypt

    // Para decifrar: reinicializa com mesmos salt/nonce/password
    let mut cipher2 = RotorCipher::new(password, &salt, &nonce)?;
    cipher2.apply_keystream_in_place(&mut msg); // decrypt

    assert_eq!(msg, original);
    Ok(())
}

/* =========================================================
 * Testes (mantidos)
 * ========================================================= */

#[cfg(test)]
mod tests {
    // use num_bigint::BigInt;

    use super::*;

    #[test]
    fn roundtrip() {
        let password = b"pw";
        let salt = [7u8; 16];
        let nonce = [9u8; 16];

        let mut c1 = RotorCipher::new(password, &salt, &nonce).unwrap();
        let mut data = vec![0u8; 10_000];
        for i in 0..data.len() {
            data[i] = (i * 31 % 256) as u8;
        }
        let original = data.clone();
        c1.apply_keystream_in_place(&mut data);

        let mut c2 = RotorCipher::new(password, &salt, &nonce).unwrap();
        c2.apply_keystream_in_place(&mut data);
        assert_eq!(data, original);
    }

    #[test]
    fn test_generate_file() -> Result<(), Box<dyn std::error::Error>> {
        let password = b"9";
        let salt = [1u8; 16];
        let nonce = [2u8; 16];

        let mut cipher = RotorCipher::new(password, &salt, &nonce)?;
        cipher.gerar_arquivo_prng("saida_prng.bin", 1 * 1024 * 1024 * 1024)?;

        Ok(())
    }

    #[test]
    fn test_encrypt_decrypt_file_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
        use std::fs;
        use std::io::Write;

        let password = b"senha forte aqui";
        let salt = [3u8; 16];
        let nonce = [4u8; 16];

        let input_file = "./saida_prng.bin";
        let enc_file = format!("{input_file}.enc");
        let dec_file = format!("{enc_file}.dec");

        /* ---------------------------------------------------------
         * 1) Cria arquivo de entrada (plaintext)
         * --------------------------------------------------------- */
        {
            let mut f = File::create(input_file)?;
            // Conteúdo determinístico + não trivial
            let tam = (100 * 1024 * 1024) / 16; // 100 MB
            for _i in 0..tam {
                f.write_all(&0u128.to_be_bytes())?;
            }
            f.flush()?;
        }

        /* ---------------------------------------------------------
         * 2) Cifra o arquivo
         * --------------------------------------------------------- */
        let start = Instant::now();
        RotorCipher::cifrar_arquivo(password, &salt, &nonce, input_file)?;
        let elapsed = start.elapsed();
        println!("Encryption time.: {:.3} s", elapsed.as_secs_f64());

        assert!(fs::metadata(&enc_file)?.len() > 64); // pelo menos TAG + dados

        /* ---------------------------------------------------------
         * 3) Decifra o arquivo
         * --------------------------------------------------------- */
        let start = Instant::now();
        RotorCipher::decifrar_arquivo(password, &salt, &nonce, &enc_file)?;
        let elapsed = start.elapsed();
        println!("Decoding time...: {:.3} s", elapsed.as_secs_f64());

        /* ---------------------------------------------------------
         * 4) Verifica integridade (byte a byte)
         * --------------------------------------------------------- */
        let original = fs::read(input_file)?;
        let decrypted = fs::read(&dec_file)?;

        assert_eq!(
            original.len(),
            decrypted.len(),
            "Tamanhos diferentes após decifragem"
        );
        assert_eq!(
            original, decrypted,
            "Conteúdo decifrado não bate com o original"
        );

        /* ---------------------------------------------------------
         * 5) Limpeza
         * --------------------------------------------------------- */
        // let _ = fs::remove_file(input_file);
        // let _ = fs::remove_file(enc_file);
        // let _ = fs::remove_file(dec_file);

        Ok(())
    }

    #[test]
    fn test_file_decrypt_rejects_tampered_ciphertext() -> Result<(), Box<dyn std::error::Error>> {
        use std::fs;
        use std::io::{Read, Seek, SeekFrom, Write};

        let password = b"senha forte aqui";
        let salt = [5u8; 16];
        let nonce = [6u8; 16];

        let input_path =
            std::env::temp_dir().join(format!("rotorcipher_etm_{}.bin", std::process::id()));
        let input_file = input_path.to_string_lossy().into_owned();
        let enc_file = format!("{input_file}.enc");
        let dec_file = format!("{enc_file}.dec");

        fs::write(&input_path, b"plaintext pequeno para teste EtM")?;
        RotorCipher::cifrar_arquivo(password, &salt, &nonce, &input_file)?;

        {
            let mut encrypted = OpenOptions::new().read(true).write(true).open(&enc_file)?;
            encrypted.seek(SeekFrom::Start(64))?;
            let mut first_ciphertext_byte = [0u8; 1];
            encrypted.read_exact(&mut first_ciphertext_byte)?;
            encrypted.seek(SeekFrom::Start(64))?;
            encrypted.write_all(&[first_ciphertext_byte[0] ^ 0x01])?;
            encrypted.flush()?;
        }

        let err = RotorCipher::decifrar_arquivo(password, &salt, &nonce, &enc_file)
            .expect_err("ciphertext adulterado deve falhar antes de escrever plaintext");

        assert!(matches!(err, FileCryptoError::IntegrityMismatch));
        assert!(
            fs::metadata(&dec_file).is_err(),
            "decifragem EtM não deve criar arquivo .dec quando a tag falha"
        );

        let _ = fs::remove_file(input_path);
        let _ = fs::remove_file(enc_file);
        let _ = fs::remove_file(dec_file);

        Ok(())
    }

    #[test]
    fn test_avalanche_effect_rotors() -> Result<(), Box<dyn std::error::Error>> {
        println!("\n=== INÍCIO DO TESTE DE EFEITO AVALANCHE (SENSIBILIDADE DA SEMENTE) ===\n");

        // 0. Usa uma semente aleatória
        let mut password_buf = [0u8; 64];
        rand::thread_rng().fill_bytes(&mut password_buf);
        let password = &password_buf;

        println!("Password aleatório gerado: {:02x?}", &password[0..16]); // Mostra só o começo para não poluir

        let salt = [0x55u8; 16];
        let nonce = [0xAAu8; 16];

        // Geramos a semente original de 512 bits
        let seed_original = kdf_argon2id_512(password, &salt)?;

        println!(
            "Passo 0: Semente Original (primeiros 16 bytes): {:02x?}",
            &seed_original[0..16]
        );

        // 1. Gerar os 5 rotores (Configuração A)
        let rotors_a = build_rotors_from_seed(&seed_original, &nonce)?;

        // 2. e 3. Verificar configuração e anotar conteúdo (Configuração A)
        println!("\n--- Configuração A (Semente Original) ---");
        print_rotor_stats(&rotors_a);

        // 4. Modificar um bit na semente usada
        let mut seed_modified = seed_original;
        seed_modified[1] ^= 1; // Inverte o último bit do SEGUNDO byte

        println!("\nPasso 4: Modificando 1 bit na semente...");
        println!("   Semente Original[1]: {:08b}", seed_original[1]);
        println!("   Semente Alterada[1]: {:08b}", seed_modified[1]);

        // 5. Gerar os 5 rotores com a semente alterada (Configuração B)
        let rotors_b = build_rotors_from_seed(&seed_modified, &nonce)?;

        // 6. e 7. Verificar configuração e anotar conteúdo (Configuração B)
        println!("\n--- Configuração B (Semente Alterada em 1 bit) ---");
        print_rotor_stats(&rotors_b);

        // 8. Comparar os dados (Resumo)
        println!("\n--- Comparação Detalhada Bit a Bit ---");

        let mut total_bytes_a = 0;
        let mut total_bytes_b = 0;
        let mut total_vecs_a = 0;
        let mut total_vecs_b = 0;

        // Acumuladores para estatística global de bits
        let mut global_bit_diffs = 0;
        let mut global_bits_compared = 0;

        for i in 0..5 {
            let ra = &rotors_a[i];
            let rb = &rotors_b[i];

            let len_a = ra.data.len();
            let len_b = rb.data.len();

            total_bytes_a += len_a;
            total_bytes_b += len_b;
            total_vecs_a += ra.vecs.len();
            total_vecs_b += rb.vecs.len();

            println!("\nROTOR #{}", i + 1);

            // 9. Comparar Quantidade de Vetores
            if ra.vecs.len() != rb.vecs.len() {
                println!(
                    "   [CRÍTICO] Mudança Estrutural: Vetores mudaram de {} para {}",
                    ra.vecs.len(),
                    rb.vecs.len()
                );
            } else {
                println!("   [INFO] Quantidade de vetores mantida: {}", ra.vecs.len());
            }

            // Lógica Alterada: Comparar conteúdo mesmo com tamanhos diferentes
            let min_len = len_a.min(len_b);

            if len_a != len_b {
                println!(
                    "   [ALERTA] Tamanhos diferem ({} vs {} bytes). Comparando a interseção ({} bytes)...",
                    len_a, len_b, min_len
                );
            } else {
                println!(
                    "   [INFO] Tamanhos idênticos ({} bytes). Comparando total...",
                    len_a
                );
            }

            // 10. Comparação Bit a Bit na área comum
            if min_len > 0 {
                let diffs = count_bit_diffs(&ra.data[..min_len], &rb.data[..min_len]);
                let total_bits_local = min_len * 8;
                let percent = (diffs as f64 / total_bits_local as f64) * 100.0;

                global_bit_diffs += diffs;
                global_bits_compared += total_bits_local;

                println!(
                    "   -> Diferença de bits: {}/{} ({:.2}%)",
                    diffs, total_bits_local, percent
                );

                // Validação de qualidade do Avalanche (Ideal ~50%)
                if percent >= 45.0 && percent <= 55.0 {
                    println!("   -> [OK] Efeito Avalanche excelente (próximo de 50%)");
                } else {
                    println!("   -> [NOTA] Desvio estatístico observado.");
                }
            }
        }

        println!("\n=== RESUMO FINAL ===");
        println!("Total Bytes A: {}", total_bytes_a);
        println!("Total Bytes B: {}", total_bytes_b);

        let global_percent = if global_bits_compared > 0 {
            (global_bit_diffs as f64 / global_bits_compared as f64) * 100.0
        } else {
            0.0
        };

        println!(
            "Média Global de Bits Alterados: {:.2}% ({} bits diferentes em {} comparados)",
            global_percent, global_bit_diffs, global_bits_compared
        );

        if total_bytes_a != total_bytes_b || total_vecs_a != total_vecs_b {
            println!("RESULTADO: AVALANCHE TOTAL CONFIRMADA (Mudança Geométrica + Conteúdo).");
        } else if global_percent > 40.0 {
            println!("RESULTADO: AVALANCHE CONFIRMADA (Mudança de Conteúdo intensa).");
        } else {
            println!("RESULTADO: AVALANCHE FRACA (Verifique o algoritmo).");
        }

        Ok(())
    }

    // --- Funções auxiliares (Mantidas iguais) ---

    fn print_rotor_stats(rotors: &[Rotor; 5]) {
        println!(
            "{:<10} | {:<15} | {:<20} | {:<15}",
            "Rotor", "Qtd Vetores", "Tamanho Total (Bytes)", "Exemplo (Hex)"
        );
        println!("{:-<10}-|-{:-<15}-|-{:-<20}-|-{:-<15}", "", "", "", "");
        for (i, r) in rotors.iter().enumerate() {
            let preview_len = r.data.len().min(4);
            let preview = &r.data[0..preview_len];
            let hex_str = preview
                .iter()
                .map(|b| format!("{:02x}", b))
                .collect::<Vec<_>>()
                .join("");
            println!(
                "{:<10} | {:<15} | {:<20} | {}...",
                format!("#{}", i + 1),
                r.vecs.len(),
                r.data.len(),
                hex_str
            );
        }
    }

    fn count_bit_diffs(a: &[u8], b: &[u8]) -> usize {
        a.iter()
            .zip(b.iter())
            .fold(0, |acc, (x, y)| acc + (x ^ y).count_ones() as usize)
    }

    // RUSTFLAGS="-C target-cpu=native" cargo test --release -- benchmark_throughput --nocapture
    #[test]
    fn benchmark_throughput_memory() {
        use std::time::Instant;

        println!("\n=== BENCHMARK DE VELOCIDADE (MEMÓRIA) ===");

        // Alerta importante para o usuário
        #[cfg(debug_assertions)]
        println!(
            "*** AVISO: Você está rodando em modo DEBUG. A performance será lenta. ***\n*** Para resultados reais, execute: cargo test --release -- --nocapture ***\n"
        );

        // 1. Setup
        let password = b"benchmark_pass";
        let salt = [0u8; 16];
        let nonce = [0u8; 16];
        let mut cipher = RotorCipher::new(password, &salt, &nonce).unwrap();

        // 2. Configurações do teste
        // Vamos processar blocos de 1MB repetidamente para simular streaming contínuo
        // sem estourar a RAM, mas processando um total grande para estabilizar a medição.
        const CHUNK_SIZE: usize = 1024 * 1024; // 1 MB
        const TOTAL_GB: usize = 1; // Processar 1 GB total
        const ITERATIONS: usize = TOTAL_GB * 1024; // 1024 iterações de 1MB

        let mut buffer = vec![0u8; CHUNK_SIZE];

        // 3. Warm-up (Aquecimento)
        // Executa algumas rodadas para "acordar" o cache da CPU e o branch predictor
        println!("Aquecendo motores...");
        for _ in 0..50 {
            cipher.apply_keystream_in_place(&mut buffer);
        }

        // 4. Teste Valendo
        println!("Iniciando benchmark de processamento de {} GB...", TOTAL_GB);
        let start = Instant::now();

        for _ in 0..ITERATIONS {
            // Mede a geração do keystream + XOR (Cifragem completa)
            cipher.apply_keystream_in_place(&mut buffer);
        }

        let duration = start.elapsed();

        // 5. Cálculos
        let total_bytes = (CHUNK_SIZE as u64) * (ITERATIONS as u64);
        let seconds = duration.as_secs_f64();
        let mb_per_sec = (total_bytes as f64 / (1024.0 * 1024.0)) / seconds;
        let gb_per_sec = mb_per_sec / 1024.0;

        println!("\n--- RESULTADOS ---");
        println!("Tempo Total.....: {:.4} s", seconds);
        println!("Dados Processados: {} MB", total_bytes / (1024 * 1024));
        println!("Velocidade......: {:.2} MB/s", mb_per_sec);
        println!("Velocidade......: {:.2} GB/s", gb_per_sec);

        // Sanity check para garantir que o compilador não otimizou o loop removendo-o
        // (Black box check simples: imprimir um byte aleatório do buffer final)
        println!("(Byte de verificação anti-otimização: {:02x})", buffer[0]);

        assert!(mb_per_sec > 0.0);
    }

    // ====================================================================================

    /// Deriva T[64] exatamente como em `keystream_block_1024`, mas sem chamar SHAKE no fim.
    fn derive_t_from_cipher(cipher: &mut RotorCipher) -> [u8; 64] {
        let mut r1 = [0u8; OUT_SIZE];
        let mut r2 = [0u8; OUT_SIZE];
        let mut r3 = [0u8; OUT_SIZE];
        let mut r4 = [0u8; OUT_SIZE];
        let mut r5 = [0u8; R5_SIZE];

        cipher.rotors[0].generate(&mut r1);
        cipher.rotors[1].generate(&mut r2);
        cipher.rotors[2].generate(&mut r3);
        cipher.rotors[3].generate(&mut r4);
        cipher.rotors[4].generate(&mut r5);

        let mut out = [0u8; OUT_SIZE];
        for i in 0..OUT_SIZE {
            out[i] = mix_rotor_bytes(r1[i], r2[i], r3[i], r4[i]);
        }

        // Rotor 5 → saltos → T[64]
        let mut steps = [0u8; 64];
        for (i, b) in r5.iter().enumerate() {
            steps[2 * i] = (b >> 4) & 0x0F;
            steps[2 * i + 1] = b & 0x0F;
        }

        let mut t = [0u8; 64];
        let mut pos = (steps[0] as usize) % OUT_SIZE;
        t[0] = out[pos];
        for k in 1..64 {
            pos = (pos + steps[k] as usize) % OUT_SIZE;
            t[k] = out[pos];
        }
        t
    }

    /// SHAKE256(T || counter) -> 1024 bytes (mesma construção do seu keystream).
    fn shake_keystream_from_t(t: &[u8; 64], counter: u64) -> [u8; KS_BLOCK] {
        let mut shake = Shake256::default();
        shake.update(t);
        shake.update(&counter.to_be_bytes());
        let mut reader = shake.finalize_xof();

        let mut keystream = [0u8; KS_BLOCK];
        xof_read_exact(&mut reader, &mut keystream);
        keystream
    }

    /// Distância de Hamming em bits entre dois buffers (mesmo tamanho).
    fn hamming_bits(a: &[u8], b: &[u8]) -> u32 {
        assert_eq!(a.len(), b.len());
        let mut d: u32 = 0;
        for i in 0..a.len() {
            d += (a[i] ^ b[i]).count_ones();
        }
        d
    }

    /// Flipa o bit `bit_index` (0..512) dentro de T[64], MSB-first por byte.
    fn flip_bit_in_t(mut t: [u8; 64], bit_index: usize) -> [u8; 64] {
        assert!(bit_index < 512);
        let byte = bit_index / 8;
        let bit_in_byte_msb_first = 7 - (bit_index % 8);
        t[byte] ^= 1u8 << bit_in_byte_msb_first;
        t
    }

    #[test]
    fn test_shake256_avalanche_single_bit_flip_in_t() {
        // Fixe credenciais determinísticas (qualquer valor constante serve).
        let password = b"pw-test-avalanche";
        let salt = b"salt-16-bytes!!!"; // 16 bytes
        let nonce = b"nonce-test-rotor"; // tamanho livre, mas mantenha constante

        let mut cipher = RotorCipher::new(password, salt, nonce).expect("cipher init");

        // "Fixar um estado": derive um único T e congele o counter (normalmente 0 no início).
        let counter = cipher.block_counter;
        let t0 = derive_t_from_cipher(&mut cipher);

        let k0 = shake_keystream_from_t(&t0, counter);

        // Número de repetições (use múltiplo de 512 para cobrir todos os bits de T uniformemente).
        const TRIALS: usize = 4096;

        let mut sum: f64 = 0.0;
        let mut sum_sq: f64 = 0.0;
        let mut dmin: u32 = u32::MAX;
        let mut dmax: u32 = 0;

        // Histograma em bins de 16 bits (0..8192 => 513 bins).
        let mut bins = vec![0u32; (8192 / 16) + 1];

        for i in 0..TRIALS {
            let bit = i % 512;
            let t1 = flip_bit_in_t(t0, bit);

            let k1 = shake_keystream_from_t(&t1, counter);
            let d = hamming_bits(&k0, &k1);

            sum += d as f64;
            sum_sq += (d as f64) * (d as f64);
            dmin = dmin.min(d);
            dmax = dmax.max(d);

            let bin = (d as usize) / 16;
            bins[bin] += 1;
        }

        let n = TRIALS as f64;
        let mean = sum / n;
        let var = (sum_sq / n) - (mean * mean);
        let stddev = var.max(0.0).sqrt();

        println!("=== SHAKE256 avalanche (T[64] flip 1 bit) ===");
        println!("Trials          : {}", TRIALS);
        println!(
            "Output size     : {} bytes ({} bits)",
            KS_BLOCK,
            KS_BLOCK * 8
        );
        println!("Expected mean   : ~4096 bits");
        println!("Expected stddev : ~45.3 bits");
        println!("Observed mean   : {:.3} bits", mean);
        println!("Observed stddev : {:.3} bits", stddev);
        println!("Min/Max         : {} / {} bits", dmin, dmax);

        // Histograma: imprima faixa ao redor do centro (aprox. 4096 ± 256).
        let center = 4096usize;
        let range = 256usize;
        let lo = center.saturating_sub(range);
        let hi = (center + range).min(8192);

        println!("\nHistogram (bin=16 bits) around 4096 ± {}:", range);
        let lo_bin = lo / 16;
        let hi_bin = hi / 16;

        // Escala de barras simples (não explode saída).
        let max_bin_count = *bins[lo_bin..=hi_bin].iter().max().unwrap_or(&1);
        let bar_width = 40u32;

        for b in lo_bin..=hi_bin {
            let start = b * 16;
            let end = start + 15;
            let c = bins[b];
            let bar_len = if max_bin_count == 0 {
                0
            } else {
                (c * bar_width) / max_bin_count
            };

            let bar: String = std::iter::repeat('#').take(bar_len as usize).collect();
            println!("{:4}-{:4}: {:5} {}", start, end, c, bar);
        }

        // Asserções frouxas para evitar flakiness e ainda sinalizar anomalia grosseira.
        // (Se isso falhar, há forte indicativo de bug ou de algo muito inesperado.)
        assert!(
            (mean - 4096.0).abs() < 200.0,
            "mean muito fora do esperado: {:.3}",
            mean
        );
        assert!(
            (stddev - 45.3).abs() < 30.0,
            "stddev muito fora do esperado: {:.3}",
            stddev
        );
    }

    // -------------------------------------------------------------------------

    use std::collections::HashSet;

    // Reaproveite as helpers do teste anterior:
    // - derive_t_from_cipher(cipher: &mut RotorCipher) -> [u8; 64]
    // - shake_keystream_from_t(t: &[u8; 64], counter: u64) -> [u8; KS_BLOCK]
    // - hamming_bits(a: &[u8], b: &[u8]) -> u32

    /// Um "passo" de bloco exatamente como o keystream real:
    /// deriva T com os rotores (isso avança o estado dos rotores),
    /// gera K = SHAKE256(T || counter),
    /// incrementa o counter.
    fn next_block(cipher: &mut RotorCipher) -> ([u8; 64], [u8; KS_BLOCK], u64) {
        let counter = cipher.block_counter;
        let t = derive_t_from_cipher(cipher);
        let k = shake_keystream_from_t(&t, counter);
        cipher.block_counter = cipher.block_counter.wrapping_add(1);
        (t, k, counter)
    }

    fn stats_u32(values: &[u32]) -> (f64, f64, u32, u32) {
        let mut sum = 0.0f64;
        let mut sum_sq = 0.0f64;
        let mut minv = u32::MAX;
        let mut maxv = 0u32;
        for &v in values {
            let vf = v as f64;
            sum += vf;
            sum_sq += vf * vf;
            minv = minv.min(v);
            maxv = maxv.max(v);
        }
        let n = values.len() as f64;
        let mean = sum / n;
        let var = (sum_sq / n) - (mean * mean);
        let stddev = var.max(0.0).sqrt();
        (mean, stddev, minv, maxv)
    }

    fn print_histogram(
        values: &[u32],
        bits_total: usize,
        center: usize,
        range: usize,
        bin_width: usize,
        title: &str,
    ) {
        let max_val = bits_total as u32;
        let bins_len = (bits_total / bin_width) + 1;
        let mut bins = vec![0u32; bins_len];

        for &v in values {
            let idx = (v as usize) / bin_width;
            if idx < bins.len() {
                bins[idx] += 1;
            }
        }

        println!("\n{}", title);
        println!(
            "Histogram (bin={} bits) around {} ± {}:",
            bin_width, center, range
        );

        let lo = center.saturating_sub(range);
        let hi = (center + range).min(bits_total);

        let lo_bin = lo / bin_width;
        let hi_bin = hi / bin_width;

        let max_bin_count = *bins[lo_bin..=hi_bin].iter().max().unwrap_or(&1);
        let bar_width = 40u32;

        for b in lo_bin..=hi_bin {
            let start = b * bin_width;
            let end = start + (bin_width - 1);
            let c = bins[b];
            let bar_len = if max_bin_count == 0 {
                0
            } else {
                (c * bar_width) / max_bin_count
            };
            let bar: String = std::iter::repeat('#').take(bar_len as usize).collect();

            // Evita imprimir bins fora do suporte real.
            if (start as u32) <= max_val {
                println!("{:4}-{:4}: {:5} {}", start, end, c, bar);
            }
        }
    }

    #[test]
    fn test_inter_block_variation_t_and_keystream() {
        // Parâmetros fixos para reprodutibilidade do experimento.
        let password = b"pw-test-inter-block";
        let salt = b"salt-16-bytes!!!"; // 16 bytes
        let nonce = b"nonce-test-rotor";

        let mut cipher = RotorCipher::new(password, salt, nonce).expect("cipher init");

        // Quantos blocos coletar. Ajuste se quiser mais amostras.
        const BLOCKS: usize = 1_000_000;

        // Colete T_i e K_i para i=0..BLOCKS-1.
        let mut ts: Vec<[u8; 64]> = Vec::with_capacity(BLOCKS);
        let mut ks: Vec<[u8; KS_BLOCK]> = Vec::with_capacity(BLOCKS);

        let mut seen_t: HashSet<[u8; 64]> = HashSet::with_capacity(BLOCKS);

        let mut collisions = 0u32;
        for _ in 0..BLOCKS {
            let (t, k, _ctr) = next_block(&mut cipher);
            if !seen_t.insert(t) {
                collisions += 1;
            }
            ts.push(t);
            ks.push(k);
        }

        // Distâncias de Hamming entre blocos consecutivos.
        let mut dt: Vec<u32> = Vec::with_capacity(BLOCKS - 1);
        let mut dk: Vec<u32> = Vec::with_capacity(BLOCKS - 1);

        for i in 0..(BLOCKS - 1) {
            dt.push(hamming_bits(&ts[i], &ts[i + 1])); // 512 bits
            dk.push(hamming_bits(&ks[i], &ks[i + 1])); // 8192 bits
        }

        let (mean_t, std_t, min_t, max_t) = stats_u32(&dt);
        let (mean_k, std_k, min_k, max_k) = stats_u32(&dk);

        println!("=== Inter-block variability (successive blocks) ===");
        println!("Blocks collected : {}", BLOCKS);
        println!("T size           : 64 bytes (512 bits)");
        println!(
            "K size           : {} bytes ({} bits)",
            KS_BLOCK,
            KS_BLOCK * 8
        );
        println!("T collisions     : {}", collisions);

        // Expectativas sob modelo "quase aleatório":
        // - Para T (512 bits): mean ~256, std ~ sqrt(512*0.25)=~11.314
        // - Para K (8192 bits): mean ~4096, std ~45.255
        println!("\n-- D_T = Hamming(T_i, T_{{i+1}}) --");
        println!("Expected mean   : ~256 bits (se T se comportar ~aleatório)");
        println!("Expected stddev : ~11.31 bits (modelo binomial ideal)");
        println!("Observed mean   : {:.3} bits", mean_t);
        println!("Observed stddev : {:.3} bits", std_t);
        println!("Min/Max         : {} / {} bits", min_t, max_t);

        println!("\n-- D_K = Hamming(K_i, K_{{i+1}}) --");
        println!("Expected mean   : ~4096 bits");
        println!("Expected stddev : ~45.25 bits");
        println!("Observed mean   : {:.3} bits", mean_k);
        println!("Observed stddev : {:.3} bits", std_k);
        println!("Min/Max         : {} / {} bits", min_k, max_k);

        // Histogramas (bins moderados para não poluir a saída).
        print_histogram(&dt, 512, 256, 96, 8, "Histogram for D_T (bin=8 bits)");
        print_histogram(&dk, 8192, 4096, 256, 16, "Histogram for D_K (bin=16 bits)");

        // Asserções deliberadamente "frouxas" para evitar flakiness:
        // Para K, queremos confirmar que está muito próximo do comportamento ideal.
        assert!(
            (mean_k - 4096.0).abs() < 200.0,
            "mean(D_K) fora do esperado: {:.3}",
            mean_k
        );
        assert!(
            (std_k - 45.25).abs() < 30.0,
            "stddev(D_K) fora do esperado: {:.3}",
            std_k
        );

        // Para T, NÃO forçamos proximidade binomial ideal (porque T é derivado de um mecanismo interno),
        // mas exigimos que haja variação significativa entre blocos.
        assert!(
            mean_t > 128.0 && mean_t < 384.0,
            "mean(D_T) sugere baixa variação ou padrão estranho: {:.3}",
            mean_t
        );
    }
}
