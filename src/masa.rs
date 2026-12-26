//! Bir projenin masasını açar, kapatır, sunucusunu yönetir.
use crate::{kopru::yay, kwin};
use bench_cekirdek as c;
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf, process::{Command, Stdio}, sync::Mutex, thread, time::{Duration, Instant}};

const EDITORLER: [(&str, &str); 7] = [("code", "VS Code"), ("codium", "VSCodium"), ("cursor", "Cursor"), ("antigravity", "Antigravity"), ("zeditor", "Zed"), ("zed", "Zed"), ("kate", "Kate")];
const TERMINALLER: [&str; 5] = ["konsole", "kitty", "ghostty", "alacritty", "foot"];
pub fn editorler() -> Value { EDITORLER.iter().filter(|(k, _)| c::var(k)).map(|(k, a)| json!({ "k": k, "ad": a })).collect() }
fn editor(a: &Value) -> Option<String> { a["editor"].as_str().filter(|k| c::var(k)).map(str::to_string).or_else(|| EDITORLER.iter().find(|(k, _)| c::var(k)).map(|x| x.0.into())) }

// Açılan pencereler oturum boyunca hatırlanır; Bench kapanıp açılsa da masa kapatılabilir.
static ACIK: Mutex<()> = Mutex::new(());
fn dosya() -> PathBuf { PathBuf::from(env::var_os("XDG_RUNTIME_DIR").unwrap_or_else(|| "/tmp".into())).join("bench-acik.json") }
fn acik_oku() -> Value { fs::read_to_string(dosya()).ok().and_then(|s| serde_json::from_str(&s).ok()).filter(Value::is_object).unwrap_or(json!({})) }
fn acik_degis(f: impl FnOnce(&mut Value)) { let _k = ACIK.lock(); let mut v = acik_oku(); f(&mut v); let _ = fs::write(dosya(), v.to_string()); }
fn nolar(yol: &str) -> Vec<(String, String)> { acik_oku()[yol].as_object().into_iter().flatten().filter_map(|(a, n)| Some((a.clone(), n.as_str()?.to_string()))).collect() }

/// Pencere, Bench kapansa da yaşayan ayrı bir birimde açılır.
fn baslat(yer: &str, k: &[&str]) { let _ = Command::new("systemd-run").args(["--user", "--scope", "--slice=app.slice", "-q", "--"]).args(k).current_dir(yer).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn(); }
fn tirnak(s: &str) -> String { format!("'{}'", s.replace('\'', "'\\''")) }
fn terminal_ac(yol: &str, komut: &str) {
    let Some(t) = TERMINALLER.into_iter().find(|t| c::var(t)) else { return };
    let kabuk = env::var("SHELL").unwrap_or("/bin/sh".into()); let ic = format!("{komut}; exec {}", tirnak(&kabuk));
    let mut k = vec![t]; if t == "konsole" { k.extend(["--separate", "--workdir", yol]); }
    if !komut.trim().is_empty() { if ["konsole", "alacritty", "ghostty"].contains(&t) { k.push("-e"); } k.extend([kabuk.as_str(), "-ic", &ic]); }
    baslat(yol, &k);
}
pub fn sunucu_baslat(p: &Value) -> Result<(), String> {
    let (birim, s) = (p["birim"].as_str().unwrap_or(""), &p["sunucu"]); if c::sunucu_acik(birim) { return Ok(()); }
    let _ = Command::new("systemctl").args(["--user", "reset-failed", birim]).stderr(Stdio::null()).status();
    let o = Command::new("systemd-run").args(["--user", "-q", "--collect", "--slice=app.slice", &format!("--unit={birim}"), &format!("--working-directory={}", s["yer"].as_str().unwrap_or("")), "-E", &format!("PATH={}", env::var("PATH").unwrap_or_default()), "-E", "BROWSER=none", "sh", "-c", s["komut"].as_str().unwrap_or("")]).stdin(Stdio::null()).output();
    if o.is_ok_and(|o| o.status.success()) { Ok(()) } else { Err("Sunucu başlatılamadı.".into()) }
}
pub fn sunucu_durdur(birim: &str) { let _ = Command::new("systemctl").args(["--user", "stop", birim]).stderr(Stdio::null()).status(); }

