//! How the client shows that it knows the password. The server chooses the
//! way with the account: `CREATE USER app IDENTIFIED WITH ... BY 'secret'`.

use rsa::Oaep;
use rsa::pkcs8::DecodePublicKey;
use rsa::rand_core::{TryCryptoRng, TryRng};
use sha1::Sha1;
use sha2::{Digest, Sha256};

use super::client::{Client, END, ERROR, OK, lost};
use super::packet::{Reader, malformed};
use crate::errors::DbError;

/// A packet of the way itself, between the login and its answer.
const MORE: u8 = 0x01;
/// `caching_sha2_password`: the server remembers the password.
const KNOWN: u8 = 3;
/// And here it does not, and has to see it.
const SHOW: u8 = 4;

/// Asks for the public key of the server.
const CACHING_KEY: u8 = 2;
const SHA256_KEY: u8 = 1;

/// The length of the random bytes that a proof is made with.
const NONCE: usize = 20;

/// Every way needs fewer packets than this from the server.
const MAX_ROUNDS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Plugin {
    Native,
    CachingSha2,
    Sha256,
    /// The password itself, for a server that asks another one about it.
    Clear,
}

impl Plugin {
    pub fn parse(name: &[u8]) -> Option<Self> {
        Some(match name {
            b"mysql_native_password" => Self::Native,
            b"caching_sha2_password" => Self::CachingSha2,
            b"sha256_password" => Self::Sha256,
            b"mysql_clear_password" => Self::Clear,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Native => "mysql_native_password",
            Self::CachingSha2 => "caching_sha2_password",
            Self::Sha256 => "sha256_password",
            Self::Clear => "mysql_clear_password",
        }
    }

    /// What goes to the server first. Only a private connection carries the
    /// password itself.
    pub fn proof(self, password: &str, nonce: &[u8], private: bool) -> Vec<u8> {
        let nonce = &nonce[..nonce.len().min(NONCE)];
        let password = password.as_bytes();
        match self {
            Self::Native | Self::CachingSha2 if password.is_empty() => Vec::new(),
            Self::Native => {
                let hash = Sha1::digest(password);
                let key = Sha1::new()
                    .chain_update(nonce)
                    .chain_update(Sha1::digest(hash))
                    .finalize();
                mixed(&hash, &key)
            }
            Self::CachingSha2 => {
                let hash = Sha256::digest(password);
                let key = Sha256::new()
                    .chain_update(Sha256::digest(hash))
                    .chain_update(nonce)
                    .finalize();
                mixed(&hash, &key)
            }
            Self::Sha256 if password.is_empty() => vec![0],
            Self::Sha256 | Self::Clear if private => with_zero(password),
            Self::Sha256 => vec![SHA256_KEY],
            Self::Clear => Vec::new(),
        }
    }
}

fn mixed(text: &[u8], key: &[u8]) -> Vec<u8> {
    let key = key.iter().cycle();
    text.iter().zip(key).map(|(a, b)| a ^ b).collect()
}

fn with_zero(password: &[u8]) -> Vec<u8> {
    [password, &[0]].concat()
}

struct OsRandom;

impl TryRng for OsRandom {
    type Error = getrandom::Error;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        getrandom::u32()
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        getrandom::u64()
    }

    fn try_fill_bytes(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
        getrandom::fill(bytes)
    }
}

impl TryCryptoRng for OsRandom {}

/// The password for the owner of this key, `-----BEGIN PUBLIC KEY-----`.
fn sealed(password: &str, nonce: &[u8], key: &[u8]) -> Option<Vec<u8>> {
    let nonce = &nonce[..nonce.len().min(NONCE)];
    let key = rsa::PublicKey::from_public_key_pem(std::str::from_utf8(key).ok()?).ok()?;
    let text = mixed(&with_zero(password.as_bytes()), nonce);
    key.encrypt(&mut OsRandom, Oaep::<Sha1>::new(), &text).ok()
}

impl Client {
    /// Goes on after a login until the server accepts or refuses it.
    pub(super) async fn prove(&mut self) -> Result<(), DbError> {
        for _ in 0..MAX_ROUNDS {
            let packet = self.transport.receive().await.map_err(lost)?;
            let content = self.transport.content(packet.clone());
            let mut read = Reader::new(content);
            match read.u8() {
                Ok(OK) => return self.done(packet).map(|_| ()),
                Ok(ERROR) => return Err(self.refused(packet)),
                Ok(END) => {
                    // An empty one is from before MySQL 4.1.
                    let name = read.until_zero();
                    let Some(other) = Plugin::parse(name) else {
                        let name = String::from_utf8_lossy(name).into_owned();
                        return Err(self.unknown(&name));
                    };
                    if other == Plugin::Clear && !self.session.private {
                        return Err(self.unknown(other.name()));
                    }
                    let nonce = read.rest();
                    if !nonce.is_empty() {
                        self.session.nonce = nonce.strip_suffix(&[0]).unwrap_or(nonce).to_vec();
                    }
                    self.session.plugin = other;
                    self.reply(&self.session.proof()).await?;
                }
                Ok(MORE) => match (self.session.plugin, read.rest()) {
                    (Plugin::CachingSha2, [KNOWN]) => {}
                    (Plugin::CachingSha2, [SHOW]) if self.session.private => {
                        let password = with_zero(self.session.account.password.as_bytes());
                        self.reply(&password).await?;
                    }
                    (Plugin::CachingSha2, [SHOW]) => self.reply(&[CACHING_KEY]).await?,
                    (Plugin::CachingSha2 | Plugin::Sha256, key) => {
                        let session = &self.session;
                        let password = &session.account.password;
                        let Some(sealed) = sealed(password, &session.nonce, key) else {
                            return Err(self.broken(malformed()));
                        };
                        self.reply(&sealed).await?;
                    }
                    _ => return Err(self.broken(malformed())),
                },
                _ => return Err(self.broken(malformed())),
            }
        }
        Err(self.broken(malformed()))
    }

    async fn reply(&mut self, proof: &[u8]) -> Result<(), DbError> {
        self.transport.push(|out| out.extend_from_slice(proof));
        self.transport.send().await.map_err(lost)
    }

    #[cold]
    fn unknown(&mut self, plugin: &str) -> DbError {
        self.transport.retire();
        DbError {
            state: "HY000".into(),
            code: Some(2054),
            detail: format!(
                "The server requested authentication method unknown to the client [{plugin}]"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proofs_are_those_of_mysql() {
        let nonce: Vec<u8> = (1..=20).collect();
        let hex = |plugin: Plugin| {
            let proof = plugin.proof("secret", &nonce, false);
            let hex = proof.iter().map(|byte| format!("{byte:02x}"));
            hex.collect::<String>()
        };
        assert_eq!(
            hex(Plugin::Native),
            "b32bb3a583e1340c0a1108d58b1be49781ad8c2f"
        );
        assert_eq!(
            hex(Plugin::CachingSha2),
            "746ebe205d56a0707acb3e796e834e0dd7b1d61743b26bd5202c7a623230c7c9"
        );
        assert_eq!(hex(Plugin::Sha256), "01");
        // A password that anybody could read is not sent.
        assert_eq!(hex(Plugin::Clear), "");
        assert_eq!(Plugin::Clear.proof("secret", &nonce, true), b"secret\0");
        assert_eq!(Plugin::Native.proof("", &nonce, true), b"");
    }
}
