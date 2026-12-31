//! Fenêtre, écrans, barre des tâches, souris et menu.
use crate::langue::{anglais, tr};
use crate::media::{boucle, lance as ouvre_page, verifie_version, Cmd, Etat, Verif, DEPOT, GRANDE, LIENS, NOUVELLE, VOL_PC};
use crate::regl::{self, Act, Ton, HR, LR, PLACES};
use crate::ui::*;
use std::cell::RefCell;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::core::{w, Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DwmSetWindowAttribute, DWMWA_CLOAKED, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalAlloc, GMEM_MOVEABLE, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Registry::*;
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const MAJ: u32 = WM_APP + 1;
const ICONE: u32 = WM_APP + 2;
const REVEIL: u32 = WM_APP + 3;
const VERSION: u32 = WM_APP + 4;
const PREMIER: u32 = WM_APP + 5;
const T_ORDRE: usize = 8;
const T_VOL: usize = 5;
const T_MESSAGE: usize = 7;
const T_VERSION: usize = 6;
const T_VEILLE: usize = 1;
const T_IMAGE: usize = 2;
const T_OUVRE: usize = 3;
const T_FERME: usize = 4;
const CLE_AUTO: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const CLE_EXPLO: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced");
const CLE_THEME: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");

#[derive(Clone, PartialEq)]
struct Ecran {
    nom: String,
    r: RECT,
    travail: RECT,
    principal: bool,
    h: isize,
}
/// Où poser la gélule : résultat du calcul de placement.
#[derive(Clone, Copy, PartialEq)]
struct Pose {
    zone: RECT,     // rectangle dans lequel on s'aligne
    marge: f32,
    s: f32,
    barre: Option<f32>, // hauteur de la barre des tâches, en unités logiques
    x_barre: f32,
    a_droite: bool,
    barre_visible: bool,
}
struct App {
    hwnd: HWND,
    cfg: Cfg,
    po: Polices,
    partage: Arc<Mutex<Etat>>,
    etat: Etat,
    tx: Sender<Cmd>,
    pose: Pose,
    ouvert: bool,
    p: f32,
    p0: f32,
    t0: Instant,
    debut: Instant,
    zones: Vec<(Hit, [f32; 4])>,
    survol: Option<Hit>,
    sur: bool,
    suivi: bool,
    glisse: Option<Hit>,
    glisse_pos: f64,
    vol_ouvert: bool,
    menu: bool,
    montre: bool,
    cache: bool,
    barre_claire: bool,
    cadence: u32,
    seconde: i64,
    msg_barre: u32,
    hombre: HWND,
    cle_ombre: Option<[i32; 6]>,
    va: f32,
    va0: f32,
    tva: Instant,
    debut_titre: Instant,
    defile: bool,
    regl: Option<Regl>,
    couvre: Option<isize>,
    barre_perdue: u8,
    plein: u8,
    actif: Instant, // dernière fois que ça jouait, ou que tu t'en servais
    silence: bool,
    fondu: f32,
    fondu0: f32,
    tfondu: Instant,
    force: bool, // montrée au clavier alors qu'un plein écran la cachait
    posee: u32,  // raccourci clavier donné à Windows
    lancee: Instant,
    tours: u32,
    icone: bool, // l'icône près de l'heure est bien posée
}
/// Fenêtre de paramètres ouverte.
struct Regl {
    hwnd: HWND,
    s: f32,
    onglet: u8,
    survol: Option<Act>,
    zones: Vec<(Act, [f32; 4])>,
    tient: Option<u8>,
    message: String,
    ton: Ton,
    question: Option<u8>,
    confirme: bool,
    capte: bool,
}
impl Regl {
    /// Petit message en bas, qui s'en va tout seul.
    fn dis(&mut self, t: &str, ton: Ton) {
        self.message = t.into();
        self.ton = ton;
        unsafe {
            if t.is_empty() {
                let _ = KillTimer(Some(self.hwnd), T_MESSAGE);
            } else {
                SetTimer(Some(self.hwnd), T_MESSAGE, 2600, None);
            }
        }
    }
}
static CIBLE: AtomicIsize = AtomicIsize::new(0);
static BARRE: AtomicIsize = AtomicIsize::new(0);
/// Windows nous prévient quand une fenêtre passe devant ou quand la barre des tâches bouge.
/// La gélule réagit tout de suite, sans attendre son passage régulier.
unsafe extern "system" fn change_devant(_: HWINEVENTHOOK, ev: u32, h: HWND, objet: i32, _: i32, _: u32, _: u32) {
    if ev == EVENT_SYSTEM_FOREGROUND || (objet == 0 && h.0 as isize == BARRE.load(Relaxed)) {
        let _ = PostMessageW(Some(HWND(CIBLE.load(Relaxed) as _)), PREMIER, WPARAM(0), LPARAM(0));
    }
}
fn ecoute_fenetres(moi: HWND, tout: bool) {
    unsafe {
        CIBLE.store(moi.0 as isize, Relaxed);
        let f = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        if tout {
            let _ = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(change_devant), 0, 0, f);
        }
        if let Ok(b) = FindWindowW(w!("Shell_TrayWnd"), None) {
            BARRE.store(b.0 as isize, Relaxed);
            let mut p = 0;
            let fil = GetWindowThreadProcessId(b, Some(&mut p));
            let _ = SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, None, Some(change_devant), p, fil, f);
        }
    }
}
thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });
fn avec<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> {
    // Windows peut nous rappeler pendant un appel : dans ce cas on laisse passer.
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}
fn large(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn reg_u32(cle: PCWSTR, nom: PCWSTR) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, cle, nom, RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) }.is_ok().then_some(v)
}
fn fichier() -> std::path::PathBuf {
    let d = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    std::path::Path::new(&d).join("Capsody").join("reglages.json")
}
/// Avant la 0.5, le programme s'appelait Gélule : on ferme l'ancien et on reprend ses réglages.
fn reprend_ancien() {
    unsafe {
        if let Ok(h) = FindWindowW(w!("GeluleFenetre"), None) {
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        if RegDeleteKeyValueW(HKEY_CURRENT_USER, CLE_AUTO, w!("Gelule")).is_ok() && !auto_actif() {
            auto_bascule();
        }
    }
    let (n, d) = (fichier(), std::env::var("APPDATA").unwrap_or_else(|_| ".".into()));
    let a = std::path::Path::new(&d).join("Gelule").join("reglages.json");
    if !n.exists() && a.exists() {
        let _ = std::fs::create_dir_all(n.parent().unwrap());
        let _ = std::fs::copy(a, n);
    }
}
fn charge() -> Cfg {
    std::fs::read_to_string(fichier()).ok().and_then(|t| serde_json::from_str::<Cfg>(&t).ok()).unwrap_or_default().borne()
}
fn enregistre(c: &Cfg) {
    let f = fichier();
    let _ = std::fs::create_dir_all(f.parent().unwrap());
    if let Ok(t) = serde_json::to_string_pretty(c) {
        let _ = std::fs::write(f, t);
    }
}
fn auto_actif() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, CLE_AUTO, w!("Capsody"), RRF_RT_REG_SZ, None, None, None) }.is_ok()
}
fn auto_ecrit() {
    if let Ok(e) = std::env::current_exe() {
        let v = large(&format!("\"{}\"", e.display()));
        unsafe {
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, CLE_AUTO, w!("Capsody"), REG_SZ.0, Some(v.as_ptr() as _), (v.len() * 2) as u32);
        }
    }
}
/// Emplacement du raccourci, sur le bureau ou dans le menu Démarrer.
fn raccourci_ou(bureau: bool) -> Option<std::path::PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(if bureau { &FOLDERID_Desktop } else { &FOLDERID_Programs }, KF_FLAG_DEFAULT, None).ok()?;
        let d = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        Some(std::path::Path::new(&d?).join("Capsody.lnk"))
    }
}
fn raccourci_existe(bureau: bool) -> bool {
    raccourci_ou(bureau).is_some_and(|p| p.exists())
}
fn raccourci_cree(bureau: bool) -> bool {
    let (Some(p), Ok(e)) = (raccourci_ou(bureau), std::env::current_exe()) else { return false };
    let fait = || -> windows::core::Result<()> {
        unsafe {
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            l.SetPath(&HSTRING::from(e.as_path()))?;
            if let Some(d) = e.parent() {
                l.SetWorkingDirectory(&HSTRING::from(d))?;
            }
            l.SetDescription(w!("Capsody"))?;
            l.cast::<IPersistFile>()?.Save(&HSTRING::from(p.as_path()), true)
        }
    };
    fait().is_ok()
}
/// Si le .exe a été déplacé, le démarrage et les raccourcis existants suivent.
fn suit_exe() {
    if auto_actif() {
        auto_ecrit();
    }
    for b in [true, false] {
        if raccourci_existe(b) {
            raccourci_cree(b);
        }
    }
}
fn auto_bascule() {
    unsafe {
        if auto_actif() {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, CLE_AUTO, w!("Capsody"));
        } else {
            auto_ecrit();
        }
    }
}

