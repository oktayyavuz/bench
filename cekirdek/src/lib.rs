//! Bench çekirdeği: projeleri bulur, türünü ve sunucusunu anlar, ayarını saklar, pencerelerin yerini hesaplar.
use serde_json::{Map, Value, json};
use std::{collections::HashMap, env, fs, path::{Path, PathBuf}, process::{Command, Stdio}, thread, time::UNIX_EPOCH};

pub fn ev() -> PathBuf { PathBuf::from(env::var_os("HOME").unwrap_or_default()) }
fn klasor(d: &str, y: &str) -> PathBuf { env::var_os(d).map(PathBuf::from).unwrap_or_else(|| ev().join(y)) }
pub fn cikti(k: &str, a: &[&str]) -> String { Command::new(k).args(a).env("LC_ALL", "C").stdin(Stdio::null()).stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default() }
pub fn var(k: &str) -> bool { env::var_os("PATH").is_some_and(|p| env::split_paths(&p).any(|d| d.join(k).is_file())) }

// --- Ayar ---
fn dosya() -> PathBuf { klasor("XDG_CONFIG_HOME", ".config").join("bench/ayar.json") }
pub fn ayar() -> Value {
    let mut v: Value = fs::read_to_string(dosya()).ok().and_then(|s| serde_json::from_str(&s).ok()).filter(Value::is_object).unwrap_or(json!({}));
    if !v["proje"].is_object() { v["proje"] = json!({}); }
    if v["kok"].as_array().is_none_or(Vec::is_empty) { v["kok"] = ["Masaüstü/Projects", "Desktop/Projects", "Projects", "Projeler", "projects", "code", "dev", "src"].iter().map(|k| ev().join(k)).filter(|k| k.is_dir()).take(1).map(|k| json!(k)).collect(); }
    v
}
pub fn ayar_yaz(v: &Value) -> Result<(), String> {
    let y = dosya(); let g = y.with_extension("yeni");
    fs::create_dir_all(y.parent().unwrap()).and_then(|_| fs::write(&g, format!("{v:#}"))).and_then(|_| fs::rename(&g, &y)).map_err(|e| format!("Ayar kaydedilemedi: {e}"))
}

