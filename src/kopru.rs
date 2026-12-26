//! Rust ile QML arasındaki tek nesne. Mantık `bench-cekirdek` içinde.
use core::pin::Pin;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use serde_json::{Value, json};
use crate::masa;
use std::{sync::Mutex, thread};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type Arka = super::ArkaRust;
        #[qsignal]
        fn olay(self: Pin<&mut Arka>, veri: QString);
        #[qinvokable]
        fn cagir(self: Pin<&mut Arka>, istek: &QString) -> QString;
        /// Haberleri almaya başlar.
        #[qinvokable]
        fn hazir(self: Pin<&mut Arka>);
    }
    impl cxx_qt::Threading for Arka {}
}
#[derive(Default)]
pub struct ArkaRust;

type Yayici = Box<dyn Fn(String) + Send>;
static YAYICI: Mutex<Option<Yayici>> = Mutex::new(None);
/// Arayüz hazır olmadan istendiyse
static BEKLEYEN: Mutex<bool> = Mutex::new(false);

pub fn yay(v: Value) { if let Ok(y) = YAYICI.lock() { if let Some(f) = y.as_ref() { f(v.to_string()); } } }
fn hata(r: Result<(), String>) { if let Err(e) = r { yay(json!({ "o": "hata", "m": e })); } }
/// Pencereyi öne getirir.
pub fn ac() { if YAYICI.lock().is_ok_and(|y| y.is_some()) { yay(json!({ "o": "ac" })) } else { *BEKLEYEN.lock().unwrap() = true } }

impl ffi::Arka {
    fn cagir(self: Pin<&mut Self>, istek: &QString) -> QString {
        let i: Value = serde_json::from_str(&istek.to_string()).unwrap_or_default();
        match i["k"].as_str().unwrap_or("") {
            "projeler" => { thread::spawn(|| yay(json!({ "o": "projeler", "v": bench_cekirdek::projeler(), "kok": bench_cekirdek::ayar()["kok"], "editor": bench_cekirdek::ayar()["editor"], "editorler": masa::editorler() }))); }
            "ayrinti" => { let y = i["yol"].as_str().unwrap_or("").to_string(); thread::spawn(move || yay(json!({ "o": "ayrinti", "v": bench_cekirdek::ayrinti(&y) }))); }
            "durum" => { let d = i.clone(); thread::spawn(move || { let l: Vec<String> = d["yollar"].as_array().into_iter().flatten().filter_map(|x| Some(x.as_str()?.to_string())).collect(); yay(json!({ "o": "canli", "yol": d["yol"], "v": masa::durum(&l, d["yol"].as_str().unwrap_or(""), d["birim"].as_str().unwrap_or("")) })) }); }
            "ayarla" => { let mut a = bench_cekirdek::ayar(); a["proje"][i["yol"].as_str().unwrap_or("")] = i["v"].clone(); hata(bench_cekirdek::ayar_yaz(&a)); }
            "genel" => { let mut a = bench_cekirdek::ayar(); a[i["ad"].as_str().unwrap_or("_")] = i["v"].clone(); hata(bench_cekirdek::ayar_yaz(&a)); }
            "ac" => masa::ac(i["p"].clone()),
            "kapat" => masa::kapat(i["p"].clone()),
            "yerSakla" => { let y = i["yol"].as_str().unwrap_or("").to_string(); thread::spawn(move || yay(json!({ "o": "yer", "yol": y, "v": masa::yer_sakla(&y) }))); }
            "sunucu" => { let p = i["p"].clone(); let b = i["v"] == true; thread::spawn(move || if b { hata(masa::sunucu_baslat(&p)) } else { masa::sunucu_durdur(p["birim"].as_str().unwrap_or("")) }); }
            _ => {}
        }
        QString::from("null")
    }
    fn hazir(self: Pin<&mut Self>) {
        let t = self.qt_thread();
        *YAYICI.lock().unwrap() = Some(Box::new(move |s| { let _ = t.queue(move |a| a.olay(QString::from(&s))); }));
        if std::mem::take(&mut *BEKLEYEN.lock().unwrap()) { yay(json!({ "o": "ac" })); }
    }
}

