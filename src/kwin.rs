//! KWin betikleri: açılan pencereleri yerine koyar, yerlerini okur, kapatır.
use serde_json::{Value, json};
use std::{collections::HashMap, env, fs, path::PathBuf, sync::{Mutex, OnceLock, mpsc}, time::Duration};
use zbus::{block_on, connection::{self, Connection}};

const ADRES: &str = "io.github.oktayyavuz.bench";
static BEKLEYEN: Mutex<Option<HashMap<String, mpsc::Sender<Value>>>> = Mutex::new(None);
struct Kulak;
#[zbus::interface(name = "io.github.oktayyavuz.bench.Kulak")]
impl Kulak { fn bildir(&self, no: String, v: String) { if let Some(g) = BEKLEYEN.lock().unwrap().as_ref().and_then(|b| b.get(&no)) { let _ = g.send(serde_json::from_str(&v).unwrap_or(Value::Null)); } } }
fn hat() -> Option<&'static Connection> {
    static H: OnceLock<Option<Connection>> = OnceLock::new();
    H.get_or_init(|| block_on(async { connection::Builder::session().name(ADRES).serve_at("/kulak", Kulak).build().await }).map_err(|e| eprintln!("bench: D-Bus: {e}")).ok()).as_ref()
}
pub struct Betik { ad: String, yol: PathBuf, al: mpsc::Receiver<Value> }
impl Betik {
    /// Betikte `soyle(nesne)` ile yollanan haberler `bekle` ile alınır.
    pub fn yukle(m: &str) -> Option<Betik> {
        static NO: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let ad = format!("bench-{}-{}", std::process::id(), NO.fetch_add(1, std::sync::atomic::Ordering::SeqCst)); let h = hat()?; let (g, al) = mpsc::channel();
        BEKLEYEN.lock().unwrap().get_or_insert_default().insert(ad.clone(), g);
        let yol = PathBuf::from(env::var_os("XDG_RUNTIME_DIR").unwrap_or_else(|| "/tmp".into())).join(format!("{ad}.js"));
        fs::write(&yol, format!("const soyle = v => callDBus('{ADRES}', '/kulak', '{ADRES}.Kulak', 'Bildir', '{ad}', JSON.stringify(v));\n{m}")).ok()?;
        let b = Betik { ad, yol, al }; let y = b.yol.to_string_lossy().into_owned();
        let no: i32 = block_on(h.call_method(Some("org.kde.KWin"), "/Scripting", Some("org.kde.kwin.Scripting"), "loadScript", &(y.as_str(), b.ad.as_str()))).ok()?.body().deserialize().ok()?;
        block_on(h.call_method(Some("org.kde.KWin"), format!("/Scripting/Script{no}").as_str(), Some("org.kde.kwin.Script"), "run", &())).ok()?; Some(b)
    }
    pub fn bekle(&self, s: Duration) -> Option<Value> { self.al.recv_timeout(s).ok() }
}
impl Drop for Betik {
    fn drop(&mut self) {
        if let Some(h) = hat() { let _ = block_on(h.call_method(Some("org.kde.KWin"), "/Scripting", Some("org.kde.kwin.Scripting"), "unloadScript", &(self.ad.as_str(),))); }
        if let Some(b) = BEKLEYEN.lock().unwrap().as_mut() { b.remove(&self.ad); } let _ = fs::remove_file(&self.yol);
    }
}
const ORTAK: &str = "
const no = w => String(w.internalId);
const alan = w => workspace.clientArea(KWin.MaximizeArea, w);
function koy(w, r) {
    const a = alan(w), b = 4;
    w.setMaximize(false, false); if (w.fullScreen) w.fullScreen = false;
    w.frameGeometry = { x: Math.round(a.x + r[0] * a.width) + (r[0] > 0 ? b : 0), y: Math.round(a.y + r[1] * a.height) + (r[1] > 0 ? b : 0), width: Math.round(r[2] * a.width) - (r[0] > 0 ? b : 0), height: Math.round(r[3] * a.height) - (r[1] > 0 ? b : 0) };
}
";
/// Açılacak pencereleri bekleyen betik. Her yerleşen pencere için {parca, no} yollar.
pub fn yerlestirici(yer: &Value, ayri: Option<&str>) -> Option<Betik> {
    Betik::yukle(&format!("{ORTAK}
const YER = {yer}, MASA = {masa};
const EDITOR = /code|codium|cursor|antigravity|zed|kate|kwrite|sublime|jetbrains/i, TERMINAL = /konsole|kitty|ghostty|alacritty|foot|terminal/i;
const bitti = {{}};
let masa = null;
if (MASA) {{ masa = workspace.desktops.find(d => d.name === MASA); if (!masa) {{ workspace.createDesktop(workspace.desktops.length, MASA); masa = workspace.desktops[workspace.desktops.length - 1]; }} workspace.currentDesktop = masa; }}
function tur(w) {{ const s = String(w.desktopFileName || w.resourceClass); return EDITOR.test(s) ? 'editor' : TERMINAL.test(s) ? 'terminal' : 'tarayici'; }}
function bak(w) {{
    if (!w || !w.normalWindow || w.transient || /io.github.oktayyavuz/.test(w.desktopFileName)) return;
    const t = tur(w); if (!YER[t] || bitti[t]) return;
    bitti[t] = true; if (masa) w.desktops = [masa]; koy(w, YER[t]); soyle({{ parca: t, no: no(w) }});
    // Bazı programlar açılırken kendi eski boyutuna döner; bir kez daha yerine konur.
    let kez = 0; const f = () => {{ if (++kez <= 2) koy(w, YER[t]); else w.frameGeometryChanged.disconnect(f); }}; w.frameGeometryChanged.connect(f);
}}
workspace.windowAdded.connect(bak); soyle({{ hazir: true }});
", masa = json!(ayri)))
}
/// Verilen pencerelerden hâlâ açık olanların ekrana oranla yeri: {no: [x, y, g, y]}
pub fn yerleri(nolar: &[String]) -> Value {
    Betik::yukle(&format!("{ORTAK}
const o = {{}}; for (const w of workspace.windowList()) if ({n}.includes(no(w))) {{ const a = alan(w), g = w.frameGeometry, y = x => Math.round(x * 1000) / 1000; o[no(w)] = [y((g.x - a.x) / a.width), y((g.y - a.y) / a.height), y(g.width / a.width), y(g.height / a.height)]; }} soyle(o);", n = json!(nolar))).and_then(|b| b.bekle(Duration::from_secs(2))).unwrap_or(json!({}))
}
pub fn one_getir(nolar: &[String]) { if let Some(b) = Betik::yukle(&format!("{ORTAK} let s = null; for (const w of workspace.windowList()) if ({n}.includes(no(w))) {{ w.minimized = false; workspace.raiseWindow(w); s = w; }} if (s) {{ if (s.desktops.length) workspace.currentDesktop = s.desktops[0]; workspace.activeWindow = s; }} soyle(1);", n = json!(nolar))) { b.bekle(Duration::from_secs(2)); } }
pub fn kapat(nolar: &[String], masa: Option<&str>) { if let Some(b) = Betik::yukle(&format!("{ORTAK} for (const w of workspace.windowList()) if ({n}.includes(no(w))) w.closeWindow(); const M = {m}; if (M) {{ const d = workspace.desktops.find(d => d.name === M); if (d && workspace.desktops.length > 1) workspace.removeDesktop(d); }} soyle(1);", n = json!(nolar), m = json!(masa))) { b.bekle(Duration::from_secs(2)); } }