// --- Projeyi tanıma ---
fn paket(y: &Path) -> Option<Value> { serde_json::from_str(&fs::read_to_string(y.join("package.json")).ok()?).ok() }
/// Geliştirme komutundaki sabit kapı; yoksa çatının kendi varsayılanı
pub fn kapi(betik: &str) -> Option<u16> {
    let k: Vec<&str> = betik.split_whitespace().collect();
    for (i, x) in k.iter().enumerate() {
        if let Some(n) = x.strip_prefix("--port=").or(x.strip_prefix("PORT=")) { return n.parse().ok(); }
        if ["-p", "--port"].contains(x) { return k.get(i + 1)?.parse().ok(); }
    }
    ["next", "nuxt", "remix"].iter().any(|c| k.contains(c)).then_some(3000).or_else(|| k.contains(&"vite").then_some(5173)).or_else(|| k.contains(&"astro").then_some(4321))
}
fn sunucu(y: &Path) -> Option<Value> {
    let bak = |d: &Path| { let p = paket(d)?; let b = ["dev", "start:dev", "develop"].into_iter().find(|b| p["scripts"][b].is_string())?; let yon = if d.join("pnpm-lock.yaml").exists() { "pnpm" } else if d.join("bun.lockb").exists() || d.join("bun.lock").exists() { "bun" } else if d.join("yarn.lock").exists() { "yarn" } else { "npm" }; Some(json!({ "yer": d, "komut": format!("{yon} run {b}"), "kapi": kapi(p["scripts"][b].as_str()?) })) };
    bak(y).or_else(|| { let mut l: Vec<_> = fs::read_dir(y).ok()?.flatten().map(|d| d.path()).filter(|d| d.is_dir() && !d.file_name().is_some_and(|n| n == "node_modules" || n.to_string_lossy().starts_with('.'))).collect(); l.sort(); l.iter().find_map(|d| bak(d)) })
}
fn turu(y: &Path) -> Option<&'static str> {
    let p = paket(y).unwrap_or_default(); let var = |a: &str| !p["dependencies"][a].is_null() || !p["devDependencies"][a].is_null();
    Some(if var("next") { "Next.js" } else if var("electron") { "Electron" } else if var("expo") || var("react-native") { "React Native" } else if var("astro") { "Astro" } else if var("vue") { "Vue" } else if var("svelte") { "Svelte" } else if var("vite") { "Vite" }
        else if y.join("Cargo.toml").exists() { "Rust" } else if p.is_object() { "Node.js" } else if y.join("go.mod").exists() { "Go" } else if y.join("pyproject.toml").exists() || y.join("requirements.txt").exists() { "Python" } else if y.join("pubspec.yaml").exists() { "Flutter" } else if y.join("CMakeLists.txt").exists() { "C++" } else if y.join("index.html").exists() { "Web sayfası" } else if y.join(".git").exists() { "Git deposu" } else { return None })
}
/// Projenin kendi simgesi; yoksa boş
fn simge(y: &Path, ad: &str) -> String {
    let k = ad.to_lowercase();
    [format!("simge/{k}.png"), format!("simge/{k}.svg"), "public/favicon.svg".into(), "app/icon.png".into(), "app/icon.svg".into(), "src/app/icon.png".into(), "src/app/icon.svg".into(), "public/logo.svg".into(), "public/logo.png".into(), "public/icon.png".into(), "public/favicon.png".into(), "assets/icon.png".into(), "build/icon.png".into(), "public/favicon.ico".into(), "app/favicon.ico".into(), "src/app/favicon.ico".into()]
        .iter().map(|d| y.join(d)).find(|d| d.is_file()).or_else(|| { let mut l: Vec<_> = fs::read_dir(y.join("simge")).ok()?.flatten().map(|d| d.path()).filter(|d| d.extension().is_some_and(|u| u == "svg" || u == "png")).collect(); l.sort_by_key(|d| d.as_os_str().len()); l.into_iter().next() }).map(|d| d.to_string_lossy().into()).unwrap_or_default()
}
fn zaman(y: &Path) -> i64 {
    let t = |y: &Path| fs::metadata(y).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
    let ic = fs::read_dir(y).into_iter().flatten().flatten().filter(|d| !["node_modules", "target", ".next", "dist"].contains(&d.file_name().to_string_lossy().as_ref())).map(|d| t(&d.path())).max().unwrap_or(0);
    ic.max(t(&y.join(".git/index"))).max(t(&y.join(".git/logs/HEAD")))
}
/// systemd birim adında kullanılabilen kısa ad
pub fn kisa(y: &Path) -> String { let mut h = 5381u32; for b in y.to_string_lossy().bytes() { h = h.wrapping_mul(33) ^ b as u32; } let a: String = y.file_name().unwrap_or_default().to_string_lossy().to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).take(20).collect(); format!("bench-{a}-{h:08x}") }
pub fn projeler() -> Vec<Value> {
    let a = ayar(); let mut l = vec![];
    for k in a["kok"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        for d in fs::read_dir(k).into_iter().flatten().flatten() {
            let (y, ad) = (d.path(), d.file_name().to_string_lossy().into_owned()); if ad.starts_with('.') || !y.is_dir() { continue; }
            let Some(t) = turu(&y) else { continue };
            l.push(json!({ "yol": y, "ad": ad, "tur": t, "simge": simge(&y, &ad), "zaman": zaman(&y), "birim": kisa(&y) }));
        }
    }
    l.sort_by_key(|p| -p["zaman"].as_i64().unwrap_or(0)); l
}
/// Seçilen projenin ayrıntısı: git durumu, sunucu, kayıtlı ayar
pub fn ayrinti(yol: &str) -> Value {
    let y = Path::new(yol); let g = |a: &[&str]| { let mut k = vec!["--no-optional-locks", "-C", yol]; k.extend(a); cikti("git", &k) };
    let git = if y.join(".git").exists() { let s = g(&["status", "--porcelain=v1", "-b"]); let (dal, n) = durum_oku(&s); json!({ "dal": dal, "degisen": n, "son": g(&["log", "-1", "--format=%s"]).trim(), "zaman": g(&["log", "-1", "--format=%ct"]).trim().parse::<i64>().unwrap_or(0) }) } else { Value::Null };
    json!({ "yol": yol, "git": git, "sunucu": sunucu(y), "ayar": proje_ayari(&ayar(), yol, sunucu(y).is_some()) })
}
pub fn durum_oku(s: &str) -> (String, usize) {
    let b = s.lines().next().and_then(|x| x.strip_prefix("## ")).unwrap_or(""); let b = b.strip_prefix("No commits yet on ").unwrap_or(b);
    (b.split("...").next().unwrap_or("").split(' ').next().unwrap_or("").into(), s.lines().filter(|x| !x.starts_with("##")).count())
}
pub fn proje_ayari(a: &Value, yol: &str, sunucu: bool) -> Value {
    let k = &a["proje"][yol]; let b = |ad: &str, y: bool| k[ad].as_bool().unwrap_or(y);
    json!({ "editor": b("editor", true), "terminal": b("terminal", true), "sunucu": b("sunucu", true) && sunucu, "tarayici": b("tarayici", true) && sunucu, "ayri": b("ayri", false), "komut": k["komut"].as_str().unwrap_or(""), "yer": if k["yer"].is_object() { k["yer"].clone() } else { json!({}) } })
}