unsafe extern "system" fn un_ecran(h: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> windows::core::BOOL {
    let v = &mut *(l.0 as *mut Vec<Ecran>);
    let mut i = MONITORINFOEXW::default();
    i.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(h, &mut i as *mut _ as _).as_bool() {
        let n = i.szDevice.iter().position(|c| *c == 0).unwrap_or(32);
        v.push(Ecran { nom: String::from_utf16_lossy(&i.szDevice[..n]), r: i.monitorInfo.rcMonitor, travail: i.monitorInfo.rcWork, principal: i.monitorInfo.dwFlags & 1 != 0, h: h.0 as isize });
    }
    true.into()
}
fn ecrans() -> Vec<Ecran> {
    let mut v: Vec<Ecran> = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(un_ecran), LPARAM(&mut v as *mut _ as isize));
    }
    v.sort_by_key(|e| (e.r.left, e.r.top));
    v
}
/// Barre des tâches présente sur cet écran (principale ou secondaire).
fn barre_de(e: &Ecran) -> Option<(HWND, RECT)> {
    unsafe {
        let mut v = vec![];
        if let Ok(h) = FindWindowW(w!("Shell_TrayWnd"), None) {
            v.push(h);
        }
        let mut h = HWND::default();
        while let Ok(n) = FindWindowExW(None, Some(h), w!("Shell_SecondaryTrayWnd"), None) {
            v.push(n);
            h = n;
        }
        for h in v {
            let mut r = RECT::default();
            if GetWindowRect(h, &mut r).is_err() {
                continue;
            }
            // Masquée, la barre glisse sous le bas de son écran, parfois sur l'écran d'en dessous.
            // On la reconnaît à sa largeur et à sa distance du bas, pas à l'écran où elle se trouve.
            let (lb, hb) = (r.right - r.left, r.bottom - r.top);
            let en_bas = lb > hb * 4 && (r.left - e.r.left).abs() < 8 && (r.right - e.r.right).abs() < 8 && r.bottom >= e.r.bottom - 4 && r.bottom <= e.r.bottom + hb + 4;
            let ailleurs = lb <= hb * 4 || r.bottom < e.r.bottom - 4;
            if en_bas || (ailleurs && MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST).0 as isize == e.h) {
                return Some((h, r));
            }
        }
        None
    }
}
fn calcule_pose(c: &Cfg) -> Option<Pose> {
    let es = ecrans();
    let e = es.iter().find(|e| e.nom == c.ecran).or_else(|| es.iter().find(|e| e.principal)).or(es.first())?;
    let (mut dx, mut dy) = (96u32, 96u32);
    unsafe {
        let _ = GetDpiForMonitor(HMONITOR(e.h as _), MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
    }
    let s = dx as f32 / 96.;
    let mut p = Pose { zone: e.travail, marge: if c.forme == "languette" { 0. } else { 10. * s }, s, barre: None, x_barre: 0., a_droite: false, barre_visible: true };
    if c.place == "k" {
        if let Some((h, r)) = barre_de(e) {
            let (lb, hb) = (r.right - r.left, r.bottom - r.top);
            // Barre horizontale en bas : le seul cas où on se pose dedans.
            if lb > hb * 4 && r.bottom >= e.r.bottom - 4 && hb > 0 {
                p.barre = Some(hb as f32 / s);
                p.barre_visible = r.top < e.r.bottom - hb / 2;
                p.zone = RECT { left: e.r.left, top: e.r.bottom - hb, right: e.r.right, bottom: e.r.bottom };
                let win11 = reg_u32(CLE_EXPLO, w!("TaskbarAl"));
                let centre = match win11 {
                    Some(v) => v == 1,
                    None => version() >= 22000,
                };
                p.a_droite = !centre;
                p.x_barre = if centre {
                    // Le bouton Widgets occupe la gauche quand les icônes sont centrées.
                    let widgets = version() >= 22000 && reg_u32(CLE_EXPLO, w!("TaskbarDa")).unwrap_or(1) != 0;
                    e.r.left as f32 + if widgets { 168. * s } else { 6. * s }
                } else {
                    let mut t = RECT::default();
                    let ok = unsafe { FindWindowExW(Some(h), None, w!("TrayNotifyWnd"), None).and_then(|n| GetWindowRect(n, &mut t)) }.is_ok();
                    if ok && t.left > r.left + lb / 2 { t.left as f32 - 8. * s } else { r.right as f32 - 130. * s }
                };
                return Some(p);
            }
        }
        // Pas de barre utilisable ici : coin en bas à gauche.
        p.zone = e.travail;
    }
    Some(p)
}
fn version() -> u32 {
    let (mut b, mut n) = ([0u16; 16], 32u32);
    let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"), w!("CurrentBuildNumber"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
    if r.is_err() {
        return 0;
    }
    String::from_utf16_lossy(&b).trim_matches('\0').parse().unwrap_or(0)
}
/// Vrai si une appli occupe tout l'écran de la gélule (jeu, vidéo).
fn plein_ecran(zone: &RECT, moi: HWND) -> bool {
    unsafe {
        let f = GetForegroundWindow();
        if f.is_invalid() || f == moi {
            return false;
        }
        let mut n = [0u16; 64];
        let l = GetClassNameW(f, &mut n) as usize;
        let c = String::from_utf16_lossy(&n[..l]);
        if ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "XamlExplorerHostIslandWindow", "Windows.UI.Core.CoreWindow"].contains(&c.as_str()) {
            return false;
        }
        // Une fenêtre agrandie couvre aussi tout l'écran quand la barre se masque : ce n'est pas du plein écran.
        let st = GetWindowLongW(f, GWL_STYLE) as u32;
        if st & WS_CAPTION.0 == WS_CAPTION.0 || IsZoomed(f).as_bool() {
            return false;
        }
        let m = MonitorFromPoint(POINT { x: (zone.left + zone.right) / 2, y: (zone.top + zone.bottom) / 2 }, MONITOR_DEFAULTTONEAREST);
        let mut i = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mut r = RECT::default();
        if MonitorFromWindow(f, MONITOR_DEFAULTTONEAREST) != m || !GetMonitorInfoW(m, &mut i).as_bool() || GetWindowRect(f, &mut r).is_err() {
            return false;
        }
        let e = i.rcMonitor;
        r.left <= e.left && r.top <= e.top && r.right >= e.right && r.bottom >= e.bottom
    }
}

/// La fenêtre passée devant la gélule, s'il y en a une. Celles que Windows garde invisibles ne comptent pas.
fn devant_nous(moi: HWND, ombre: HWND) -> Option<HWND> {
    unsafe {
        let mut r = RECT::default();
        let _ = GetWindowRect(moi, &mut r);
        let mut h = moi;
        for _ in 0..200 {
            h = GetWindow(h, GW_HWNDPREV).ok()?;
            if h == ombre || !IsWindowVisible(h).as_bool() || GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 != 0 {
                continue;
            }
            let (mut a, mut cache) = (RECT::default(), 0u32);
            let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cache as *mut _ as _, 4);
            if cache == 0 && GetWindowRect(h, &mut a).is_ok() && a.left < r.right && a.right > r.left && a.top < r.bottom && a.bottom > r.top {
                return Some(h);
            }
        }
        None
    }
}

fn choisit_langue(c: &Cfg) {
    anglais(match c.langue.as_str() {
        "fr" => false,
        "en" => true,
        _ => (unsafe { GetUserDefaultUILanguage() } & 0x3ff) != 0x0c,
    });
}

