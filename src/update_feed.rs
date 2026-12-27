//! The release channel for the installed BilTube Aurora Windows edition.
//! A matching numeric version, exact project/name/URL and digest are mandatory.
use serde_json::Value;
pub const REPO: &str = "bilnapi/BilTube";
pub const RELEASES_PAGE: &str = "https://github.com/bilnapi/BilTube/releases";
pub const API: &str = "https://api.github.com/repos/bilnapi/BilTube/releases?per_page=100";
const MAX_INSTALLER_BYTES: u64 = 512 * 1024 * 1024;
#[derive(Clone, Debug)]
pub struct Release {
    pub tag: String, pub name: String, pub notes: String, pub page: String,
    pub prerelease: bool, pub asset: Option<Asset>,
}
#[derive(Clone, Debug)]
pub struct Asset {
    pub name: String, pub url: String, pub size: u64, pub sha256: Option<String>,
}
fn version(v: &str) -> Option<[u32; 3]> {
    let v = v.strip_prefix('v').unwrap_or(v);
    let mut parts = v.split('.');
    let mut nums = [0; 3];
    for n in &mut nums {
        let p=parts.next()?;
        if p.is_empty() || p.len()>9 || !p.bytes().all(|b|b.is_ascii_digit()) || (p.len()>1 && p.starts_with('0')) {return None;}
        *n=p.parse().ok()?;
    }
    if parts.next().is_some() {return None;}
    Some(nums)
}
pub fn select_release(data: &Value, current: &str) -> Option<Release> {
    let current = version(current)?;
    data.as_array()?.iter().filter_map(|r| {
        if r.get("draft")?.as_bool()? || r.get("prerelease")?.as_bool()? {return None;}
        let tag=r.get("tag_name")?.as_str()?;
        let ver=version(tag)?;
        if ver<=current {return None;}
        // Only the exact canonical name/version used by BilTube's NSIS installer.
        if tag != format!("v{}.{}.{}",ver[0],ver[1],ver[2]) {return None;}
        let name=format!("BilTube_Aurora_{}.{}.{}_Setup.exe",ver[0],ver[1],ver[2]);
        let url=format!("https://github.com/{REPO}/releases/download/{tag}/{name}");
        let asset=r.get("assets")?.as_array()?.iter().find_map(|a|{
            if a.get("name")?.as_str()?!=name || a.get("browser_download_url")?.as_str()?!=url || a.get("state")?.as_str()?!="uploaded" {return None;}
            let size=a.get("size")?.as_u64()?;
            if size==0 || size>MAX_INSTALLER_BYTES {return None;}
            let digest=a.get("digest")?.as_str()?.strip_prefix("sha256:")?;
            if digest.len()!=64 || !digest.bytes().all(|b|b.is_ascii_hexdigit()){return None;}
            Some(Asset{name:name.clone(),url:url.clone(),size,sha256:Some(digest.to_ascii_lowercase())})
        })?;
        Some((ver,Release{tag:tag.to_string(),name:r.get("name").and_then(Value::as_str).unwrap_or(tag).to_string(),notes:r.get("body").and_then(Value::as_str).unwrap_or_default().to_string(),page:format!("{RELEASES_PAGE}/tag/{tag}"),prerelease:false,asset:Some(asset)}))
    }).max_by_key(|(v,_)|*v).map(|(_,r)|r)
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn release(tag:&str)->Value {
        let name=format!("BilTube_Aurora_{}_Setup.exe",tag.trim_start_matches('v'));
        json!({"tag_name":tag,"name":tag,"body":"test","draft":false,"prerelease":false,"assets":[{"name":name,"browser_download_url":format!("https://github.com/{REPO}/releases/download/{tag}/{name}"),"state":"uploaded","size":64_000_000,"digest":format!("sha256:{}","a".repeat(64))}]})
    }
    #[test] fn newest_valid_release_only(){
        assert_eq!(select_release(&json!([release("v1.2.6"), release("v1.2.10"),release("v1.2.5")]),"1.2.5").unwrap().tag,"v1.2.10");
        assert!(select_release(&json!([release("v1.2.4"),release("v1.2.5")]),"1.2.5").is_none());
        assert!(select_release(&json!([release("v1.2.6-rc1"),release("v01.2.6"),release("v1.2.6.1")]),"1.2.5").is_none());
    }
    #[test] fn reject_wrong_or_unready_assets(){
        for field in ["prerelease","draft"]{let mut r=release("v1.2.6");r[field]=json!(true);assert!(select_release(&json!([r]),"1.2.5").is_none());}
        for (field,val) in [("digest",json!(null)),("digest",json!("sha256:bad")),("name",json!("StreamTube-setup.exe")),("browser_download_url",json!("https://github.com/other/repo/releases/download/v1.2.6/BilTube_Aurora_1.2.6_Setup.exe")),("size",json!(0)),("size",json!(999999999999u64)),("state",json!("new"))]{
            let mut r=release("v1.2.6");r["assets"][0][field]=val;assert!(select_release(&json!([r]),"1.2.5").is_none(),"{field}");
        }
    }
}
