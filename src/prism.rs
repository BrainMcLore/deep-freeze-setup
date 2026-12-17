use super::*;
use std::os::windows::fs::MetadataExt;
pub const MARK: &str = "prism-migration-v1.done";
fn linked(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.file_attributes() & 0x400 != 0)
}
fn get(s: &str, k: &str) -> Option<String> {
    s.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(key, _)| *key == k)
        .map(|(_, v)| v.trim().to_owned())
}
pub fn detect(root: &Path) -> Option<PathBuf> {
    let s = fs::read_to_string(root.join("prismlauncher.cfg")).unwrap_or_default();
    let custom = root.join(get(&s, "InstanceDir").unwrap_or_default());
    for p in [
        custom.join("26.4mods"),
        root.join("instances/26.4mods"),
        root.join("26.4mods"),
        root.to_owned(),
    ] {
        for sub in ["minecraft", ".minecraft"] {
            let g = p.join(sub);
            if p.join("instance.cfg").is_file() && g.join("options.txt").is_file() {
                return Some(g);
            }
        }
    }
    None
}
pub fn find() -> Option<PathBuf> {
    let mut roots = vec![];
    if let Some(app) = std::env::var_os("APPDATA") {
        roots.push(PathBuf::from(app).join("PrismLauncher"))
    }
    if let Ok(exe) = std::env::current_exe() {
        roots.push(exe.parent()?.to_owned())
    }
    roots.iter().find_map(|p| detect(p))
}
fn profile(g: &Path, inst: &Path) -> io::Result<String> {
    let parent = g.parent().unwrap();
    let local = fs::read_to_string(parent.join("instance.cfg"))?;
    let global = parent
        .ancestors()
        .take(4)
        .find_map(|a| fs::read_to_string(a.join("prismlauncher.cfg")).ok())
        .unwrap_or_default();
    let mut out = fs::read_to_string(inst.join("instance.cfg"))?;
    for (flag, keys) in [
        ("OverrideMemory", &["MinMemAlloc", "MaxMemAlloc"][..]),
        (
            "OverrideWindow",
            &["LaunchMaximized", "MinecraftWinWidth", "MinecraftWinHeight"][..],
        ),
    ] {
        let src = if get(&local, flag).as_deref() == Some("true") {
            &local
        } else {
            &global
        };
        let vals: Vec<_> = keys
            .iter()
            .filter_map(|k| {
                let v = get(src, k)?;
                if *k == "LaunchMaximized" {
                    if v != "true" && v != "false" {
                        return None;
                    }
                } else if v.parse::<u32>().is_err() {
                    return None;
                }
                Some(format!("{k}={v}"))
            })
            .collect();
        if vals.len() == keys.len() {
            let mut lines: Vec<_> = out
                .lines()
                .filter(|l| {
                    !l.split_once('=')
                        .is_some_and(|(k, _)| k == flag || keys.contains(&k))
                })
                .map(String::from)
                .collect();
            let index = lines
                .iter()
                .position(|l| l.starts_with('[') && l != "[General]")
                .unwrap_or(lines.len());
            lines.splice(
                index..index,
                std::iter::once(format!("{flag}=true")).chain(vals),
            );
            out = lines.join("\r\n") + "\r\n";
        }
    }
    Ok(out)
}
pub(super) fn files(src: &Path, base: &Path, list: &mut Vec<PathBuf>) -> io::Result<()> {
    for e in src.join(base).read_dir()? {
        let e = e?;
        let rel = base.join(e.file_name());
        let s = rel.to_string_lossy().replace('\\', "/").to_lowercase();
        let top = s.split('/').next().unwrap();
        if linked(&e.path())
            || [
                "password",
                "account",
                "secret",
                "token",
                "credential",
                "authme",
                "autologin",
                "xaeropatreon",
                "fabric_loader_dependencies",
                "/cache/",
                "/logs/",
            ]
            .iter()
            .any(|x| s.contains(x))
        {
            continue;
        }
        if e.file_type()?.is_dir() {
            if matches!(
                top,
                "config"
                    | "xaero"
                    | "schematics"
                    | "resourcepacks"
                    | "shaderpacks"
                    | "emotes"
                    | "itemscroller"
                    | "texturepacks"
            ) {
                files(src, &rel, list)?
            }
        } else if e.file_type()?.is_file() {
            let ext = s.rsplit('.').next().unwrap();
            let ok = match top {
                "options.txt" | "optionsof.txt" | "servers.dat" => true,
                "config" | "itemscroller" | "emotes" => matches!(
                    ext,
                    "json"
                        | "json5"
                        | "cfg"
                        | "properties"
                        | "toml"
                        | "ini"
                        | "txt"
                        | "done"
                        | "yml"
                        | "yaml"
                        | "xml"
                        | "ogg"
                        | "png"
                        | "emotecraft"
                ),
                "xaero" => matches!(ext, "txt" | "zip" | "xwmc" | "json" | "dat" | "png"),
                "schematics" => matches!(ext, "schem" | "schematic" | "litematic" | "nbt" | "json"),
                "shaderpacks" | "texturepacks" | "resourcepacks" => !matches!(
                    ext,
                    "jar"
                        | "exe"
                        | "dll"
                        | "cmd"
                        | "ps1"
                        | "bat"
                        | "lnk"
                        | "vbs"
                        | "msi"
                        | "com"
                        | "scr"
                ),
                _ => false,
            };
            if ok {
                list.push(rel)
            }
        }
    }
    Ok(())
}
fn safe(root: &Path, p: &Path) -> io::Result<()> {
    let mut cur = root.to_owned();
    for c in p.components() {
        cur.push(c);
        if linked(&cur) {
            return Err(io::Error::other("Ссылка в папке назначения"));
        }
    }
    Ok(())
}
pub fn run(inst: &Path, src: &Path) -> io::Result<()> {
    if inst.join(MARK).exists() {
        return Ok(());
    }
    let game = inst.join("minecraft");
    if game.canonicalize()? == src.canonicalize()? || linked(inst) || linked(&game) {
        return Err(io::Error::other("Проверьте папку Prism"));
    }
    let mut list = vec![];
    files(src, Path::new(""), &mut list)?;
    if !list.iter().any(|p| p == Path::new("options.txt")) {
        return Err(io::Error::other("Нет options.txt"));
    }
    let bak = inst.join(format!(
        "PrismBackup-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    fs::create_dir(&bak)?;
    let mut done = Vec::<PathBuf>::new();
    let res = (|| -> io::Result<()> {
        let mut put = |rel: &Path, data: &[u8]| -> io::Result<()> {
            safe(inst, rel)?;
            let dst = inst.join(rel);
            fs::create_dir_all(dst.parent().unwrap())?;
            if dst.exists() {
                if fs::read(&dst)? == data {
                    return Ok(());
                }
                let old = bak.join(rel);
                fs::create_dir_all(old.parent().unwrap())?;
                fs::copy(&dst, old)?;
            }
            let tmp = bak.join("incoming");
            fs::write(&tmp, data)?;
            fs::rename(tmp, dst)?;
            done.push(rel.to_owned());
            Ok(())
        };
        for rel in list {
            let to = Path::new("minecraft").join(&rel);
            let dst = inst.join(&to);
            if dst.exists()
                && (rel.starts_with("config/voicewheel/voices")
                    || ((rel.starts_with("resourcepacks") || rel.starts_with("shaderpacks"))
                        && rel.extension().is_some_and(|e| e == "zip")))
            {
                continue;
            }
            let mut data = fs::read(src.join(&rel))?;
            if rel == Path::new("servers.dat") && dst.is_file() {
                let seed = fs::read(&dst)?;
                let address = SERVER;
                if !address.is_empty()
                    && seed.len() > 19
                    && data.len() > 18
                    && data[..14] == seed[..14]
                    && seed[14..18] == [0, 0, 0, 1]
                    && seed.windows(address.len()).any(|x| x == address)
                    && !data.windows(address.len()).any(|x| x == address)
                {
                    let count =
                        u32::from_be_bytes(data[14..18].try_into().unwrap()).saturating_add(1);
                    data[14..18].copy_from_slice(&count.to_be_bytes());
                    data.splice(18..18, seed[18..seed.len() - 1].iter().copied());
                }
            }
            put(&to, &data)?;
        }
        put(Path::new("instance.cfg"), profile(src, inst)?.as_bytes())?;
        put(Path::new(MARK), b"Prism 26.4mods")?;
        Ok(())
    })();
    if res.is_err() {
        for rel in done.iter().rev() {
            let old = bak.join(rel);
            let dst = inst.join(rel);
            if old.exists() {
                fs::copy(old, dst)?;
            } else {
                fs::remove_file(dst)?
            }
        }
    }
    res
}
