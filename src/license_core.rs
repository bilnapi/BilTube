//! Existing VIP key verification and signed online lease policy. No signing keys in this repository.
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::signature::{ED25519, UnparsedPublicKey};
use sha2::{Digest,Sha256};
use serde::{Deserialize,Serialize};
pub const TRIAL_SECONDS:u64=72*60*60;
const PUBLIC:&[u8;32]=include_bytes!("license_public_key.bin");
pub fn machine_code(guid:&str)->String {
    let mut h=Sha256::new();h.update(b"BilTube machine id v1\0");h.update(guid.trim().to_ascii_lowercase().as_bytes());
    let hex=h.finalize()[..12].iter().map(|b|format!("{b:02X}")).collect::<String>();
    format!("BT-{}-{}-{}-{}",&hex[0..6],&hex[6..12],&hex[12..18],&hex[18..24])
}
pub fn verify(code:&str,key:&str)->bool{
    let Some(sig)=key.trim().strip_prefix("BT1.").and_then(|s|URL_SAFE_NO_PAD.decode(s).ok()) else{return false;};
    sig.len()==64 && UnparsedPublicKey::new(&ED25519,PUBLIC).verify(format!("BilTube License v1 lifetime\n{code}").as_bytes(),&sig).is_ok()
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct State {pub machine:String,pub start:u64,pub seen:u64,#[serde(default)] pub key:String,#[serde(default)] pub lease:String}
impl State{
    pub fn fresh(code:&str,now:u64)->Self{Self{machine:code.into(),start:now,seen:now,key:String::new(),lease:String::new()}}
    pub fn merge(mut self,other:Self)->Self{
        self.start=self.start.min(other.start);self.seen=self.seen.max(other.seen);
        if !verify(&self.machine,&self.key)&&verify(&self.machine,&other.key){self.key=other.key;}
        let left=crate::license_online::verify(&self.machine,&self.lease);
        let right=crate::license_online::verify(&self.machine,&other.lease);
        if right.as_ref().is_some_and(|r|left.as_ref().is_none_or(|l|r.issued>l.issued || (r.issued==l.issued && r.kind=="expired"))){self.lease=other.lease;}
        self
    }
    pub fn status(&self,now:u64)->Status{
        if now<self.seen || now<self.start{return Status::NetworkRequired;}
        let Some(lease)=crate::license_online::verify(&self.machine,&self.lease) else{return Status::NetworkRequired;};
        if lease.issued>now.saturating_add(300){return Status::NetworkRequired;}
        if lease.kind=="expired" || (lease.kind=="trial"&&now>=lease.trial_end){return Status::Expired;}
        if now>=lease.expires{return Status::NetworkRequired;}
        match lease.kind.as_str(){
          "vip" if verify(&self.machine,&self.key)=>Status::Active,
          "trial"=>Status::Trial(lease.trial_end-now),
          _=>Status::NetworkRequired,
        }
    }
}
#[derive(Copy,Clone,Debug,PartialEq,Eq)]pub enum Status{Active,Trial(u64),Expired,NetworkRequired}
impl Status{
 pub fn allowed(self)->bool{matches!(self,Self::Active|Self::Trial(1..))}
 pub fn label(self)->String{match self{
    Self::Active=>"VIP vĩnh viễn".into(),
    Self::Trial(n)=>format!("Dùng thử còn {:02}:{:02}:{:02}",n/3600,n%3600/60,n%60),
    Self::Expired=>"Đã hết hạn hoặc bản quyền chưa hợp lệ".into(),
    Self::NetworkRequired=>"Cần kết nối Internet để xác thực bản quyền".into(),
 }}
}
#[cfg(test)] mod tests{
 use super::*;
 #[test]fn no_local_lease_cannot_grant_access(){let mut s=State::fresh("BT-test",1000);assert!(!s.status(1000).allowed());assert!(!s.status(1000+TRIAL_SECONDS).allowed());s.seen=3000;assert!(!s.status(2999).allowed());}
 #[test]fn merge(){let a=State::fresh("BT-test",100);let mut b=State::fresh("BT-test",200);b.seen=500;let c=a.merge(b);assert_eq!((c.start,c.seen),(100,500));}
 #[test]fn rejects_malformed(){assert!(!verify("BT-test","BT1.test"));assert!(!verify("BT-test",""));}
 #[test]fn stable_code(){let a=machine_code("AbC");assert_eq!(a,machine_code(" abc "));assert_eq!(a.len(),30);assert_ne!(a,machine_code("AbD"));}
}
