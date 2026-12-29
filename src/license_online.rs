//! Authenticated online entitlement leases. The server signing key is separate
//! from the existing offline VIP signing key; only its public key ships in the app.
use base64::{Engine as _,engine::general_purpose::URL_SAFE_NO_PAD};
use ring::{rand::{SecureRandom,SystemRandom},signature::{ED25519,UnparsedPublicKey}};
use serde::Deserialize;
use std::{time::Duration,io::Read,sync::OnceLock};
use sha2::{Digest,Sha256};

#[derive(Debug,Clone,Deserialize)]
pub struct Lease {
    pub v:u8, pub machine:String, pub kind:String, pub issued:u64,
    pub expires:u64, pub trial_end:u64, pub nonce:String, pub app_sha256:String,
}
fn app_hash()->Option<&'static str>{
    static HASH:OnceLock<Option<String>>=OnceLock::new();
    HASH.get_or_init(||{
        let mut f=std::fs::File::open(std::env::current_exe().ok()?).ok()?;
        let mut h=Sha256::new();let mut buf=[0u8;64*1024];
        loop{let n=f.read(&mut buf).ok()?;if n==0{break;}h.update(&buf[..n]);}
        Some(h.finalize().iter().map(|b|format!("{b:02x}")).collect())
    }).as_deref()
}
fn decode_with_key(machine:&str, expected_hash:&str, token:&str, pubkey:&[u8])->Option<Lease>{
    if token.len()>2048 || pubkey.len()!=32 {return None;}
    let (data,sig)=token.split_once('.')?;
    let data=URL_SAFE_NO_PAD.decode(data).ok()?;
    let sig=URL_SAFE_NO_PAD.decode(sig).ok()?;
    if sig.len()!=64 || UnparsedPublicKey::new(&ED25519,pubkey).verify(&data,&sig).is_err(){return None;}
    let lease:Lease=serde_json::from_slice(&data).ok()?;
    if lease.v!=1 || lease.machine!=machine || lease.app_sha256!=expected_hash || lease.nonce.len()!=22
       || lease.issued==0 || lease.expires<=lease.issued
       || lease.expires>lease.issued.saturating_add(24*3600){return None;}
    match lease.kind.as_str(){
        "vip"|"expired"=>{},
        "trial" if lease.expires<=lease.trial_end
          && lease.trial_end<=lease.issued.saturating_add(72*3600)=>{},
        _=>return None,
    }
    Some(lease)
}
pub fn verify(machine:&str,token:&str)->Option<Lease>{
    let pubkey=URL_SAFE_NO_PAD.decode(option_env!("BTUBE_LEASE_PUBLIC_KEY").filter(|s| !s.is_empty()).or(option_env!("BILTUBE_LEASE_PUBLIC_KEY"))?).ok()?;
    decode_with_key(machine,app_hash()?,token,&pubkey)
}
pub fn request(machine:&str,key:&str,trial_start:u64,now:u64)->Option<String>{
    let url=option_env!("BTUBE_LICENSE_URL").filter(|s| !s.is_empty()).or(option_env!("BILTUBE_LICENSE_URL"))?;
    if !url.starts_with("https://") || !url.ends_with("/v1/check") {return None;}
    let mut bytes=[0u8;16];SystemRandom::new().fill(&mut bytes).ok()?;
    let nonce=URL_SAFE_NO_PAD.encode(bytes);
    let body=serde_json::json!({"machine":machine,"key":key,"trial_start":trial_start,"nonce":nonce,"app_sha256":app_hash()?});
    let agent=ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(7)))
        .max_redirects(0).build().new_agent();
    let mut resp=agent.post(url).header("Content-Type","application/json")
        .send(serde_json::to_vec(&body).ok()?).ok()?;
    if resp.status().as_u16()!=200{return None;}
    let text=resp.body_mut().with_config().limit(4096).read_to_string().ok()?;
    let response:serde_json::Value=serde_json::from_str(&text).ok()?;
    let token=response.get("lease")?.as_str()?;
    let lease=verify(machine,token)?;
    if lease.nonce!=nonce || lease.issued.abs_diff(now)>300 || lease.expires<=now{return None;}
    Some(token.to_string())
}
#[cfg(test)]
mod tests{
    use super::*;
    use ring::signature::{Ed25519KeyPair,KeyPair};
    #[test] fn rejects_modified_and_cross_machine_leases(){
        let pkcs=Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
        let pair=Ed25519KeyPair::from_pkcs8(pkcs.as_ref()).unwrap();
        let data=br#"{"v":1,"machine":"BT-test","kind":"trial","issued":1000,"expires":1200,"trial_end":2000,"nonce":"abcdefghijklmnopqrstuv","app_sha256":"testhash"}"#;
        let token=format!("{}.{}",URL_SAFE_NO_PAD.encode(data),URL_SAFE_NO_PAD.encode(pair.sign(data).as_ref()));
        assert!(decode_with_key("BT-test","testhash",&token,pair.public_key().as_ref()).is_some());
        assert!(decode_with_key("BT-other","testhash",&token,pair.public_key().as_ref()).is_none());
        let forged=format!("{}.{}",URL_SAFE_NO_PAD.encode(b"{}"),token.split_once('.').unwrap().1);
        assert!(decode_with_key("BT-test","testhash",&forged,pair.public_key().as_ref()).is_none());
    }
}
