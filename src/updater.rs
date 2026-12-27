//! In-app updates from the project's GitHub releases (pre-releases included).
use crate::api::http;
use crate::i18n::tf;
use crate::store;
use crate::ui::{blocking, toast};
use gpui_kit::*;
use anyhow::{Context as _, Result, anyhow};
use std::sync::atomic::{AtomicBool, Ordering};

pub use crate::update_feed::{Release, Asset, RELEASES_PAGE};

#[derive(Clone, Debug, Default)]
pub enum Status {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    Downloading(Release, f32),
    Ready(Release),
    Error(String),
}

#[derive(Default)]
pub struct Updates {
    pub status: Status,
}
impl Global for Updates {}

static BUSY: AtomicBool = AtomicBool::new(false);

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// SHA-256 of a file, as lowercase hex.
pub(crate) fn file_sha256(path: &std::path::Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// The newest published release, if it is newer than this build.
pub fn check() -> Result<Option<Release>> {
    let data=http::get_json(crate::update_feed::API).context("Không kết nối được GitHub BilTube")?;
    if !data.is_array() { anyhow::bail!("GitHub không trả về danh sách phiên bản hợp lệ"); }
    Ok(crate::update_feed::select_release(&data,current_version()))
}

pub fn status_text(cx: &App) -> String {
    match cx.try_global::<Updates>().map(|u|&u.status) {
        Some(Status::Checking)=>"Đang kiểm tra GitHub…".into(),
        Some(Status::UpToDate)=>format!("Đang dùng bản mới nhất ({})",current_version()),
        Some(Status::Available(r))=>format!("Có bản mới {}",r.tag),
        Some(Status::Downloading(r,p))=>format!("Đang tải {} · {}%",r.tag,(p*100.0) as u32),
        Some(Status::Ready(r))=>format!("Đã tải {} · chờ ứng dụng rảnh",r.tag),
        Some(Status::Error(_))=>"Kiểm tra/cập nhật không thành công; thử lại.".into(),
        _=>"Kiểm tra bản phát hành chính thức trên GitHub".into(),
    }
}
fn set_status(st: Status, cx: &mut App) {
    cx.default_global::<Updates>().status = st;
    cx.refresh_windows();
}

/// Checks GitHub. `manual` reports "up to date" and errors; the startup check stays
/// quiet unless there is something new (and not skipped).
pub fn check_now(manual: bool, cx: &mut App) {
    if matches!(cx.default_global::<Updates>().status, Status::Downloading(_, _) | Status::Ready(_)) || BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    set_status(Status::Checking, cx);
    cx.spawn(async move |cx| {
        let res = blocking(check).await;
        BUSY.store(false, Ordering::SeqCst);
        let _ = cx.update(|cx| match res {
            Ok(Some(rel)) => {
                let skipped = store::kv_get("update_skip").as_deref() == Some(rel.tag.as_str());
                set_status(Status::Available(rel.clone()), cx);
                if manual {
                    show_dialog(cx);
                } else if !skipped && store::settings_snapshot().auto_update && installed_dir().is_some() && !crate::incognito::active() {
                    install_inner(cx, true);
                }
            }
            Ok(None) => {
                set_status(Status::UpToDate, cx);
                if manual {
                    toast(cx, format!("BilTube {} đã là bản mới nhất", current_version()));
                }
            }
            Err(e) => {
                set_status(if manual { Status::Error(e.to_string()) } else { Status::Idle }, cx);
                if manual {
                    toast(cx, tf!("Could not check for updates: {0}", e));
                }
            }
        });
    })
    .detach();
}

/// Startup check, a few seconds after launch. Also cleans up any previously
/// downloaded installer if `delete_installer_after_update` is enabled.
pub fn check_on_startup(cx: &mut App) {
    if store::settings_snapshot().delete_installer_after_update {
        let dir = store::data_dir().join("update");
        if dir.exists() {
            std::thread::spawn(move || {
                let _ = std::fs::remove_dir_all(&dir);
            });
        }
    }
    if !store::settings_snapshot().auto_update || installed_dir().is_none() || crate::incognito::active() {
        return;
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(std::time::Duration::from_secs(6)).await;
        let _ = cx.update(|cx| {if store::settings_snapshot().auto_update && !crate::incognito::active(){check_now(false,cx);}});
    })
    .detach();
}

fn show_dialog(cx: &mut App) {
    if let Some(w) = cx.active_window().or_else(|| cx.windows().into_iter().next()) {
        let _ = w.update(cx, |_, window, cx| crate::ui::app::open_dialog(crate::ui::app::Dialog::Update, window, cx));
    }
}

pub fn skip(cx: &mut App) {
    if let Status::Available(r) = &cx.default_global::<Updates>().status {
        store::kv_set("update_skip", &r.tag);
    }
}