/// Sunucunun cevap verdiği adres; açılmadan düşerse hata
fn adres_bekle(p: &Value) -> Result<String, String> {
    let birim = p["birim"].as_str().unwrap_or(""); let t = Instant::now();
    while t.elapsed() < Duration::from_secs(60) {
        if let Some(a) = c::adres(&c::gunluk(birim, "80")) { let k = a.rsplit(':').next().and_then(|k| k.split('/').next()?.parse().ok()).unwrap_or(80); c::bekle(k, 20); return Ok(a); }
        if !c::sunucu_acik(birim) { return Err("Sunucu kapandı. Nedeni aşağıdaki günlükte.".into()); }
        // Adres yazmayan sunucular için bilinen kapıya bakılır.
        if let Some(k) = p["sunucu"]["kapi"].as_u64() && t.elapsed() > Duration::from_secs(6) && c::bekle(k as u16, 1) { return Ok(format!("http://localhost:{k}")); }
        thread::sleep(Duration::from_millis(300));
    }
    Err("Sunucu bir dakikada açılmadı.".into())
}
pub fn ac(p: Value) {
    thread::spawn(move || {
        let (yol, ad) = (p["yol"].as_str().unwrap_or("").to_string(), p["ad"].as_str().unwrap_or("").to_string()); let a = &p["ayar"]; let ister = |k: &str| a[k] == true;
        let var = yasayan(&yol); let ayar = c::ayar();
        let acilacak: Vec<&str> = ["editor", "terminal", "tarayici"].into_iter().filter(|k| ister(k) && !var.iter().any(|(b, _)| b == k)).collect();
        if acilacak.is_empty() && !var.is_empty() { kwin::one_getir(&var.into_iter().map(|x| x.1).collect::<Vec<_>>()); return yay(json!({ "o": "acildi", "yol": yol })); }
        let hepsi: Vec<&str> = ["editor", "terminal", "tarayici"].into_iter().filter(|k| ister(k)).collect();
        let yer: Value = c::yerlesim(&hepsi, &a["yer"]).into_iter().filter(|(k, _)| acilacak.contains(&k.as_str())).collect::<serde_json::Map<_, _>>().into();
        let b = kwin::yerlestirici(&yer, ister("ayri").then_some(ad.as_str())); if let Some(b) = &b { b.bekle(Duration::from_secs(2)); }
        let mut hata = None;
        if ister("sunucu") && let Err(e) = sunucu_baslat(&p) { hata = Some(e); }
        if acilacak.contains(&"editor") { match editor(&ayar) { Some(e) => { let mut k = vec![e.as_str()]; if e != "kate" { k.push("--new-window"); } k.push(&yol); baslat(&yol, &k) } None => hata = Some("Editör bulunamadı.".into()) } }
        if acilacak.contains(&"terminal") { terminal_ac(&yol, a["komut"].as_str().unwrap_or("")); }
        let topla = |sn: u64, kac: usize| { let t = Instant::now(); let mut n = 0; while let Some(b) = &b && n < kac && t.elapsed() < Duration::from_secs(sn) { if let Some(v) = b.bekle(Duration::from_millis(400)) && let (Some(k), Some(no)) = (v["parca"].as_str(), v["no"].as_str()) { n += 1; let (k, no, y) = (k.to_string(), no.to_string(), yol.clone()); acik_degis(move |v| v[y][k] = json!(no)); } } };
        // Editör ve terminal yerleşmeden tarayıcı açılmaz; yoksa pencereler karışabilir.
        topla(12, acilacak.iter().filter(|k| **k != "tarayici").count()); yay(json!({ "o": "acildi", "yol": yol }));
        if acilacak.contains(&"tarayici") && hata.is_none() {
            match adres_bekle(&p) { Ok(u) => { baslat(&yol, &["xdg-open", &u]); topla(6, 1); } Err(e) => hata = Some(e) }
        }
        yay(json!({ "o": "acildi", "yol": yol, "hata": hata, "son": true }));
    });
}
/// Projenin hâlâ açık olan pencereleri
fn yasayan(yol: &str) -> Vec<(String, String)> { let l = nolar(yol); if l.is_empty() { return l; } let v = kwin::yerleri(&l.iter().map(|x| x.1.clone()).collect::<Vec<_>>()); l.into_iter().filter(|x| !v[&x.1].is_null()).collect() }
pub fn kapat(p: Value) {
    thread::spawn(move || {
        let yol = p["yol"].as_str().unwrap_or(""); let l: Vec<String> = nolar(yol).into_iter().map(|x| x.1).collect();
        kwin::kapat(&l, (p["ayar"]["ayri"] == true).then(|| p["ad"].as_str().unwrap_or(""))); sunucu_durdur(p["birim"].as_str().unwrap_or("")); acik_degis(|v| { v.as_object_mut().unwrap().remove(yol); });
        yay(json!({ "o": "kapandi", "yol": yol }));
    });
}
/// Pencerelerin şu anki yeri, projenin kalıcı yerleşimi olur.
pub fn yer_sakla(yol: &str) -> Value {
    let l = nolar(yol); let v = kwin::yerleri(&l.iter().map(|x| x.1.clone()).collect::<Vec<_>>());
    l.into_iter().filter(|(_, n)| v[n].is_array()).map(|(k, n)| (k, v[&n].clone())).collect::<serde_json::Map<_, _>>().into()
}
/// Arayüzün düzenli sorduğu canlı durum
pub fn durum(yollar: &[String], secili: &str, birim: &str) -> Value {
    json!({ "calisan": c::calisanlar(yollar), "pencere": yasayan(secili).into_iter().map(|x| x.0).collect::<Vec<_>>(), "sunucu": !birim.is_empty() && c::sunucu_acik(birim), "gunluk": if birim.is_empty() { String::new() } else { c::gunluk(birim, "60") } })
}