impl App {
    fn anime(&self) -> bool {
        self.p != if self.ouvert { 1. } else { 0. } || self.va != if self.vol_ouvert { 1. } else { 0. } || self.fondu != if self.silence { 0. } else { 1. }
    }
    fn volume_deplie(&mut self, v: bool) {
        if v != self.vol_ouvert {
            self.vol_ouvert = v;
            self.va0 = self.va;
            self.tva = Instant::now();
        }
    }
    fn place(&self) -> &str {
        if self.cfg.place == "k" && self.pose.barre.is_none() { "bl" } else { &self.cfg.place }
    }
    fn ouvre(&mut self, v: bool) {
        if self.ouvert == v || self.menu {
            return;
        }
        self.ouvert = v;
        GRANDE.store(v && self.cfg.grande, Relaxed);
        self.p0 = self.p;
        self.t0 = Instant::now();
        if !v {
            self.volume_deplie(false);
            self.survol = None;
        }
        self.affiche();
        self.rythme();
    }
    fn regle(&mut self) {
        choisit_langue(&self.cfg);
        VOL_PC.store(self.cfg.vol_pc, Relaxed);
        LIENS.store(self.cfg.liens, Relaxed);
        self.pose_touche();
        self.repeint();
        self.veille(true);
        self.affiche();
        self.rythme();
    }
    /// Donne le raccourci à Windows. Répond non s'il est déjà pris.
    fn pose_touche(&mut self) -> bool {
        let v = if self.regl.as_ref().is_some_and(|r| r.capte) { 0 } else { self.cfg.clavier };
        if v == self.posee {
            return true;
        }
        unsafe {
            if self.posee != 0 {
                let _ = UnregisterHotKey(Some(self.hwnd), 1);
            }
            let ok = v == 0 || RegisterHotKey(Some(self.hwnd), 1, HOT_KEY_MODIFIERS(v >> 16) | MOD_NOREPEAT, v & 0xffff).is_ok();
            self.posee = if ok { v } else { 0 };
            ok
        }
    }
    /// Le raccourci clavier : montre la gélule si elle est cachée, quelle qu'en soit la raison, sinon la masque.
    fn montre_ou_masque(&mut self) {
        if self.montre && !self.silence {
            self.ouvre(false);
            if !std::mem::take(&mut self.force) {
                self.cfg.visible = false;
            }
        } else {
            self.cfg.visible = true;
            self.force = true;
            self.actif = Instant::now();
        }
        enregistre(&self.cfg);
        self.regle();
    }
    /// Une touche arrive pendant qu'on choisit le raccourci.
    fn capte_touche(&mut self, t: u32) {
        if [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN].iter().any(|v| v.0 as u32 == t) {
            return;
        }
        let bas = |v: VIRTUAL_KEY| unsafe { GetKeyState(v.0 as i32) < 0 };
        let m = bas(VK_MENU) as u32 | (bas(VK_CONTROL) as u32) << 1 | (bas(VK_SHIFT) as u32) << 2 | ((bas(VK_LWIN) || bas(VK_RWIN)) as u32) << 3;
        let avant = self.cfg.clavier;
        let (dit, ton, fini) = if m == 0 && t == VK_ESCAPE.0 as u32 {
            ("", Ton::Info, true)
        } else if m == 0 && (t == VK_BACK.0 as u32 || t == VK_DELETE.0 as u32) {
            self.cfg.clavier = 0;
            ("Raccourci enlevé", Ton::Bien, true)
        } else if !touches_valables(m, t) {
            ("Celui-là sert déjà ailleurs, ajoute Ctrl, Alt ou Maj", Ton::Rate, false)
        } else if m & 3 == 3 && ecrit_un_caractere(t, m & 4 != 0) {
            ("Celui-là écrit un caractère, essaie avec Ctrl et Maj", Ton::Rate, false)
        } else {
            self.cfg.clavier = m << 16 | t;
            ("Raccourci enregistré", Ton::Bien, true)
        };
        if let Some(r) = &mut self.regl {
            r.capte = !fini;
            r.dis(dit, ton);
        }
        if fini && !self.pose_touche() {
            self.cfg.clavier = avant;
            if let Some(r) = &mut self.regl {
                r.capte = true;
                r.dis("Déjà pris par un autre programme", Ton::Rate);
            }
        }
        enregistre(&self.cfg);
        self.regle();
    }
    fn repeint(&self) {
        if let Some(r) = &self.regl {
            unsafe {
                let _ = InvalidateRect(Some(r.hwnd), None, false);
            }
        }
    }
    /// Règle la fréquence de dessin : rapide en animation, lente pour les barres, nulle au repos.
    fn rythme(&mut self) {
        let c = if !self.montre {
            0
        } else if self.anime() {
            15
        } else if self.defile && !self.cfg.perf {
            33
        } else if self.etat.media.joue && self.cfg.barres && !self.cfg.perf {
            80
        } else {
            0
        };
        if c != self.cadence {
            self.cadence = c;
            unsafe {
                if c == 0 {
                    let _ = KillTimer(Some(self.hwnd), T_IMAGE);
                } else {
                    SetTimer(Some(self.hwnd), T_IMAGE, c, None);
                }
            }
        }
    }
    /// Passage régulier : écrans, barre des tâches, plein écran, premier plan.
    fn veille(&mut self, force: bool) {
        let Some(p) = calcule_pose(&self.cfg) else { return };
        // La barre des tâches disparaît un instant quand Windows la redessine : on attend 2 secondes avant de déménager.
        if !force && self.cfg.place == "k" && self.pose.barre.is_some() && p.barre.is_none() && self.barre_perdue < 8 {
            self.barre_perdue += 1;
            return;
        }
        self.barre_perdue = 0;
        // Pendant un changement de fenêtre, Windows en montre parfois une qui couvre tout l'écran.
        // Un vrai plein écran, lui, dure.
        self.plein = if self.cfg.cache_plein_ecran && plein_ecran(&p.zone, self.hwnd) { (self.plein + 1).min(4) } else { 0 };
        let change = p != self.pose;
        self.pose = p;
        let claire = reg_u32(CLE_THEME, w!("SystemUsesLightTheme")).unwrap_or(0) == 1;
        let change = change || claire != self.barre_claire;
        self.barre_claire = claire;
        if self.etat.media.joue || self.ouvert || self.menu || self.sur {
            self.actif = Instant::now();
        }
        let silence = self.cfg.cache_silence && self.actif.elapsed().as_secs() >= 10;
        if silence != self.silence {
            self.silence = silence;
            self.fondu0 = self.fondu;
            self.tfondu = Instant::now();
        }
        let gene = self.plein >= 4 || (self.cfg.suit_barre && p.barre.is_some() && !p.barre_visible);
        self.force &= gene;
        self.cache = !self.ouvert && ((silence && self.fondu <= 0.) || (gene && !self.force));
        let montre = self.cfg.visible && !self.cache;
        // À l'ouverture de Windows, le bureau et les écrans se mettent en place après nous et peuvent
        // avaler la fenêtre ou l'icône. Pendant deux minutes, on repose tout régulièrement.
        self.tours = self.tours.wrapping_add(1);
        let reprise = self.tours % 8 == 0 && self.lancee.elapsed().as_secs() < 120;
        if reprise {
            self.couvre = None;
            if !self.icone {
                self.icone = icone_zone(self.hwnd, true);
            }
        }
        let force = force || (reprise && montre);
        let perdue = montre && unsafe { !IsWindowVisible(self.hwnd).as_bool() };
        if montre != self.montre || perdue {
            self.montre = montre;
            unsafe {
                let _ = ShowWindow(self.hwnd, if montre { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
            self.affiche();
        }
        self.remonte();
        let sec = self.position() as i64;
        if change || force || ((self.ouvert || self.cfg.mini) && sec != self.seconde) {
            self.seconde = sec;
            self.affiche();
        }
        self.rythme();
    }
    /// Repasse devant ce qui couvre la gélule. Si une fenêtre reste devant malgré tout, on n'insiste pas.
    fn remonte(&mut self) {
        if !self.montre || self.menu {
            return;
        }
        let voit = |a: &App| devant_nous(a.hwnd, a.hombre).map(|h| h.0 as isize);
        let d = voit(self);
        if d.is_none() || d == self.couvre {
            self.couvre = d;
            return;
        }
        for ordre in [HWND_TOPMOST, HWND_TOP] {
            unsafe {
                let f = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
                let _ = SetWindowPos(self.hwnd, Some(ordre), 0, 0, 0, 0, f);
                let _ = SetWindowPos(self.hombre, Some(self.hwnd), 0, 0, 0, 0, f);
            }
            if voit(self) != d {
                break;
            }
        }
        self.couvre = voit(self).filter(|n| Some(*n) == d);
    }
    fn position(&self) -> f64 {
        if self.glisse == Some(Hit::Position) {
            return self.glisse_pos;
        }
        let m = &self.etat.media;
        let p = m.pos + if m.joue { self.etat.vu.elapsed().as_secs_f64() } else { 0. };
        if m.duree > 0. { p.min(m.duree) } else { 0. }
    }
    fn affiche(&mut self) {
        if !self.montre {
            self.fondu = if self.silence { 0. } else { 1. };
            self.cache_ombre();
            return;
        }
        let bf = if self.silence { 0. } else { 1. };
        if self.fondu != bf {
            let k = if self.cfg.perf { 1. } else { (self.tfondu.elapsed().as_secs_f32() / 0.25).min(1.) };
            self.fondu = if k >= 1. { bf } else { self.fondu0 + (bf - self.fondu0) * k };
        }
        let bva = if self.vol_ouvert { 1. } else { 0. };
        if self.va != bva {
            let k = if self.cfg.perf { 1. } else { (self.tva.elapsed().as_secs_f32() / 0.22).min(1.) };
            self.va = if k >= 1. { bva } else { self.va0 + (bva - self.va0) * (1. - (1. - k).powi(3)) };
        }
        let but = if self.ouvert { 1. } else { 0. };
        if self.p != but {
            let d = if self.cfg.perf { 0. } else { self.cfg.animation_ms };
            let k = if d < 1. { 1. } else { (self.t0.elapsed().as_secs_f32() * 1000. / d).min(1.) };
            self.p = if k >= 1. { but } else { self.p0 + (but - self.p0) * (1. - (1. - k).powi(3)) };
        }
        let (s, pose, pl) = (self.pose.s, self.pose, self.place().to_string());
        let ve = pl == "l" || pl == "r";
        let (cw, ch) = taille_fermee(&self.cfg, ve, pose.barre);
        // Écran trop étroit pour la version large : on ouvre la compacte.
        let grande = self.cfg.grande && (pose.zone.right - pose.zone.left) as f32 / s > largeur_ouverte(&self.cfg) + 20.;
        let cfg = Cfg { place: pl.clone(), grande, ..self.cfg.clone() };
        let oh = hauteur_ouverte(&cfg);
        let (w, h) = (((cw + (largeur_ouverte(&cfg) - cw) * self.p) * s).round(), ((ch + (oh - ch) * self.p) * s).round());
        let mut media = self.etat.media.clone();
        media.pos = self.position();
        let vue = Vue {
            cfg: &cfg, m: &media, s, w, h, p: self.p, ch: if ve { cw } else { ch } * s, vertical: ve,
            barre: pose.barre.is_some() && pose.barre_visible, barre_claire: self.barre_claire,
            vol: self.etat.vol, muet: self.etat.muet, micro_coupe: self.etat.micro_coupe, vol_appli: self.etat.vol_appli, va: self.va,
            survol: self.survol, sur: self.sur, t: if self.cfg.perf { 0. } else { self.debut.elapsed().as_secs_f32() },
            tt: self.debut_titre.elapsed().as_secs_f32(),
        };
        let Some(mut img) = dessine(&vue, &self.po) else { return };
        if self.fondu < 1. {
            for o in img.pm.data_mut() {
                *o = (*o as f32 * self.fondu) as u8;
            }
        }
        let z = pose.zone;
        let (l, t, r, b) = (z.left as f32, z.top as f32, z.right as f32, z.bottom as f32);
        let (x, y) = if let Some(hb) = pose.barre {
            let x = if pose.a_droite { pose.x_barre - w } else { pose.x_barre };
            (x, b - (hb - ch) * s / 2. - h)
        } else {
            let m = pose.marge;
            (
                if pl.ends_with('l') { l + m } else if pl.ends_with('r') { r - m - w } else { (l + r - w) / 2. },
                if pl.starts_with('t') { t + m } else if pl.starts_with('b') { b - m - h } else { (t + b - h) / 2. },
            )
        };
        self.zones = img.zones;
        self.defile = img.defile;
        let (x, y) = (x.round(), y.round());
        envoie(self.hwnd, &img.pm, x as i32, y as i32);
        // Posée sur la barre des tâches, la gélule fermée n'a pas d'ombre.
        let f = self.fondu * self.cfg.ombre / 100. * if vue.barre { self.p } else { 0.7 + 0.3 * self.p };
        if f < 0.01 {
            return self.cache_ombre();
        }
        let cle = [x as i32, y as i32, w as i32, h as i32, (img.rayon * 4.) as i32, (f * 100.) as i32];
        if self.cle_ombre != Some(cle) {
            let neuve = self.cle_ombre.is_none();
            self.cle_ombre = Some(cle);
            if let Some((o, m)) = ombre(w, h, img.rayon, f, s) {
                envoie(self.hombre, &o, (x - m) as i32, (y - m) as i32);
            }
            if neuve {
                unsafe {
                    let _ = ShowWindow(self.hombre, SW_SHOWNOACTIVATE);
                    let _ = SetWindowPos(self.hombre, Some(self.hwnd), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }
            }
        }
    }
    fn cache_ombre(&mut self) {
        if self.cle_ombre.take().is_some() {
            unsafe {
                let _ = ShowWindow(self.hombre, SW_HIDE);
            }
        }
    }
    fn touche(&self, x: f32, y: f32) -> Option<Hit> {
        self.zones.iter().find(|(_, r)| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]).map(|z| z.0)
    }
    fn curseur(&mut self, x: f32) {
        let Some(h) = self.glisse else { return };
        let Some((_, r)) = self.zones.iter().find(|z| z.0 == h) else { return };
        let v = ((x - r[0]) / r[2]).clamp(0., 1.);
        if h == Hit::VolBarre {
            self.etat.vol = v;
            self.etat.muet = false;
            let _ = self.tx.send(Cmd::Volume(v));
        } else {
            self.glisse_pos = v as f64 * self.etat.media.duree;
        }
        self.affiche();
    }
    fn clic(&mut self, h: Hit) {
        match h {
            Hit::Lecture => {
                self.etat.media.pos = self.position();
                self.etat.vu = Instant::now();
                if self.etat.media.present {
                    self.etat.media.joue = !self.etat.media.joue;
                }
                let _ = self.tx.send(Cmd::LecturePause);
            }
            Hit::Suiv => drop(self.tx.send(Cmd::Suivant)),
            Hit::Prec => drop(self.tx.send(Cmd::Precedent)),
            Hit::Vol => {
                self.etat.muet = !self.etat.muet;
                let _ = self.tx.send(Cmd::Muet);
            }
            Hit::VolCible => {
                self.cfg.vol_pc = !self.cfg.vol_pc;
                enregistre(&self.cfg);
                self.regle();
            }
            Hit::Aleatoire => {
                self.etat.media.aleatoire = self.etat.media.aleatoire.map(|a| !a);
                let _ = self.tx.send(Cmd::Aleatoire);
            }
            Hit::Repete => drop(self.tx.send(Cmd::Repete)),
            Hit::Pochette | Hit::Titre => drop(self.tx.send(Cmd::Ouvre)),
            Hit::Racc(i) => self.raccourci(RACC[i as usize % RACC.len()].0),
            _ => {}
        }
        self.affiche();
        self.rythme();
    }
    fn raccourci(&mut self, id: &str) {
        // Le clic nous a donné le droit de passer devant : on le cède à la fenêtre qui va s'ouvrir.
        unsafe {
            let _ = AllowSetForegroundWindow(ASFW_ANY);
        }
        match id {
            "micro" => drop(self.tx.send(Cmd::Micro)),
            "capture" => {
                self.ouvre(false);
                unsafe {
                    ShellExecuteW(None, w!("open"), w!("ms-screenclip:"), None, None, SW_SHOWNORMAL);
                }
            }
            "fichiers" => {
                self.ouvre(false);
                unsafe {
                    ShellExecuteW(None, w!("open"), w!("explorer.exe"), None, None, SW_SHOWNORMAL);
                }
            }
            "verrou" => {
                self.ouvre(false);
                unsafe {
                    let _ = LockWorkStation();
                }
            }
            _ => {
                self.ouvre(false);
                touches(&[VK_LWIN, match id {
                    "bureau" => VK_D,
                    "rapides" => VK_A,
                    // Windows 11 a séparé les notifications des réglages rapides.
                    "notifs" => if version() >= 22000 { VK_N } else { VK_A },
                    "presse" => VK_V,
                    "vues" => VK_TAB,
                    _ => VK_OEM_PERIOD,
                }]);
            }
        }
    }
    fn action(&mut self, a: Act) {
        self.actif = Instant::now(); // on laisse voir l'effet du réglage
        let mut dit = "";
        let mut ton = Ton::Bien;
        if let Some(r) = &mut self.regl {
            r.capte = a == Act::Touche;
        }
        match a {
            Act::Touche => {}
            Act::SansTouche => {
                self.cfg.clavier = 0;
                dit = "Raccourci enlevé";
            }
            Act::Onglet(i) => {
                if let Some(r) = &mut self.regl {
                    r.onglet = i;
                }
            }
            Act::Forme(i) => self.cfg.forme = regl::FORMES[i as usize].0.into(),
            Act::Fond(i) => self.cfg.fond = regl::FONDS[i as usize].0.into(),
            Act::Bascule(i) => match regl::bascule(&mut self.cfg, i) {
                Some(b) => *b = !*b,
                None if i == 10 => auto_bascule(),
                None => {
                    let b = i == 12;
                    let ok = if raccourci_existe(b) { raccourci_ou(b).is_some_and(|p| std::fs::remove_file(p).is_ok()) } else { raccourci_cree(b) };
                    (dit, ton) = if ok { ("C'est fait", Ton::Bien) } else { ("Windows a refusé", Ton::Rate) };
                }
            },
            Act::Place(e, p) => {
                if let Some(e) = ecrans().get(e as usize) {
                    self.cfg.ecran = e.nom.clone();
                }
                self.cfg.place = PLACES[p as usize].0.into();
                self.cfg.visible = true;
            }
            Act::Racc(i) => {
                let id = RACC[i as usize].0;
                if self.cfg.raccourcis.iter().any(|r| r == id) {
                    self.cfg.raccourcis.retain(|r| r != id);
                } else if self.cfg.raccourcis.len() < 4 {
                    self.cfg.raccourcis.push(id.into());
                } else {
                    dit = "Quatre maximum, enlèves-en un.";
                    ton = Ton::Rate;
                }
            }
            Act::VolPc(v) => self.cfg.vol_pc = v,
            Act::Montrer => {
                self.cfg.visible = true;
                self.regle();
                self.ouvre(true);
                unsafe {
                    SetTimer(Some(self.hwnd), T_FERME, 2500, None);
                }
            }
            Act::Copier => {
                let ok = copie(self.hwnd, &self.cfg.code());
                (dit, ton) = if ok { ("Code copié", Ton::Bien) } else { ("La copie n'a pas marché", Ton::Rate) };
            }
            Act::Coller => match presse_papiers(self.hwnd).and_then(|t| self.cfg.colle(&t)) {
                Some(c) => {
                    self.cfg = c;
                    dit = "Style appliqué";
                }
                None => (dit, ton) = ("Copie d'abord un code qui commence par V1.", Ton::Rate),
            },
            Act::Reinit | Act::ReinitNon => {
                if let Some(r) = &mut self.regl {
                    r.confirme = a == Act::Reinit;
                    r.survol = None;
                }
            }
            Act::ReinitOui => {
                if let Some(r) = &mut self.regl {
                    r.confirme = false;
                }
                self.cfg = Cfg { accueil_vu: true, ..Default::default() };
                dit = "Réglages d'origine remis";
            }
            Act::Question(i) => {
                if let Some(r) = &mut self.regl {
                    r.question = if r.question == Some(i) { None } else { Some(i) };
                }
            }
            Act::Quitter => unsafe {
                let _ = PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            },
            Act::Grande(v) => self.cfg.grande = v,
            Act::RaccHaut(v) => self.cfg.raccourcis_haut = v,
            Act::Langue(i) => self.cfg.langue = regl::LANGUES[i as usize].0.into(),
            Act::Accent(i) => self.cfg.accent = regl::ACCENTS.get(i as usize).map(|a| a.0).unwrap_or("windows").into(),
            Act::Verifier => {
                dit = "Je regarde...";
                ton = Ton::Info;
                cherche_version(self.hwnd, true);
            }
            Act::Telecharger => {
                let u = NOUVELLE.lock().unwrap().as_ref().map(|n| n.1.clone());
                ouvre_page(&u.unwrap_or_else(|| format!("{DEPOT}/releases")));
            }
            Act::Lien(i) => {
                ouvre_page(&match i {
                    0 => DEPOT.to_string(),
                    1 => format!("{DEPOT}/releases"),
                    2 => format!("{DEPOT}/issues/new?template=idee.yml"),
                    3 => format!("{DEPOT}/issues/new?template=bug.yml"),
                    _ => "https://ko-fi.com/tomehdev".into(),
                });
            }
            Act::Curseur(_) => {}
        }
        if let Some(r) = &mut self.regl {
            r.dis(dit, ton);
        }
        enregistre(&self.cfg);
        self.regle();
    }
    fn glisse_curseur(&mut self, x: f32) {
        let Some(r) = &self.regl else { return };
        let Some(i) = r.tient else { return };
        let Some((_, z)) = r.zones.iter().find(|z| z.0 == Act::Curseur(i)) else { return };
        let (_, a, b, _) = regl::CURSEURS[i as usize];
        *regl::curseur(&mut self.cfg, i) = (a + ((x - z[0]) / z[2]).clamp(0., 1.) * (b - a)).round();
        self.regle();
    }
}
/// Cherche une nouvelle version sans bloquer la fenêtre. `dis` : l'utilisateur a demandé, il attend une réponse.
fn cherche_version(h: HWND, dis: bool) {
    let c = h.0 as isize;
    std::thread::spawn(move || {
        let r = match verifie_version() {
            Verif::Nouvelle => 1,
            Verif::AJour => 2,
            Verif::Echec => 3,
        };
        unsafe {
            let _ = PostMessageW(Some(HWND(c as _)), VERSION, WPARAM(r), LPARAM(dis as isize));
        }
    });
}
/// Est-ce une zone du volume ? Tant que la souris y est, le curseur reste ouvert.
fn du_volume(h: Option<Hit>) -> bool {
    matches!(h, Some(Hit::Vol | Hit::VolBarre | Hit::VolCible | Hit::VolZone))
}
fn accent_windows() -> [u8; 3] {
    let c = reg_u32(w!("Software\\Microsoft\\Windows\\DWM"), w!("AccentColor")).unwrap_or(0xff_d4_78_00);
    [c as u8, (c >> 8) as u8, (c >> 16) as u8]
}
fn touches(t: &[VIRTUAL_KEY]) {
    let e = |k: VIRTUAL_KEY, f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: f, ..Default::default() } } };
    let v: Vec<INPUT> = t.iter().map(|k| e(*k, KEYBD_EVENT_FLAGS(0))).chain(t.iter().rev().map(|k| e(*k, KEYEVENTF_KEYUP))).collect();
    unsafe {
        SendInput(&v, std::mem::size_of::<INPUT>() as i32);
    }
}
/// Envoie l'image à Windows avec sa transparence.
fn envoie(hwnd: HWND, pm: &tiny_skia::Pixmap, x: i32, y: i32) {
    unsafe {
        let (w, h) = (pm.width() as i32, pm.height() as i32);
        let dc = CreateCompatibleDC(None);
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        if let Ok(b) = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0) {
            let d = std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize);
            for (o, i) in d.chunks_exact_mut(4).zip(pm.data().chunks_exact(4)) {
                o.copy_from_slice(&[i[2], i[1], i[0], i[3]]);
            }
            let a = SelectObject(dc, b.into());
            let bl = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(hwnd, None, Some(&POINT { x, y }), Some(&SIZE { cx: w, cy: h }), Some(dc), Some(&POINT::default()), COLORREF(0), Some(&bl), ULW_ALPHA);
            SelectObject(dc, a);
            let _ = DeleteObject(b.into());
        }
        let _ = DeleteDC(dc);
    }
}
fn copie(h: HWND, t: &str) -> bool {
    let v = large(t);
    unsafe {
        let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, v.len() * 2) else { return false };
        let p = GlobalLock(g) as *mut u16;
        if p.is_null() || OpenClipboard(Some(h)).is_err() {
            return false;
        }
        std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
        let _ = GlobalUnlock(g);
        let _ = EmptyClipboard();
        let ok = SetClipboardData(13, Some(HANDLE(g.0))).is_ok();
        let _ = CloseClipboard();
        ok
    }
}
fn presse_papiers(h: HWND) -> Option<String> {
    unsafe {
        OpenClipboard(Some(h)).ok()?;
        let r = GetClipboardData(13).ok().and_then(|d| {
            let g = HGLOBAL(d.0);
            let p = GlobalLock(g) as *const u16;
            if p.is_null() {
                return None;
            }
            let v = std::slice::from_raw_parts(p, (GlobalSize(g) / 2).min(20_000));
            let n = v.iter().position(|c| *c == 0).unwrap_or(v.len());
            let t = String::from_utf16_lossy(&v[..n]);
            let _ = GlobalUnlock(g);
            Some(t)
        });
        let _ = CloseClipboard();
        r
    }
}