// --- Yerleşim ---
/// Her parçanın ekranın yüzdesi olarak yeri: x, y, genişlik, yükseklik. Kaydedilen yer varsa o geçerli.
pub fn yerlesim(p: &[&str], yer: &Value) -> Map<String, Value> {
    let mut o = Map::new(); let (e, t, b) = (p.contains(&"editor"), p.contains(&"terminal"), p.contains(&"tarayici"));
    let mut k = |a: &str, d: [f64; 4]| { let s = &yer[a]; o.insert(a.into(), if s.as_array().is_some_and(|l| l.len() == 4 && l.iter().all(Value::is_number)) { s.clone() } else { json!(d) }); };
    match (e, t, b) {
        (true, true, true) => { k("editor", [0.0, 0.0, 0.56, 1.0]); k("tarayici", [0.56, 0.0, 0.44, 0.62]); k("terminal", [0.56, 0.62, 0.44, 0.38]); }
        (true, true, false) => { k("editor", [0.0, 0.0, 0.62, 1.0]); k("terminal", [0.62, 0.0, 0.38, 1.0]); }
        (true, false, true) => { k("editor", [0.0, 0.0, 0.54, 1.0]); k("tarayici", [0.54, 0.0, 0.46, 1.0]); }
        (false, true, true) => { k("tarayici", [0.0, 0.0, 0.62, 1.0]); k("terminal", [0.62, 0.0, 0.38, 1.0]); }
        _ => for a in p { k(a, [0.0, 0.0, 1.0, 1.0]); }
    }
    o
}

