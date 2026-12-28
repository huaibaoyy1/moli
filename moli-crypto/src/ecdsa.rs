use std::fmt;

use aws_lc_rs::{
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair},
};

/// 一次性使用的 ECDSA P-256 签名密钥。
pub struct EcdsaP256SigningKey(EcdsaKeyPair);

impl EcdsaP256SigningKey {
    /// 用系统安全随机源生成新密钥；随机源不可用时返回错误。
    pub fn generate() -> Result<Self, EcdsaP256Error> {
        let algorithm = &ECDSA_P256_SHA256_ASN1_SIGNING;
        let document = EcdsaKeyPair::generate_pkcs8(algorithm, &SystemRandom::new()).map_err(|_| EcdsaP256Error)?;
        EcdsaKeyPair::from_pkcs8(algorithm, document.as_ref()).map(Self).map_err(|_| EcdsaP256Error)
    }

    /// 未压缩格式的公钥点，65 字节。
    pub fn public_key(&self) -> &[u8] {
        self.0.public_key().as_ref()
    }

    /// 以 SHA-256 签名，返回 DER 编码的签名。
    pub fn sign(&self, message: &[u8]) -> Result<Vec<u8>, EcdsaP256Error> {
        self.0.sign(&SystemRandom::new(), message).map(|signature| signature.as_ref().to_vec()).map_err(|_| EcdsaP256Error)
    }
}

/// 密钥生成或签名失败；不携带细节。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EcdsaP256Error;

impl fmt::Display for EcdsaP256Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ECDSA P-256 operation failed")
    }
}

impl std::error::Error for EcdsaP256Error {}