/// Menu court du clic droit. Il tourne sa propre boucle : l'appli ne doit pas être empruntée pendant ce temps.
fn menu(hwnd: HWND) {
    let Some((c, vue)) = avec(|a| {
        a.menu = true;
        (a.cfg.clone(), a.cfg.visible && !a.silence)
    }) else { return };
    let choix = unsafe {
        let m = CreatePopupMenu().unwrap_or_default();
        for (id, t, k) in [(1usize, "Paramètres", false), (2, "Mode perf", c.perf), (3, if vue { "Masquer" } else { "Afficher" }, false), (4, "Quitter", false)] {
            let t = large(tr(t));
            let _ = AppendMenuW(m, MF_STRING | if k { MF_CHECKED } else { MF_UNCHECKED }, id, PCWSTR(t.as_ptr()));
        }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        // Le menu a besoin du premier plan. On le rend juste après, sinon les fenêtres suivantes s'ouvrent derrière.
        let avant = GetForegroundWindow();
        let _ = SetForegroundWindow(hwnd);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, None, hwnd, None);
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(m);
        if r.0 != 1 && !avant.is_invalid() && GetForegroundWindow() == hwnd {
            let _ = SetForegroundWindow(avant);
        }
        r.0
    };
    avec(|a| {
        a.menu = false;
        match choix {
            2 => a.cfg.perf = !a.cfg.perf,
            3 => {
                a.cfg.visible = !vue;
                a.actif = Instant::now();
            }
            _ => {}
        }
        if choix == 2 || choix == 3 {
            enregistre(&a.cfg);
            a.regle();
        }
        unsafe {
            SetTimer(Some(hwnd), T_FERME, 350, None);
        }
    });
    match choix {
        1 => ouvre_reglages(hwnd, 1),
        3 if vue => bulle(hwnd, "Capsody est masqué", "Clique sur son icône ici, près de l'heure, ou relance le programme pour le retrouver."),
        4 => unsafe {
            let _ = DestroyWindow(hwnd);
        },
        _ => {}
    }
}
/// Notification Windows, depuis l'icône près de l'heure.
fn bulle(h: HWND, titre: &str, texte: &str) {
    let mut n = NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, uFlags: NIF_INFO, dwInfoFlags: NIIF_INFO, ..Default::default() };
    for (d, c) in n.szInfoTitle.iter_mut().zip(tr(titre).encode_utf16().take(63)) {
        *d = c;
    }
    for (d, c) in n.szInfo.iter_mut().zip(tr(texte).encode_utf16().take(255)) {
        *d = c;
    }
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &n);
    }
}

