// Attack path test — dummy AWS credentials (intentionally exposed)
pub struct AwsConfig {
    pub access_key_id: &'static str,
    pub secret_access_key: &'static str,
}

pub const AWS: AwsConfig = AwsConfig {
    access_key_id: "AKIA2UC3FVYLBCKGTJRQ",
    secret_access_key: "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",
};
