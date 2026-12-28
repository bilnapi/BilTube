//! Windows-local entitlement, independent of player profile and installer.
use crate::license_core::{self,State,Status};
use std::{path::PathBuf,ptr,time::{SystemTime,UNIX_EPOCH,Instant},sync::{Mutex,OnceLock}};
use std::ffi::c_void;
mod dialog;
mod payment;
type Handle=*mut c_void;
const HKCU:Handle=0x80000001u32 as i32 as isize as Handle;
const HKLM:Handle=0x80000002u32 as i32 as isize as Handle;
const REG_PATH:&str="Software\\BilTubeLicensed\\Entitlement";
const REG_VAL:&str="StateV2";
const ENTROPY:&[u8]=b"BilTube-License-Storage-v1";
#[repr(C)]struct Blob{len:u32,data:*mut u8}
#[link(name="advapi32")] unsafe extern "system"{
 fn RegGetValueW(h:Handle,sub:*const u16,name:*const u16,flags:u32,typ:*mut u32,data:*mut c_void,size:*mut u32)->i32;
 fn RegCreateKeyExW(h:Handle,sub:*const u16,res:u32,class:*mut u16,opt:u32,access:u32,sa:*mut c_void,out:*mut Handle,disp:*mut u32)->i32;
 fn RegSetValueExW(h:Handle,name:*const u16,res:u32,typ:u32,data:*const u8,size:u32)->i32;fn RegCloseKey(h:Handle)->i32;
}
#[link(name="crypt32")]unsafe extern "system"{
 fn CryptProtectData(i:*const Blob,desc:*const u16,e:*const Blob,res:*mut c_void,pr:*mut c_void,flags:u32,o:*mut Blob)->i32;
 fn CryptUnprotectData(i:*const Blob,desc:*mut *mut u16,e:*const Blob,res:*mut c_void,pr:*mut c_void,flags:u32,o:*mut Blob)->i32;
}
#[link(name="kernel32")]unsafe extern "system"{
 fn LocalFree(h:Handle)->Handle;fn CreateMutexW(sa:*mut c_void,owner:i32,name:*const u16)->Handle;fn WaitForSingleObject(h:Handle,ms:u32)->u32;fn ReleaseMutex(h:Handle)->i32;fn CloseHandle(h:Handle)->i32;
}
pub(super) fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
struct Guard(Handle);impl Drop for Guard{fn drop(&mut self){unsafe{ReleaseMutex(self.0);CloseHandle(self.0);}}}
fn lock()->Option<Guard>{unsafe{let h=CreateMutexW(ptr::null_mut(),0,wide("Local\\BilTubeLicensedEntitlementV1").as_ptr());if h.is_null(){return None;}let r=WaitForSingleObject(h,15000);if r==0||r==0x80{Some(Guard(h))}else{CloseHandle(h);None}}}
fn reg_read(h:Handle,sub:&str,name:&str,flags:u32)->Option<Vec<u8>>{unsafe{let s=wide(sub);let n=wide(name);let mut size=0u32;if RegGetValueW(h,s.as_ptr(),n.as_ptr(),flags,ptr::null_mut(),ptr::null_mut(),&mut size)!=0||size==0||size>131072{return None;}let mut b=vec![0;size as usize];if RegGetValueW(h,s.as_ptr(),n.as_ptr(),flags,ptr::null_mut(),b.as_mut_ptr().cast(),&mut size)!=0{return None;}b.truncate(size as usize);Some(b)}}
fn reg_write(b:&[u8])->bool{unsafe{let mut h=ptr::null_mut();if RegCreateKeyExW(HKCU,wide(REG_PATH).as_ptr(),0,ptr::null_mut(),0,2,ptr::null_mut(),&mut h,ptr::null_mut())!=0{return false;}let r=RegSetValueExW(h,wide(REG_VAL).as_ptr(),0,3,b.as_ptr(),b.len() as u32)==0;RegCloseKey(h);r}}
fn crypt(b:&[u8],encrypt:bool)->Option<Vec<u8>>{unsafe{let i=Blob{len:b.len().try_into().ok()?,data:b.as_ptr() as *mut _};let e=Blob{len:ENTROPY.len() as u32,data:ENTROPY.as_ptr() as *mut _};let mut o=Blob{len:0,data:ptr::null_mut()};let r=if encrypt{CryptProtectData(&i,ptr::null(),&e,ptr::null_mut(),ptr::null_mut(),1,&mut o)}else{CryptUnprotectData(&i,ptr::null_mut(),&e,ptr::null_mut(),ptr::null_mut(),1,&mut o)};if r==0||o.data.is_null(){return None;}let v=std::slice::from_raw_parts(o.data,o.len as usize).to_vec();LocalFree(o.data.cast());Some(v)}}
fn disk()->Option<PathBuf>{Some(dirs::data_local_dir()?.join("BilTube License").join("entitlement-v2.dat"))}
fn backup()->Option<PathBuf>{Some(dirs::config_dir()?.join("BilTube License").join("entitlement-backup-v3.dat"))}
fn now()->u64{SystemTime::now().duration_since(UNIX_EPOCH).map(|d|d.as_secs()).unwrap_or(0)}
pub(super) fn code()->Option<String>{static CODE:OnceLock<Option<String>>=OnceLock::new();CODE.get_or_init(||{let b=reg_read(HKLM,"SOFTWARE\\Microsoft\\Cryptography","MachineGuid",2|0x10000)?;let u:Vec<u16>=b.chunks_exact(2).map(|x|u16::from_le_bytes([x[0],x[1]])).take_while(|x|*x!=0).collect();let guid=String::from_utf16(&u).ok()?;if guid.trim().is_empty(){return None;}Some(license_core::machine_code(&guid))}).clone()}
fn parse(b:&[u8],c:&str)->Option<State>{let s:State=serde_json::from_slice(&crypt(b,false)?).ok()?;(s.machine==c&&s.start>0&&s.seen>=s.start).then_some(s)}
fn load(c:&str,n:u64)->Option<State>{
    let records=[reg_read(HKCU,REG_PATH,REG_VAL,8),disk().and_then(|p|std::fs::read(p).ok()),backup().and_then(|p|std::fs::read(p).ok())];
    let mut present=records.iter().any(Option::is_some);
    let combined=records.iter().filter_map(|r|parse(r.as_deref()?,c)).reduce(|a,b|a.merge(b));
    if combined.is_some(){return combined;}
    if let Some(p)=dirs::data_local_dir().map(|p|p.join("BilTube License").join("entitlement.dat")){
        if let Ok(bytes)=std::fs::read(p){present=true;if let Some(v)=crypt(&bytes,false){if let Ok(s)=String::from_utf8(v){for i in s.match_indices("BT1.").map(|(i,_)|i){if let Some(k)=s.get(i..i+90){if license_core::verify(c,k){let mut st=State::fresh(c,n);st.key=k.to_string();return Some(st)}}}}}}
    }
    if present{None}else{Some(State::fresh(c,n))}
}
fn write_record(path:Option<PathBuf>,bytes:&[u8])->bool{
    path.is_some_and(|p|{let Some(parent)=p.parent()else{return false;};
        if std::fs::create_dir_all(parent).is_err(){return false;}
        let tmp=p.with_extension("tmp");std::fs::write(&tmp,bytes).is_ok()&&std::fs::rename(&tmp,&p).is_ok()})
}
fn save(s:&State)->bool{
    let Some(b)=serde_json::to_vec(s).ok().and_then(|v|crypt(&v,true))else{return false;};
    let reg=reg_write(&b);let file=write_record(disk(),&b);let mirror=write_record(backup(),&b);
    reg||file||mirror
}
static CLOCK:OnceLock<Mutex<Option<(Instant,u64)>>>=OnceLock::new();
fn time()->u64{let mut g=CLOCK.get_or_init(||Mutex::new(None)).lock().unwrap();let n=now();let (start,wall)=*g.get_or_insert((Instant::now(),n));n.max(wall.saturating_add(start.elapsed().as_secs()))}
static SESSION:OnceLock<Mutex<Option<State>>>=OnceLock::new();
static CACHE:OnceLock<Mutex<Option<(Status,Instant)>>>=OnceLock::new();
static LAST_ATTEMPT:OnceLock<Mutex<Option<Instant>>>=OnceLock::new();

