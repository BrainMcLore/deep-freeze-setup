#![windows_subsystem = "windows"]
use eframe::egui::{self, Color32 as C, RichText as R};
use std::{
    fs,
    io::{self, BufRead, Cursor},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{channel, Receiver, Sender},
    time::Duration,
};
mod prism;
const SERVER: &[u8] = match option_env!("DF_SERVER") {
    Some(address) => address.as_bytes(),
    None => b"example.invalid:25565",
};
const DATA: &[u8] = include_bytes!("../payload.zip");
const INST: &str = "UserData/instances/26.4mods";
const EXE: &str = "DeepFreeze.exe";
const HIDDEN: u32 = 0x08000000;
fn valid(n: &str) -> bool {
    (3..=16).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
enum Msg {
    Pct(u32),
    End(Result<bool, String>),
}
#[cfg(test)]
fn extract(dir: &Path, n: &str) -> io::Result<()> {
    fs::create_dir(dir)?;
    unpack(dir, n)
}
fn unpack(dir: &Path, n: &str) -> io::Result<()> {
    let mut zip = zip::ZipArchive::new(Cursor::new(DATA))?;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i)?;
        let p = dir.join(f.enclosed_name().ok_or(io::ErrorKind::InvalidData)?);
        fs::create_dir_all(p.parent().unwrap())?;
        io::copy(&mut f, &mut fs::File::create_new(p)?)?;
    }
    fs::create_dir_all(dir.join(INST).join("minecraft/mods"))?;
    if n.is_empty() {
        return Ok(());
    }
    fs::write(dir.join("UserData/local-player.txt"), n)
}
fn sync(dir: &Path, tx: &Sender<Msg>) -> io::Result<()> {
    let path = dir.join(INST);
    let mut child = Command::new(path.join("LocalPack.exe"))
        .arg("install")
        .current_dir(&path)
        .creation_flags(HIDDEN)
        .stdout(Stdio::piped())
        .spawn()?;
    for s in io::BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
    {
        if let Ok(p) = s.trim().parse::<u32>() {
            let _ = tx.send(Msg::Pct(8 + p.min(100) * 9 / 10));
        }
    }
    if !child.wait()?.success()
        || !path
            .join("minecraft/mods")
            .read_dir()?
            .any(|e| e.is_ok_and(|v| v.file_name().to_string_lossy().starts_with("fabric-api-")))
    {
        return Err(io::Error::other(
            "PackSync не завершил загрузку. Проверьте доступ к серверу сборки и повторите.",
        ));
    }
    Ok(())
}
mod links;
fn install(
    dir: &Path,
    n: &str,
    tx: &Sender<Msg>,
    link: bool,
    source: Option<&Path>,
) -> io::Result<bool> {
    if (!n.is_empty() && !valid(n)) || dir.exists() {
        return Err(io::Error::other("Проверьте ник и папку установки."));
    }
    let tmp = dir.with_extension(format!("stage-{}", std::process::id()));
    if tmp.exists() {
        return Err(io::Error::other(
            "Папка временной установки уже существует.",
        ));
    }
    fs::create_dir(&tmp)?;
    let result = (|| {
        unpack(&tmp, n)?;
        let _ = tx.send(Msg::Pct(8));
        sync(&tmp, tx)?;
        if let Some(g) = source {
            prism::run(&tmp.join(INST), g)?;
        }
        fs::rename(&tmp, dir)
    })();
    if result.is_err() && tmp.parent() == dir.parent() && tmp.is_dir() && !tmp.is_symlink() {
        let _ = fs::remove_dir_all(&tmp);
    }
    result?;
    Ok(link && links::install(dir))
}
fn refresh(dir: &Path) -> io::Result<()> {
    let inst = dir.join(INST);

    if fs::read(inst.join("local-edition.flag"))? != b"Deep Freeze Local" {
        return Err(io::Error::other("Неизвестная версия клиента"));
    }
    let mut zip = zip::ZipArchive::new(Cursor::new(DATA))?;
    for rel in [
        "DeepFreezeLauncher.exe",
        EXE,
        &format!("{INST}/LocalPack.exe"),
    ] {
        let dst = dir.join(rel);
        if rel == "DeepFreezeLauncher.exe" && dst.is_file() {
            continue;
        }
        let mut item = zip.by_name(rel)?;
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut item, &mut bytes)?;
        if dst.is_file() && fs::read(&dst)? == bytes {
            continue;
        }
        let tmp = inst.join(format!("pack-{}.tmp", std::process::id()));
        let mut f = fs::File::create_new(&tmp)?;
        std::io::Write::write_all(&mut f, &bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, dst)?;
    }
    Ok(())
}
struct Ui {
    source: Option<PathBuf>,
    migrate: bool,
    msa: bool,
    lake: egui::TextureHandle,
    cat: egui::TextureHandle,
    dir: PathBuf,
    name: String,
    rx: Option<Receiver<Msg>>,
    pct: u32,
    error: String,
    ready: bool,
    link: bool,
}
impl eframe::App for Ui {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let mut end = None;
        if let Some(rx) = &self.rx {
            ctx.request_repaint_after(Duration::from_millis(100));
            while let Ok(m) = rx.try_recv() {
                match m {
                    Msg::Pct(p) => self.pct = p,
                    Msg::End(r) => end = Some(r),
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        if let Some(r) = end {
            self.rx = None;
            match r {
                Ok(l) => {
                    self.ready = true;
                    self.link = l;
                    if !l {
                        self.error =
                            "Не удалось создать оба ярлыка. Нажмите кнопку ниже для повтора."
                                .into();
                    }
                }
                Err(e) => self.error = e,
            }
        }
        self.draw(ctx);
    }
}
include!("design.rs");
fn main() -> eframe::Result {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA"))
        .join("DeepFreezeLocal");
    let ready = (dir.join(EXE).is_file() || dir.join("DeepFreezeLocal.exe").is_file())
        && dir.join(INST).join("local-edition.flag").is_file();
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(egui::IconData {
                rgba: image::load_from_memory(include_bytes!("../cat.png"))
                    .unwrap()
                    .to_rgba8()
                    .into_raw(),
                width: 64,
                height: 64,
            })
            .with_inner_size([900., 546.])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Deep Freeze   /   Установка",
        opts,
        Box::new(move |cc| {
            Ok(Box::new(Ui {
                source: prism::find(),
                migrate: !dir.join(INST).join("minecraft/options.txt").exists(),
                msa: false,
                lake: load(&cc.egui_ctx, "lake", include_bytes!("../lake.png")),
                cat: load(&cc.egui_ctx, "cat", include_bytes!("../cat.png")),
                dir,
                ready,
                link: false,
                name: String::new(),
                pct: 0,
                error: String::new(),
                rx: None,
            }))
        }),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        for n in ["ab", "../abc", "a b", "имя", "abcdefghijklmnopq"] {
            assert!(!valid(n))
        }
        assert!(valid("Friend_01"))
    }
    #[test]
    fn isolated() {
        let p = std::env::temp_dir().join(format!("df-qa-{}", std::process::id()));
        extract(&p, "TestFreeze").unwrap();
        assert!(p.join(EXE).is_file());
        let client = p.join(INST).join("LocalPack.exe");
        let known = fs::read(&client).unwrap();
        fs::write(&client, b"old").unwrap();
        refresh(&p).unwrap();
        assert_eq!(fs::read(&client).unwrap(), known);
        refresh(&p).unwrap();
        assert!(!p.join("UserData/accounts.dpapi").exists());
        assert!(extract(&p, "Other").is_err());
        assert_eq!(
            fs::read_to_string(p.join("UserData/local-player.txt")).unwrap(),
            "TestFreeze"
        );
        println!("{}", p.display());
    }
}
#[cfg(test)]
#[test]
fn microsoft_first_run() {
    let p = std::env::temp_dir().join(format!("df-msa-{}", std::process::id()));
    extract(&p, "").unwrap();
    assert!(!p.join("UserData/local-player.txt").exists());
    assert!(!p.join("UserData/accounts.dpapi").exists());
    let server = fs::read(p.join(INST).join("minecraft/servers.dat")).unwrap();
    assert_eq!(&server[14..18], &[0, 0, 0, 1]);
    assert!(server.windows(11).any(|s| s == b"Deep Freeze"));
    assert!(server.windows(SERVER.len()).any(|s| s == SERVER));
    println!("MSA {}", p.display());
}

#[cfg(test)]
#[test]
fn prism_fixture() {
    let root = std::env::temp_dir().join(format!("df-prism-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let old = root.join("instances/26.4mods");
    let g = old.join(".minecraft");
    fs::create_dir_all(g.join("config")).unwrap();
    fs::write(
        old.join("instance.cfg"),
        "OverrideMemory=true\nMaxMemAlloc=8192\nMinMemAlloc=512\nPreLaunchCommand=unsafe\n",
    )
    .unwrap();
    for name in [
        "config/demo.json",
        "config/password.txt",
        "config/token.json",
        "options.txt",
        "command_history.txt",
    ] {
        fs::write(g.join(name), "original").unwrap()
    }
    let dest = root.join("new");
    extract(&dest, "").unwrap();
    let inst = dest.join(INST);
    let dst = inst.join("minecraft/options.txt");
    fs::write(&dst, "before").unwrap();
    let src = prism::detect(&root).unwrap();
    let mut empty = fs::read(inst.join("minecraft/servers.dat")).unwrap();
    empty.truncate(18);
    empty[17] = 0;
    empty.push(0);
    fs::write(g.join("servers.dat"), empty).unwrap();
    prism::run(&inst, &src).unwrap();
    assert_eq!(fs::read_to_string(&dst).unwrap(), "original");
    let b = inst
        .read_dir()
        .unwrap()
        .flatten()
        .find(|e| e.file_name().to_string_lossy().starts_with("PrismBackup-"))
        .unwrap();
    assert_eq!(
        fs::read_to_string(b.path().join("minecraft/options.txt")).unwrap(),
        "before"
    );
    assert!(inst.join("minecraft/config/demo.json").exists());
    for name in [
        "config/password.txt",
        "config/token.json",
        "command_history.txt",
    ] {
        assert!(!inst.join("minecraft").join(name).exists())
    }
    let cfg = fs::read_to_string(inst.join("instance.cfg")).unwrap();
    assert!(
        cfg.contains("MaxMemAlloc=8192")
            && cfg.contains("LocalPack.exe")
            && !cfg.contains("unsafe")
    );
    assert_eq!(fs::read(inst.join("minecraft/servers.dat")).unwrap()[17], 1);
    fs::write(&dst, "new").unwrap();
    prism::run(&inst, &src).unwrap();
    assert_eq!(fs::read_to_string(&dst).unwrap(), "new");
    assert_eq!(
        fs::read_to_string(g.join("options.txt")).unwrap(),
        "original"
    );
}
