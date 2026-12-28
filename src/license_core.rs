//! Public, offline verification only. Never store a signing key in this repository.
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
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct State {pub machine:String,pub start:u64,pub seen:u64,#[serde(default)] pub key:String}
impl State{
    pub fn fresh(code:&str,now:u64)->Self{Self{machine:code.into(),start:now,seen:now,key:String::new()}}
    pub fn merge(mut self,other:Self)->Self{
        self.start=self.start.min(other.start);self.seen=self.seen.max(other.seen);
        if !verify(&self.machine,&self.key)&&verify(&self.machine,&other.key){self.key=other.key;};self
    }
    pub fn status(&self,now:u64)->Status{
        if verify(&self.machine,&self.key){return Status::Active;}
        if now<self.seen||now<self.start{return Status::Expired;}
        match TRIAL_SECONDS.checked_sub(now-self.start){Some(n) if n>0=>Status::Trial(n),_=>Status::Expired}
    }
}
#[derive(Copy,Clone,Debug,PartialEq,Eq)]pub enum Status{Active,Trial(u64),Expired}
impl Status {
    pub fn allowed(self) -> bool { self != Self::Expired }
    /// Project a freshly verified trial by monotonic elapsed seconds; never
    /// round a positive remaining time down to zero.
    pub fn after_elapsed(self, seconds: u64) -> Self {
        match self {
            Self::Trial(n) => match n.checked_sub(seconds) {
                Some(left) if left > 0 => Self::Trial(left),
                _ => Self::Expired,
            },
            other => other,
        }
    }
    pub fn badge_text(self) -> String {
        match self {
            Self::Active => "VIP".into(),
            Self::Trial(n) => format!("{:02}:{:02}:{:02}", n / 3600, n % 3600 / 60, n % 60),
            Self::Expired => "00:00:00".into(),
        }
    }
    pub fn remaining_label(self) -> String {
        match self {
            Self::Active => "Thời hạn còn lại: Vĩnh viễn".into(),
            other => format!("Thời hạn còn lại: {}", other.badge_text()),
        }
    }
    pub fn label(self) -> String {
        match self {
            Self::Active => "Đã kích hoạt vĩnh viễn".into(),
            Self::Trial(_) => format!("Dùng thử còn {} (giờ:phút:giây)", self.badge_text()),
            Self::Expired => "00:00:00 — Đã hết 72 giờ dùng thử".into(),
        }
    }
}
#[cfg(test)] mod tests{
 use super::*;
 #[test]fn trial_expiry_and_rollback(){let mut s=State::fresh("BT-test",1000);assert_eq!(s.status(1000),Status::Trial(TRIAL_SECONDS)); assert!(s.status(1000+TRIAL_SECONDS-1).allowed());assert_eq!(s.status(1000+TRIAL_SECONDS),Status::Expired);s.seen=3000;assert_eq!(s.status(2999),Status::Expired);}
 #[test]fn countdown_and_vip_badge(){
     let trial=Status::Trial(TRIAL_SECONDS);
     assert_eq!(trial.badge_text(),"72:00:00");
     assert_eq!(trial.after_elapsed(1).badge_text(),"71:59:59");
     assert_eq!(trial.after_elapsed(TRIAL_SECONDS-1).badge_text(),"00:00:01");
     assert!(trial.after_elapsed(TRIAL_SECONDS-1).allowed());
     assert_eq!(trial.after_elapsed(TRIAL_SECONDS),Status::Expired);
     assert_eq!(trial.after_elapsed(TRIAL_SECONDS+1).badge_text(),"00:00:00");
     assert!(!trial.after_elapsed(TRIAL_SECONDS).allowed());
     assert_eq!(Status::Active.after_elapsed(u64::MAX).badge_text(),"VIP");
 }
 #[test]fn live_remaining_label_and_startup_gate(){
     assert_eq!(Status::Active.remaining_label(),"Thời hạn còn lại: Vĩnh viễn");
     assert_eq!(Status::Trial(TRIAL_SECONDS).remaining_label(),"Thời hạn còn lại: 72:00:00");
     assert_eq!(Status::Trial(1).remaining_label(),"Thời hạn còn lại: 00:00:01");
     assert_eq!(Status::Expired.remaining_label(),"Thời hạn còn lại: 00:00:00");
     assert!(Status::Active.allowed());
     assert!(Status::Trial(1).allowed());
     assert!(!Status::Expired.allowed());
 }
 #[test]fn merge(){let a=State::fresh("BT-test",100);let mut b=State::fresh("BT-test",200);b.seen=500;let c=a.merge(b);assert_eq!((c.start,c.seen),(100,500));}
 #[test]fn rejects_malformed(){assert!(!verify("BT-test","BT1.test"));assert!(!verify("BT-test",""));}
 #[test]fn stable_code(){let a=machine_code("AbC");assert_eq!(a,machine_code(" abc "));assert_eq!(a.len(),30);assert_ne!(a,machine_code("AbD"));}
}