/// Downloads the new version and starts installing it. On Windows the installer
/// runs silently, replaces the app and opens it again.
pub fn install(cx: &mut App) { install_inner(cx,false); }
fn install_inner(cx: &mut App, automatic: bool) {
    let rel = match &cx.default_global::<Updates>().status {
        Status::Available(r) => r.clone(),
        _ => return,
    };
    let Some(Asset { name, url, size, sha256 }) = rel.asset.clone().filter(|_| cfg!(windows) && installed_dir().is_some()) else {
        // no installer for this platform: the release page has the downloads
        let _ = open::that(&rel.page);
        return;
    };
    set_status(Status::Downloading(rel.clone(), 0.0), cx);
    let progress = std::sync::Arc::new(parking_lot::Mutex::new(0.0f32));
    let p2 = progress.clone();
    let result: std::sync::Arc<parking_lot::Mutex<Option<Result<std::path::PathBuf>>>> = Default::default();
    let r2 = result.clone();
    std::thread::spawn(move || {
        let res = (|| -> Result<std::path::PathBuf> {
            // the app's own folder, not a predictable path in a shared temp folder
            let dir = crate::store::data_dir().join("update");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir)?;
            let path = dir.join(&name);
            let mut f = std::fs::File::create(&path)?;
            http::download_to(&url, &mut f, |done, total| {
                let total = total.unwrap_or(size).max(1);
                *p2.lock() = (done as f32 / total as f32).min(1.0);
                done <= size && (!automatic || store::settings_snapshot().auto_update)
            })
            .context("download failed")?;
            drop(f);
            if size > 0 && std::fs::metadata(&path)?.len() != size {
                anyhow::bail!("the download is incomplete");
            }
            // the installer runs only if it is exactly the file GitHub has on the release
            let Some(want) = sha256 else {
                let _ = std::fs::remove_file(&path);
                anyhow::bail!("GitHub gave no checksum for the installer. Download it from the releases page");
            };
            if file_sha256(&path)? != want {
                let _ = std::fs::remove_file(&path);
                anyhow::bail!("the download doesn't match the release's checksum");
            }
            Ok(path)
        })();
        *r2.lock() = Some(res);
    });
    cx.spawn(async move |cx| {
        let res = loop {
            cx.background_executor().timer(std::time::Duration::from_millis(250)).await;
            if let Some(r) = result.lock().take() {
                break r;
            }
            let p = *progress.lock();
            let rel2 = rel.clone();
            cx.update(|cx| set_status(Status::Downloading(rel2, p), cx));
        };
        match res {
            Ok(path) => {
                if automatic {
                    let rel2=rel.clone();
                    cx.update(|cx| {
                        set_status(Status::Ready(rel2),cx);
                        toast(cx,"Đã tải bản cập nhật BilTube. Sẽ tự cài khi không còn phát hoặc tải video.");
                    });
                    loop {
                        let decision=cx.update(|cx| {
                            if !store::settings_snapshot().auto_update { return 0; }
                            if crate::incognito::active() || !idle_for_restart(cx) { return 1; }
                            2
                        });
                        match decision {
                            0=>{let _=std::fs::remove_file(&path);cx.update(|cx|set_status(Status::Available(rel.clone()),cx));break;}
                            1=>cx.background_executor().timer(std::time::Duration::from_secs(5)).await,
                            _=>{cx.update(|cx|run_installer(&path,rel.clone(),cx));break;}
                        }
                    }
                } else { cx.update(|cx|run_installer(&path,rel,cx)); }
            }
            Err(e) => cx.update(|cx| {
                set_status(Status::Error(e.to_string()), cx);
                if !automatic || store::settings_snapshot().auto_update { toast(cx, tf!("Update failed: {0}", e)); }
            }),
        }
    })
    .detach();
}

fn idle_for_restart(cx:&App)->bool {
    let video_busy=crate::player::controller::tab_players(cx).iter().any(|p|{
        let p=p.read(cx);
        p.loading || (p.video.is_some() && !p.paused && !p.eof && p.error.is_none())
    });
    let download_busy=cx.try_global::<crate::downloads::Downloads>().is_some_and(|d|d.jobs.lock().iter().any(|j|matches!(j.status,crate::downloads::JobStatus::Queued|crate::downloads::JobStatus::Running)));
    !video_busy && !download_busy
}
fn installed_dir()->Option<std::path::PathBuf> {
    if !cfg!(windows) {return None;}
    let exe=std::env::current_exe().ok()?;
    let dir=exe.parent()?;
    if !exe.file_name()?.to_str()?.eq_ignore_ascii_case("BilTubeAurora.exe") || !dir.join("Uninstall.exe").is_file() || !dir.join("libmpv-2.dll").is_file(){return None;}
    Some(dir.to_path_buf())
}
fn installer_command(path: &std::path::Path, dir: &std::path::Path) -> std::process::Command {
    let mut command = std::process::Command::new(path);
    command.args(["/S","/BILTUBEUPDATE=1"]).arg(format!("/BILTUBEUPDATEPID={}",std::process::id()));
    // NSIS requires the unquoted /D= path as the last raw argument, including spaces.
    let mut destination = std::ffi::OsString::from("/D=");
    destination.push(dir);
    #[cfg(windows)] { use std::os::windows::process::CommandExt; command.raw_arg(destination); }
    #[cfg(not(windows))] { command.arg(destination); }
    command
}

fn run_installer(path: &std::path::Path, rel: Release, cx: &mut App) {
    let Some(dir)=installed_dir() else {set_status(Status::Error("Không tìm thấy bộ cài BilTube chính thức".into()),cx);return;};
    // Persist all tabs and history before handover.
    for player in crate::player::controller::tab_players(cx) {
        player.update(cx,|p,_|p.save_progress(true));
    }
    crate::flush_watch_history(cx);
    let mut command = installer_command(path, &dir);
    match command.spawn() {
        Ok(_) => {
            store::kv_set("update_skip", "");
            cx.quit();
        }
        Err(e) => {
            set_status(Status::Available(rel), cx);
            toast(cx, tf!("Could not start the installer: {0}", e));
        }
    }
}