// --- Çalışan sunucular ---
/// `ss -ltnpH` çıktısından (kapı, süreç no)
pub fn ss_oku(m: &str) -> Vec<(u16, u32)> { m.lines().filter_map(|s| { let k: Vec<&str> = s.split_whitespace().collect(); Some((k.get(3)?.rsplit(':').next()?.parse().ok()?, s.split("pid=").nth(1)?.split([',', ')']).next()?.parse().ok()?)) }).collect() }
/// Proje klasörü → dinlenen kapılar. Bench'in açmadığı sunucular da görünür.
pub fn calisanlar(yollar: &[String]) -> HashMap<String, Vec<u16>> {
    let mut o: HashMap<String, Vec<u16>> = HashMap::new();
    for (k, p) in ss_oku(&cikti("ss", &["-ltnpH"])) {
        let Ok(c) = fs::read_link(format!("/proc/{p}/cwd")) else { continue };
        if let Some(y) = yollar.iter().filter(|y| c.starts_with(y)).max_by_key(|y| y.len()) { let l = o.entry(y.clone()).or_default(); if !l.contains(&k) { l.push(k); l.sort(); } }
    }
    o
}
/// Sunucu günlüğündeki ilk yerel adres
pub fn adres(m: &str) -> Option<String> {
    let i = ["http://localhost:", "http://127.0.0.1:", "https://localhost:", "http://0.0.0.0:"].iter().filter_map(|a| m.find(a)).min()?;
    let s: String = m[i..].chars().take_while(|c| c.is_ascii_alphanumeric() || ":/.-_".contains(*c)).collect(); Some(s.replace("0.0.0.0", "localhost").trim_end_matches(['.', '/']).into())
}
/// Renk kodlarını atar
pub fn sade(s: &str) -> String { let mut o = String::new(); let mut c = s.chars().peekable(); while let Some(x) = c.next() { if x == '\u{1b}' { if c.next_if_eq(&'[').is_some() { for y in c.by_ref() { if y.is_ascii_alphabetic() { break; } } } } else if x != '\r' { o.push(x); } } o }
pub fn gunluk(birim: &str, n: &str) -> String {
    let no = cikti("systemctl", &["--user", "show", "-P", "InvocationID", birim]); let no = no.trim().to_string(); if no.is_empty() { return String::new(); }
    sade(&cikti("journalctl", &["--user", "-o", "cat", "--no-pager", "-n", n, &format!("_SYSTEMD_INVOCATION_ID={no}")]))
}
pub fn sunucu_acik(birim: &str) -> bool { cikti("systemctl", &["--user", "is-active", birim]).trim() == "active" }
/// Kapı cevap verene kadar bekler
pub fn bekle(kapi: u16, sn: u64) -> bool { for _ in 0..sn * 5 { if ["127.0.0.1", "::1"].iter().any(|a| std::net::TcpStream::connect_timeout(&std::net::SocketAddr::new(a.parse().unwrap(), kapi), std::time::Duration::from_millis(150)).is_ok()) { return true; } thread::sleep(std::time::Duration::from_millis(200)); } false }

#[cfg(test)]
mod testler {
    use super::*;
    #[test]
    fn kapilar() { assert_eq!([kapi("next dev -p 3210"), kapi("vite --port 5820 --strictPort"), kapi("next dev"), kapi("vite"), kapi("node x.mjs"), kapi("PORT=80 node a")], [Some(3210), Some(5820), Some(3000), Some(5173), None, Some(80)]); }
    #[test]
    fn ciktilar() {
        assert_eq!(durum_oku("## ana...origin/ana [ahead 1]\n M a\n?? b"), ("ana".into(), 2)); assert_eq!(durum_oku("## No commits yet on main"), ("main".into(), 0));
        assert_eq!(ss_oku("LISTEN 0 511 *:3000 *:* users:((\"next-server\",pid=42,fd=22))\nLISTEN 0 5 0.0.0.0:80 0.0.0.0:*"), vec![(3000, 42)]);
        assert_eq!(adres(&sade("  \u{1b}[32m➜\u{1b}[39m  Local:   \u{1b}[36mhttp://localhost:\u{1b}[1m5173\u{1b}[22m/\u{1b}[39m")), Some("http://localhost:5173".into())); assert_eq!(adres("yok"), None);
    }
    #[test]
    fn yerler() {
        let y = yerlesim(&["editor", "terminal", "tarayici"], &json!({ "terminal": [0, 0.5, 1, 0.5] })); assert_eq!((y.len(), &y["terminal"]), (3, &json!([0, 0.5, 1, 0.5])));
        assert_eq!(yerlesim(&["terminal"], &json!({}))["terminal"], json!([0.0, 0.0, 1.0, 1.0]));
        let a = proje_ayari(&json!({ "proje": { "/a": { "tarayici": true, "terminal": false } } }), "/a", false); assert_eq!((&a["tarayici"], &a["terminal"], &a["editor"]), (&json!(false), &json!(false), &json!(true)));
        assert_ne!(kisa(Path::new("/a/Tal")), kisa(Path::new("/b/Tal")));
    }
}
