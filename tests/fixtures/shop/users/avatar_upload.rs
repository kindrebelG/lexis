//! Uploads avatar bytes to S3 with a presigned URL over HTTP.
use aws_sdk_s3::Client as S3Client;
use reqwest::header::CONTENT_TYPE;

pub async fn upload_avatar(s3: &S3Client, bucket: &str, region: &str, key: &str, bytes: Vec<u8>) -> anyhow::Result<String> {
    let presigned = s3.put_object().bucket(bucket).key(key).presigned(presign_config()?).await?;
    let http = reqwest::Client::new();
    let resp = http.put(presigned.uri()).header(CONTENT_TYPE, "image/png").body(bytes).send().await?;
    if !resp.status().is_success() {
        anyhow::bail!("s3 upload failed: http {}", resp.status());
    }
    Ok(format!("https://{bucket}.s3.{region}.amazonaws.com/{key}"))
}

fn presign_config() -> anyhow::Result<aws_sdk_s3::presigning::PresigningConfig> {
    Ok(aws_sdk_s3::presigning::PresigningConfig::expires_in(std::time::Duration::from_secs(300))?)
}