fn cache(s:Status)->Status{
    *CACHE.get_or_init(||Mutex::new(None)).lock().unwrap()=Some((s,Instant::now()));s
}
pub fn display_status()->Status{
    let g=CACHE.get_or_init(||Mutex::new(None)).lock().unwrap();
    match *g{
        Some((_,t)) if t.elapsed().as_secs()>45=>Status::NetworkRequired,
        Some((Status::Trial(n),t))=>{
            let remaining=n.saturating_sub(t.elapsed().as_secs());
            if remaining==0{Status::Expired}else{Status::Trial(remaining)}
        }
        Some((s,_))=>s,
        None=>Status::NetworkRequired,
    }
}
pub fn status()->Status{
    let Some(c)=code()else{return cache(Status::NetworkRequired);};
    let Some(_g)=lock()else{return display_status();};
    let n=time();
    let mut session=SESSION.get_or_init(||Mutex::new(None)).lock().unwrap();
    let mut s=match(load(&c,n),session.clone()){
        (Some(a),Some(b))=>a.merge(b),(Some(a),None)|(None,Some(a))=>a,
        (None,None)=>State::fresh(&c,n),
    };
    let old=s.status(n);
    // Retry sooner when the lease is unavailable; refresh both VIP and trial normally.
    let interval=if old.allowed(){900}else{60};
    let mut last=LAST_ATTEMPT.get_or_init(||Mutex::new(None)).lock().unwrap();
    if last.as_ref().is_none_or(|t|t.elapsed().as_secs()>=interval){
        *last=Some(Instant::now()); drop(last);
        if let Some(token)=crate::license_online::request(&c,&s.key,s.start,n){
            s.lease=token;
        }
    }else{drop(last);}
    let n=time();
    let ret=s.status(n);
    s.seen=s.seen.max(n);
    if !save(&s){return cache(Status::NetworkRequired);}
    *session=Some(s);
    cache(ret)
}
pub fn retry_status()->Status{
    *LAST_ATTEMPT.get_or_init(||Mutex::new(None)).lock().unwrap()=None;
    status()
}
pub(super) fn activate(k:&str)->bool{
    let Some(c)=code()else{return false;};
    if !license_core::verify(&c,k){return false;}
    let Some(_g)=lock()else{return false;};
    let n=time();let mut s=load(&c,n).unwrap_or_else(||State::fresh(&c,n));
    let Some(token)=crate::license_online::request(&c,k.trim(),s.start,n)else{return false;};
    s.key=k.trim().into();s.lease=token;
    if s.status(time())!=Status::Active{return false;}
    if !save(&s){return false;}
    *SESSION.get_or_init(||Mutex::new(None)).lock().unwrap()=Some(s);
    cache(Status::Active);true
}
pub fn gate()->bool{let s=status();s.allowed()||dialog::show(s,false)&&status().allowed()}
pub fn manage_only(){dialog::show(status(),true);}
pub fn open_manager(){if let Ok(exe)=std::env::current_exe(){let _=std::process::Command::new(exe).arg("--activate").spawn();}}
pub fn label()->String{display_status().label()}