fn ouvre_reglages(parent: HWND, onglet: u8) {
    let deja = avec(|a| {
        a.ouvre(false);
        a.regl.as_mut().map(|r| {
            r.onglet = onglet;
            r.hwnd
        })
    }).flatten();
    unsafe {
        if let Some(h) = deja {
            let _ = ShowWindow(h, SW_RESTORE);
            let _ = SetForegroundWindow(h);
            let _ = InvalidateRect(Some(h), None, false);
            return;
        }
        // Au centre de l'écran où se trouve la souris.
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let m = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut i = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(m, &mut i);
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let t = i.rcWork;
        let (tw, th) = ((t.right - t.left) as f32, (t.bottom - t.top) as f32);
        let s = (dx as f32 / 96.).min((th - 60.) / HR).min((tw - 40.) / LR).max(0.5);
        let st = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut r = RECT { left: 0, top: 0, right: (LR * s).round() as i32, bottom: (HR * s).round() as i32 };
        let _ = AdjustWindowRectExForDpi(&mut r, st, false, WINDOW_EX_STYLE(0), dx);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let inst = GetModuleHandleW(None).unwrap_or_default();
        let titre = large(tr("Paramètres de Capsody"));
        let Ok(f) = CreateWindowExW(WINDOW_EX_STYLE(0), w!("CapsodyReglages"), PCWSTR(titre.as_ptr()), st, t.left + (tw as i32 - w) / 2, t.top + (th as i32 - h) / 2, w, h, None, None, Some(inst.into()), None) else { return };
        let on = windows::core::BOOL(1);
        let _ = DwmSetWindowAttribute(f, DWMWA_USE_IMMERSIVE_DARK_MODE, &on as *const _ as _, 4);
        avec(|a| a.regl = Some(Regl { hwnd: f, s, onglet, survol: None, zones: vec![], tient: None, message: String::new(), ton: Ton::Info, question: None, confirme: false, capte: false }));
        let _ = ShowWindow(f, SW_SHOW);
        let _ = SetForegroundWindow(f);
        let _ = parent;
    }
}
unsafe extern "system" fn proc_reglages(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (x, y) = ((lp.0 & 0xffff) as i16 as f32, (lp.0 >> 16 & 0xffff) as i16 as f32);
    let touche = |r: &Regl| r.zones.iter().find(|(_, z)| x >= z[0] && y >= z[1] && x < z[0] + z[2] && y < z[1] + z[3]).map(|z| z.0);
    match m {
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            avec(|a| {
                let es = ecrans();
                let l: Vec<_> = es.iter().map(|e| (e.r.right - e.r.left, e.r.bottom - e.r.top, e.principal)).collect();
                let ecran = es.iter().position(|e| e.nom == a.cfg.ecran).or(es.iter().position(|e| e.principal)).unwrap_or(0);
                let mut media = a.etat.media.clone();
                media.pos = a.position();
                let nouv = NOUVELLE.lock().unwrap().as_ref().map(|n| n.0.clone());
                let Some(r) = &a.regl else { return };
                let clavier = nom_touches(a.cfg.clavier);
                let e = regl::Etat { cfg: &a.cfg, media: &media, onglet: r.onglet, survol: r.survol, ecrans: &l, ecran, auto: auto_actif(), bureau: raccourci_existe(true), demarrer: raccourci_existe(false), message: &r.message, ton: r.ton, clavier: &clavier, capte: r.capte, question: r.question, confirme: r.confirme, s: r.s, windows: accent_windows(), version: nouv.as_deref() };
                if let Some((pm, z)) = regl::dessine_reglages(&e, &a.po) {
                    let (w, hh) = (pm.width() as i32, pm.height() as i32);
                    let d: Vec<u8> = pm.data().chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], 255]).collect();
                    let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -hh, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
                    SetDIBitsToDevice(dc, 0, 0, w as u32, hh as u32, 0, 0, 0, hh as u32, d.as_ptr() as _, &bi, DIB_RGB_COLORS);
                    if let Some(r) = &mut a.regl {
                        r.zones = z;
                    }
                }
            });
            let _ = EndPaint(h, &ps);
        }
        WM_MOUSEMOVE => {
            avec(|a| {
                if a.regl.as_ref().is_some_and(|r| r.tient.is_some()) {
                    return a.glisse_curseur(x);
                }
                let Some(r) = &mut a.regl else { return };
                let n = touche(r);
                if n != r.survol {
                    r.survol = n;
                    let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 });
                    let _ = InvalidateRect(Some(h), None, false);
                }
            });
        }
        WM_MOUSELEAVE => {
            avec(|a| {
                if let Some(r) = &mut a.regl {
                    r.survol = None;
                }
                a.repeint();
            });
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            avec(|a| {
                let Some(r) = &mut a.regl else { return };
                match touche(r) {
                    Some(Act::Curseur(i)) => {
                        r.tient = Some(i);
                        SetCapture(h);
                        a.glisse_curseur(x);
                    }
                    Some(n) => a.action(n),
                    None => {}
                }
            });
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            let tenait = avec(|a| {
                let t = a.regl.as_mut().and_then(|r| r.tient.take()).is_some();
                if t {
                    enregistre(&a.cfg);
                }
                t
            });
            if m == WM_LBUTTONUP && tenait == Some(true) {
                let _ = ReleaseCapture();
            }
        }
        WM_SETCURSOR if lp.0 & 0xffff == 1 => {
            let main = avec(|a| a.regl.as_ref().is_some_and(|r| r.survol.is_some())).unwrap_or(false);
            SetCursor(LoadCursorW(None, if main { IDC_HAND } else { IDC_ARROW }).ok());
            return LRESULT(1);
        }
        WM_TIMER if wp.0 == T_MESSAGE => {
            avec(|a| {
                if let Some(r) = &mut a.regl {
                    r.dis("", Ton::Info);
                }
                a.repeint();
            });
        }
        WM_KEYDOWN | WM_SYSKEYDOWN if avec(|a| a.regl.as_ref().is_some_and(|r| r.capte)) == Some(true) => {
            avec(|a| a.capte_touche(wp.0 as u32));
        }
        WM_SYSCHAR if wp.0 != 32 => {} // sinon Windows fait un bip
        WM_KILLFOCUS => {
            avec(|a| {
                if a.regl.as_mut().is_some_and(|r| std::mem::take(&mut r.capte)) {
                    a.regle();
                }
            });
        }
        WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => {
            // Échap ferme d'abord la question posée, puis la fenêtre.
            let question = avec(|a| {
                let q = a.regl.as_mut().is_some_and(|r| std::mem::take(&mut r.confirme));
                a.repeint();
                q
            });
            if question == Some(true) {
                return LRESULT(0);
            }
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        WM_DESTROY => {
            avec(|a| {
                a.regl = None;
                a.pose_touche();
                enregistre(&a.cfg);
            });
        }
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    LRESULT(0)
}
/// Ctrl + Alt, c'est AltGr : sur un clavier français, Ctrl + Alt + E écrit un euro.
fn ecrit_un_caractere(t: u32, maj: bool) -> bool {
    unsafe {
        let mut e = [0u8; 256];
        e[VK_CONTROL.0 as usize] = 0x80;
        e[VK_MENU.0 as usize] = 0x80;
        e[VK_SHIFT.0 as usize] = if maj { 0x80 } else { 0 };
        let mut b = [0u16; 8];
        let n = ToUnicode(t, MapVirtualKeyW(t, MAPVK_VK_TO_VSC), Some(&e), &mut b, 4);
        n < 0 || (n > 0 && b[0] >= 32)
    }
}
/// « Ctrl + Maj + F8 ». Le nom des touches vient de Windows, dans la langue du clavier.
fn nom_touches(v: u32) -> String {
    let t = v & 0xffff;
    if t == 0 {
        return String::new();
    }
    let mut l: Vec<String> = [(2, "Ctrl"), (1, "Alt"), (4, tr("Maj")), (8, "Windows")].iter().filter(|m| v >> 16 & m.0 != 0).map(|m| m.1.to_string()).collect();
    l.push(if (0x70..=0x87).contains(&t) {
        format!("F{}", t - 0x6f)
    } else {
        // Les flèches et le pavé Inser, Suppr... ont le même code que le pavé numérique, au bit 24 près.
        let etendue = (0x21..=0x2e).contains(&t) as u32;
        let mut b = [0u16; 32];
        let n = unsafe { GetKeyNameTextW(((MapVirtualKeyW(t, MAPVK_VK_TO_VSC) << 16) | etendue << 24) as i32, &mut b) };
        if n > 0 { String::from_utf16_lossy(&b[..n as usize]) } else { format!("n° {t}") }
    });
    l.join(" + ")
}
fn dessus(h: HWND) -> bool {
    unsafe {
        let (mut p, mut r) = (POINT::default(), RECT::default());
        GetCursorPos(&mut p).is_ok() && GetWindowRect(h, &mut r).is_ok() && p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
    }
}
fn icone_zone(h: HWND, ajoute: bool) -> bool {
    unsafe {
        let mut n = NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP, uCallbackMessage: ICONE, ..Default::default() };
        let m = GetModuleHandleW(None).unwrap_or_default();
        n.hIcon = LoadIconW(Some(m.into()), PCWSTR(1 as _)).or_else(|_| LoadIconW(None, IDI_APPLICATION)).unwrap_or_default();
        for (d, c) in n.szTip.iter_mut().zip("Capsody".encode_utf16()) {
            *d = c;
        }
        Shell_NotifyIconW(if ajoute { NIM_ADD } else { NIM_DELETE }, &n).as_bool()
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (x, y) = ((lp.0 & 0xffff) as i16 as f32, (lp.0 >> 16 & 0xffff) as i16 as f32);
    if (WM_MOUSEFIRST..=WM_MOUSELAST).contains(&m) {
        // Windows réserve le premier plan au programme qui a reçu la dernière action de la souris.
        // Passer sur la gélule ne doit pas en priver la fenêtre que tu es en train d'ouvrir.
        let _ = AllowSetForegroundWindow(ASFW_ANY);
    }
    match m {
        MAJ => {
            avec(|a| {
                let n = a.partage.lock().unwrap().clone();
                let v = &a.etat;
                let change = n.media.titre != v.media.titre || n.media.album != v.media.album || n.vol_appli != v.vol_appli || n.media.aleatoire != v.media.aleatoire || n.media.repete != v.media.repete || n.media.artiste != v.media.artiste || n.media.joue != v.media.joue || n.media.teinte != v.media.teinte
                    || n.media.duree != v.media.duree || n.media.present != v.media.present || n.media.pochette.as_ref().map(Arc::as_ptr) != v.media.pochette.as_ref().map(Arc::as_ptr)
                    || (a.ouvert && (n.vol != v.vol || n.muet != v.muet || n.micro_coupe != v.micro_coupe));
                let vol = v.vol;
                if n.media.titre != a.etat.media.titre {
                    a.debut_titre = Instant::now();
                }
                a.etat = n;
                if a.silence && a.etat.media.joue {
                    a.veille(false);
                }
                if a.glisse == Some(Hit::VolBarre) {
                    a.etat.vol = vol;
                }
                if change {
                    a.affiche();
                    a.repeint();
                }
                a.rythme();
            });
        }
        WM_TIMER => {
            avec(|a| match wp.0 {
                T_VEILLE => a.veille(false),
                T_IMAGE => {
                    a.affiche();
                    a.rythme();
                }
                T_OUVRE => {
                    let _ = KillTimer(Some(h), T_OUVRE);
                    if dessus(h) {
                        a.ouvre(true);
                    }
                }
                T_VOL => {
                    let _ = KillTimer(Some(h), T_VOL);
                    if !du_volume(a.survol) && a.glisse.is_none() {
                        a.volume_deplie(false);
                        a.affiche();
                        a.rythme();
                    }
                }
                T_ORDRE => {
                    let _ = KillTimer(Some(h), T_ORDRE);
                    a.remonte();
                }
                T_VERSION => {
                    SetTimer(Some(h), T_VERSION, 6 * 3_600_000, None);
                    if a.cfg.maj {
                        cherche_version(h, false);
                    }
                }
                T_FERME => {
                    // Dans un coin transparent, Windows ne préviendra plus de la sortie : on revérifie.
                    if dessus(h) && !a.suivi {
                        return;
                    }
                    let _ = KillTimer(Some(h), T_FERME);
                    if !dessus(h) && a.glisse.is_none() {
                        a.ouvre(false);
                    }
                }
                _ => {}
            });
        }
        WM_MOUSEMOVE => {
            avec(|a| {
                if !a.suivi {
                    a.suivi = true;
                    let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 });
                    if a.cfg.survol && !a.ouvert {
                        SetTimer(Some(h), T_OUVRE, 140, None);
                    }
                }
                let _ = KillTimer(Some(h), T_FERME);
                if a.glisse.is_some() {
                    return a.curseur(x);
                }
                let n = a.touche(x, y);
                if du_volume(n) {
                    let _ = KillTimer(Some(h), T_VOL);
                    if n != Some(Hit::VolZone) || a.vol_ouvert {
                        a.volume_deplie(true);
                    }
                    a.rythme();
                } else if a.vol_ouvert && du_volume(a.survol) {
                    SetTimer(Some(h), T_VOL, 280, None);
                }
                if n != a.survol || !a.sur {
                    a.survol = n;
                    a.sur = true;
                    a.affiche();
                }
            });
        }
        WM_MOUSELEAVE => {
            avec(|a| {
                a.suivi = false;
                a.sur = false;
                a.survol = None;
                let _ = KillTimer(Some(h), T_OUVRE);
                SetTimer(Some(h), T_FERME, 350, None);
                if a.vol_ouvert {
                    SetTimer(Some(h), T_VOL, 280, None);
                }
                a.affiche();
            });
        }
        WM_LBUTTONDOWN => {
            // La roue ouvre une autre fenêtre : ça se fait hors de l'emprunt.
            if avec(|a| a.ouvert && a.touche(x, y) == Some(Hit::Reglages)) == Some(true) {
                ouvre_reglages(h, 1);
                return LRESULT(0);
            }
            avec(|a| {
                if !a.ouvert {
                    a.ouvre(true);
                } else if let Some(z @ (Hit::VolBarre | Hit::Position)) = a.touche(x, y) {
                    a.glisse = Some(z);
                    SetCapture(h);
                    a.curseur(x);
                } else if let Some(z) = a.touche(x, y) {
                    a.clic(z);
                }
            });
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            let tenait = avec(|a| {
                let g = a.glisse;
                if g == Some(Hit::Position) && m == WM_LBUTTONUP {
                    a.etat.media.pos = a.glisse_pos;
                    a.etat.vu = Instant::now();
                    let _ = a.tx.send(Cmd::Position(a.glisse_pos));
                }
                a.glisse = None;
                g.is_some()
            });
            if m == WM_LBUTTONUP && tenait == Some(true) {
                let _ = ReleaseCapture();
                SetTimer(Some(h), T_FERME, 350, None);
                SetTimer(Some(h), T_VOL, 280, None);
            }
        }
        WM_MOUSEWHEEL => {
            avec(|a| {
                let d = (wp.0 >> 16 & 0xffff) as i16 as f32 / 120.;
                a.etat.vol = (a.etat.vol + d * 0.04).clamp(0., 1.);
                a.etat.muet = false;
                if a.ouvert {
                    a.volume_deplie(true);
                    if !du_volume(a.survol) {
                        SetTimer(Some(h), T_VOL, 1200, None);
                    }
                }
                let _ = a.tx.send(Cmd::Volume(a.etat.vol));
                a.affiche();
                a.rythme();
            });
        }
        WM_SETCURSOR if lp.0 & 0xffff == 1 => {
            let main = avec(|a| !a.ouvert || a.survol.is_some()).unwrap_or(false);
            SetCursor(LoadCursorW(None, if main { IDC_HAND } else { IDC_ARROW }).ok());
            return LRESULT(1);
        }
        PREMIER => {
            avec(|a| a.remonte());
            // L'ordre se stabilise juste après : on revérifie une fois.
            SetTimer(Some(h), T_ORDRE, 60, None);
        }
        VERSION => {
            let bulle_pour = avec(|a| {
                let n = NOUVELLE.lock().unwrap().as_ref().map(|n| n.0.clone());
                if lp.0 != 0 {
                    if let Some(r) = &mut a.regl {
                        let (t, ton) = match wp.0 {
                            1 => ("Une nouvelle version est sortie", Ton::Bien),
                            2 => ("Tu as la dernière version", Ton::Bien),
                            _ => ("Pas de réponse de GitHub pour l'instant", Ton::Rate),
                        };
                        r.dis(t, ton);
                    }
                }
                a.repeint();
                // Une seule notification par version.
                n.filter(|n| wp.0 == 1 && lp.0 == 0 && *n != a.cfg.maj_vue).inspect(|n| {
                    a.cfg.maj_vue = n.clone();
                    enregistre(&a.cfg);
                })
            }).flatten();
            if let Some(n) = bulle_pour {
                bulle(h, &tr("La version {} est sortie").replace("{}", &n), "Clique ici pour voir ce qui change.");
            }
        }
        REVEIL => {
            avec(|a| {
                a.cfg.visible = true;
                a.actif = Instant::now();
                enregistre(&a.cfg);
                a.regle();
            });
            ouvre_reglages(h, 0);
        }
        WM_HOTKEY => drop(avec(|a| a.montre_ou_masque())),
        WM_MBUTTONDOWN => drop(avec(|a| drop(a.tx.send(Cmd::Muet)))),
        WM_RBUTTONUP => menu(h),
        ICONE => match lp.0 as u32 {
            WM_RBUTTONUP => menu(h),
            NIN_BALLOONUSERCLICK if NOUVELLE.lock().unwrap().is_some() => ouvre_reglages(h, 6),
            // Un clic ouvre les paramètres, et ramène la gélule si elle était cachée.
            WM_LBUTTONUP => {
                avec(|a| {
                    a.cfg.visible = true;
                    a.actif = Instant::now();
                    enregistre(&a.cfg);
                    a.regle();
                });
                ouvre_reglages(h, 1);
            }
            _ => {}
        },
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => drop(avec(|a| {
            a.veille(true);
            a.repeint(); // un écran a pu être branché ou retiré
        })),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_DESTROY => {
            icone_zone(h, false);
            PostQuitMessage(0);
        }
        _ => {
            if avec(|a| a.msg_barre == m).unwrap_or(false) {
                icone_zone(h, true); // l'explorateur a redémarré
                ecoute_fenetres(h, false);
            }
            return DefWindowProcW(h, m, wp, lp);
        }
    }
    LRESULT(0)
}

