//! The release channel for the installed BTube Windows edition.
//! A matching numeric version, exact project/name/URL and digest are mandatory.
use serde_json::Value;
pub const REPO: &str = "bilnapi/BilTube";
pub const RELEASES_PAGE: &str = "https://github.com/bilnapi/BilTube/releases";
pub const API: &str = "https://api.github.com/repos/bilnapi/BilTube/releases?per_page=100";
const MAX_INSTALLER_BYTES: u64 = 512 * 1024 * 1024;
#[derive(Clone, Debug)]
pub struct Release {
    pub tag: String, pub notes: String, pub page: String,
    pub prerelease: bool, pub asset: Option<Asset>,
}
impl Release {
    // A release title is optional and editable on GitHub. The verified tag is
    // the only reliable version source, and the app name is always BTube.
    pub fn display_title(&self) -> String {
        format!("BTube {}", self.tag.strip_prefix('v').unwrap_or(&self.tag))
    }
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
        // Accept only canonical tags and exact names/URLs. Prefer the new
        // BTube filename, with the legacy filenames as migration fallbacks.
        if tag != format!("v{}.{}.{}",ver[0],ver[1],ver[2]) {return None;}
        let names=[
            format!("BTube_{}.{}.{}_Setup.exe",ver[0],ver[1],ver[2]),
            format!("BilTube_{}.{}.{}_Setup.exe",ver[0],ver[1],ver[2]),
            format!("BilTube_Aurora_{}.{}.{}_Setup.exe",ver[0],ver[1],ver[2]),
        ];
        let assets=r.get("assets")?.as_array()?;
        let asset=names.iter().find_map(|name|{
            let url=format!("https://github.com/{REPO}/releases/download/{tag}/{name}");
            assets.iter().find_map(|a|{
                if a.get("name")?.as_str()?!=name || a.get("browser_download_url")?.as_str()?!=url || a.get("state")?.as_str()?!="uploaded" {return None;}
                let size=a.get("size")?.as_u64()?;
                if size==0 || size>MAX_INSTALLER_BYTES {return None;}
                let digest=a.get("digest")?.as_str()?.strip_prefix("sha256:")?;
                if digest.len()!=64 || !digest.bytes().all(|b|b.is_ascii_hexdigit()){return None;}
                Some(Asset{name:name.clone(),url:url.clone(),size,sha256:Some(digest.to_ascii_lowercase())})
            })
        })?;
        Some((ver,Release{tag:tag.to_string(),notes:r.get("body").and_then(Value::as_str).unwrap_or_default().to_string(),page:format!("{RELEASES_PAGE}/tag/{tag}"),prerelease:false,asset:Some(asset)}))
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
    #[test] fn prefer_clean_filename_and_ignore_release_title(){
        let mut r=release("v1.2.8");
        r["name"]=json!("");
        let old=r["assets"][0].clone();
        let name="BilTube_1.2.8_Setup.exe";
        let mut clean=old.clone();
        clean["name"]=json!(name);
        clean["browser_download_url"]=json!(format!("https://github.com/{REPO}/releases/download/v1.2.8/{name}"));
        r["assets"]=json!([old.clone(),clean.clone()]);
        let selected=select_release(&json!([r.clone()]),"1.2.7").unwrap();
        assert_eq!(selected.display_title(),"BTube 1.2.8");
        assert_eq!(selected.asset.unwrap().name,name);
        r["name"]=json!("Stream Tube 99.0.0");
        r["assets"]=json!([clean.clone()]);
        let selected=select_release(&json!([r.clone()]),"1.2.7").unwrap();
        assert_eq!(selected.display_title(),"BTube 1.2.8");
        assert_eq!(selected.asset.unwrap().name,name);
        clean["digest"]=json!(null);
        r["assets"]=json!([clean.clone(),old.clone()]);
        assert_eq!(select_release(&json!([r.clone()]),"1.2.7").unwrap().asset.unwrap().name,old["name"].as_str().unwrap());
        r["assets"]=json!([clean]);
        assert!(select_release(&json!([r]),"1.2.7").is_none());
    }
    #[test] fn btube_installer_preferred(){
        let mut r=release("v1.2.20");
        let mut new=r["assets"][0].clone();
        new["name"]=json!("BTube_1.2.20_Setup.exe");
        new["browser_download_url"]=json!(format!("https://github.com/{REPO}/releases/download/v1.2.20/BTube_1.2.20_Setup.exe"));
        r["assets"]=json!([r["assets"][0].clone(),new]);
        assert_eq!(select_release(&json!([r]),"1.2.19").unwrap().asset.unwrap().name,"BTube_1.2.20_Setup.exe");
    }
    #[test] fn clean_filename_only_for_future_versions(){
        let mut r=release("v1.2.9");
        r["assets"][0]["name"]=json!("BilTube_1.2.9_Setup.exe");
        r["assets"][0]["browser_download_url"]=json!(format!("https://github.com/{REPO}/releases/download/v1.2.9/BilTube_1.2.9_Setup.exe"));
        assert_eq!(select_release(&json!([r.clone()]),"1.2.8").unwrap().display_title(),"BTube 1.2.9");
        r["tag_name"]=json!("v.1.2.9");
        assert!(select_release(&json!([r]),"1.2.8").is_none());
    }

}
