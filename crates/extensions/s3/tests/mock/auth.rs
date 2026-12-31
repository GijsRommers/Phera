//! Verify the bytes actually received by the server, independently of
//! the extension's request builder and signer.
use hmac::{Hmac, KeyInit, Mac};
use http::request::Parts;
use percent_encoding::percent_decode_str;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub fn decode(s: &str) -> String {
    percent_decode_str(s).decode_utf8().unwrap().into_owned()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn verify(req: &Parts, body: &[u8]) -> BTreeMap<String, String> {
    let h = &req.headers;
    let mut query = BTreeMap::new();
    let mut raw = Vec::new();
    for pair in req
        .uri
        .query()
        .unwrap_or("")
        .split('&')
        .filter(|s| !s.is_empty())
    {
        let (key, value) = pair.split_once('=').unwrap();
        query.insert(decode(key), decode(value));
        if key != "X-Amz-Signature" {
            raw.push(pair)
        }
    }
    raw.sort_unstable();
    let (date, credential, signed, signature, payload) = if let Some(auth) = h.get("authorization")
    {
        let fields: BTreeMap<_, _> = auth
            .to_str()
            .unwrap()
            .strip_prefix("AWS4-HMAC-SHA256 ")
            .unwrap()
            .split(',')
            .map(|s| s.trim().split_once('=').unwrap())
            .collect();
        let hash = h["x-amz-content-sha256"].to_str().unwrap();
        assert_eq!(hash, hex(&Sha256::digest(body)));
        assert_eq!(h["x-amz-security-token"], "a+b/=");
        let signed = fields["SignedHeaders"];
        for key in h.keys().filter(|k| k.as_str().starts_with("x-amz-")) {
            assert!(signed.split(';').any(|s| s == key.as_str()));
        }
        (
            h["x-amz-date"].to_str().unwrap(),
            fields["Credential"],
            signed,
            fields["Signature"],
            hash,
        )
    } else {
        assert_eq!(query["X-Amz-Algorithm"], "AWS4-HMAC-SHA256");
        assert_eq!(query["X-Amz-Security-Token"], "a+b/=");
        assert_eq!(query["X-Amz-Expires"], "900");
        (
            query["X-Amz-Date"].as_str(),
            query["X-Amz-Credential"].as_str(),
            query["X-Amz-SignedHeaders"].as_str(),
            query["X-Amz-Signature"].as_str(),
            "UNSIGNED-PAYLOAD",
        )
    };
    let scope = format!("{}/us-east-1/s3/aws4_request", &date[..8]);
    assert_eq!(credential, format!("local/{scope}"));
    let headers: BTreeMap<_, _> = signed
        .split(';')
        .map(|k| {
            (
                k,
                h[k].to_str()
                    .unwrap()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        })
        .collect();
    assert!(headers.contains_key("host"));
    assert_eq!(
        headers.keys().copied().collect::<Vec<_>>().join(";"),
        signed
    );
    let canonical = headers
        .iter()
        .map(|(k, v)| format!("{k}:{v}\n"))
        .collect::<String>();
    let request = [
        req.method.as_str(),
        req.uri.path(),
        &raw.join("&"),
        &canonical,
        signed,
        payload,
    ]
    .join("\n");
    let digest = hex(&Sha256::digest(request.as_bytes()));
    let mut key = b"AWS4mock-secret".to_vec();
    for field in scope.split('/').chain(std::iter::once(
        format!("AWS4-HMAC-SHA256\n{date}\n{scope}\n{digest}").as_str(),
    )) {
        let mut hmac = Hmac::<Sha256>::new_from_slice(&key).unwrap();
        hmac.update(field.as_bytes());
        key = hmac.finalize().into_bytes().to_vec();
    }
    assert_eq!(signature, hex(&key));
    query
}