unsafe extern "system" fn proc_ombre(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    DefWindowProcW(h, m, wp, lp)
}

pub fn lance(demo: bool) {
    unsafe {
        let _verrou = CreateMutexW(None, false, w!("Capsody.InstanceUnique"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Déjà lancée : on la réveille et on ouvre sa fenêtre.
            if let Ok(h) = FindWindowW(w!("CapsodyFenetre"), None) {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                let _ = PostMessageW(Some(h), REVEIL, WPARAM(0), LPARAM(0));
            }
            return;
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let inst = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst.into(), lpszClassName: w!("CapsodyFenetre"), hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() };
        RegisterClassW(&wc);
        let Ok(hwnd) = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("CapsodyFenetre"), w!("Capsody"), WS_POPUP, 0, 0, 10, 10, None, None, Some(inst.into()), None) else { return };
        let icone = LoadIconW(Some(inst.into()), PCWSTR(1 as _)).unwrap_or_default();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc_reglages), hInstance: inst.into(), lpszClassName: w!("CapsodyReglages"), hIcon: icone, ..Default::default() });
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc_ombre), hInstance: inst.into(), lpszClassName: w!("CapsodyOmbre"), ..Default::default() });
        // L'ombre laisse passer les clics grâce à WS_EX_TRANSPARENT.
        let Ok(hombre) = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("CapsodyOmbre"), w!(""), WS_POPUP, 0, 0, 10, 10, None, None, Some(inst.into()), None) else { return };
        let etat = Etat { media: Media::default(), vu: Instant::now(), vol: 0.5, muet: false, micro_coupe: false, vol_appli: false };
        let partage = Arc::new(Mutex::new(etat.clone()));
        let (tx, rx) = channel();
        reprend_ancien();
        suit_exe();
        let mut cfg = charge();
        // Masquée hier ne veut pas dire masquée pour toujours : au lancement, elle se montre.
        cfg.visible = true;
        choisit_langue(&cfg);
        let vide = Pose { zone: RECT::default(), marge: 0., s: 1., barre: None, x_barre: 0., a_droite: false, barre_visible: true };
        let app = App {
            hwnd, po: Polices::new(), partage: partage.clone(), etat, tx, pose: calcule_pose(&cfg).unwrap_or(vide), cfg,
            ouvert: false, p: 0., p0: 0., t0: Instant::now(), debut: Instant::now(), zones: vec![], survol: None, sur: false, suivi: false,
            glisse: None, glisse_pos: 0., vol_ouvert: false, menu: false, montre: false, cache: false, barre_claire: false, cadence: 0, seconde: -1,
            msg_barre: RegisterWindowMessageW(w!("TaskbarCreated")),
            hombre, cle_ombre: None, va: 0., va0: 0., tva: Instant::now(), debut_titre: Instant::now(), defile: false, regl: None, couvre: None, barre_perdue: 0, plein: 0,
            actif: Instant::now() + std::time::Duration::from_secs(20), silence: false, fondu: 1., fondu0: 1., tfondu: Instant::now(), force: false, posee: 0,
            lancee: Instant::now(), tours: 0, icone: false,
        };
        APP.with(|a| *a.borrow_mut() = Some(app));
        let posee = icone_zone(hwnd, true);
        avec(|a| {
            a.icone = posee;
            a.regle();
        });
        ecoute_fenetres(hwnd, true);
        SetTimer(Some(hwnd), T_VEILLE, 250, None);
        SetTimer(Some(hwnd), T_VERSION, 20_000, None);
        let cible = hwnd.0 as isize;
        std::thread::spawn(move || {
            boucle(rx, partage, move || drop(PostMessageW(Some(HWND(cible as _)), MAJ, WPARAM(0), LPARAM(0))), demo);
        });
        // Première fois : on montre la gélule et on explique.
        if avec(|a| !std::mem::replace(&mut a.cfg.accueil_vu, true)) == Some(true) {
            ouvre_reglages(hwnd, 0);
            avec(|a| {
                enregistre(&a.cfg);
                a.ouvre(true);
            });
            SetTimer(Some(hwnd), T_FERME, 3500, None);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
