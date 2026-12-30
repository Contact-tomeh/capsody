//! Fil séparé : ce que Windows sait de la lecture en cours, plus le volume et le micro.
use crate::liens::{lien_dans, plus_recent, version_dans};
use crate::ui::{lit_pochette, Media};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::core::{w, Interface, Result, BSTR, HSTRING, PWSTR};
use windows::Media::Control::*;
use windows::Media::MediaPlaybackAutoRepeatMode;
use windows::Storage::Streams::DataReader;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::Globalization::GetUserDefaultLocaleName;
use windows::Win32::Storage::Packaging::Appx::GetPackageFamilyName;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::{RegCloseKey, RegOpenKeyExW, HKEY, HKEY_CLASSES_ROOT, KEY_READ};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;

pub enum Cmd {
    LecturePause,
    Suivant,
    Precedent,
    Position(f64),
    Volume(f32),
    Muet,
    Micro,
    Ouvre,
    Aleatoire,
    Repete,
}
/// Réglages lus par ce fil.
pub static VOL_PC: AtomicBool = AtomicBool::new(false);
/// La version large est ouverte : on peut lire l'état d'aléatoire et de répétition.
pub static GRANDE: AtomicBool = AtomicBool::new(false);
pub static LIENS: AtomicBool = AtomicBool::new(true);
/// L'adresse du projet. C'est la seule ligne à changer si le dépôt change de nom.
pub const DEPOT: &str = "https://github.com/Contact-tomeh/capsody";
/// Nouvelle version trouvée : numéro et page.
pub static NOUVELLE: Mutex<Option<(String, String)>> = Mutex::new(None);
pub enum Verif {
    Nouvelle,
    AJour,
    Echec,
}
/// Demande à GitHub la dernière version publiée. À appeler hors du fil de la fenêtre.
pub fn verifie_version() -> Verif {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let lit = || -> Result<String> {
        let c = windows::Web::Http::HttpClient::new()?;
        c.DefaultRequestHeaders()?.UserAgent()?.TryParseAdd(&HSTRING::from(concat!("Capsody/", env!("CARGO_PKG_VERSION"))))?;
        let url = format!("{}/releases/latest", DEPOT.replacen("https://github.com/", "https://api.github.com/repos/", 1));
        Ok(c.GetStringAsync(&windows::Foundation::Uri::CreateUri(&HSTRING::from(url))?)?.get()?.to_string())
    };
    match lit().ok().and_then(|t| version_dans(&t, DEPOT)) {
        Some(n) if plus_recent(&n.0, env!("CARGO_PKG_VERSION")) => {
            *NOUVELLE.lock().unwrap() = Some(n);
            Verif::Nouvelle
        }
        Some(_) => Verif::AJour,
        None => Verif::Echec,
    }
}
#[derive(Clone)]
pub struct Etat {
    pub media: Media,
    pub vu: Instant, // moment où `media.pos` était juste
    pub vol: f32,
    pub muet: bool,
    pub micro_coupe: bool,
    pub vol_appli: bool,
}

type Session = GlobalSystemMediaTransportControlsSession;
type Gestion = GlobalSystemMediaTransportControlsSessionManager;

fn sortie(flux: EDataFlow) -> Result<IAudioEndpointVolume> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        e.GetDefaultAudioEndpoint(flux, if flux == eCapture { eCommunications } else { eMultimedia })?.Activate(CLSCTX_ALL, None)
    }
}
/// Vrai si ce processus appartient à l'appli qui joue.
fn est_appli(pid: u32, appli: &str) -> bool {
    if pid == 0 || appli.is_empty() {
        return false;
    }
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let mut b = [0u16; 512];
        let r = if let Some((famille, _)) = appli.split_once('!') {
            // Appli du Store : toute la famille compte, le son sort parfois d'un processus voisin.
            let mut n = b.len() as u32;
            GetPackageFamilyName(p, &mut n, Some(PWSTR(b.as_mut_ptr()))).is_ok() && String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1)]).eq_ignore_ascii_case(famille)
        } else {
            let mut n = b.len() as u32;
            let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
            let ch = String::from_utf16_lossy(&b[..n as usize]).to_lowercase();
            let nom = ch.rsplit('\\').next().unwrap_or("").trim_end_matches(".exe").to_string();
            let a = appli.to_lowercase();
            // Firefox s'annonce avec un code au lieu de son nom.
            ok && nom.len() >= 3 && (a.contains(&nom) || (nom == "firefox" && (a.contains("308046b0af4a39cb") || a.contains("e7cf176e110c211b"))))
        };
        let _ = CloseHandle(p);
        r
    }
}
/// Les réglages de volume de l'appli, sur toutes les sorties audio.
fn volumes_appli(appli: &str, connus: &mut HashMap<u32, bool>) -> Vec<ISimpleAudioVolume> {
    let mut v = vec![];
    let mut cherche = || -> Result<()> {
        unsafe {
            let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let d = e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            for i in 0..d.GetCount()? {
                let Ok(g) = d.Item(i)?.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { continue };
                let l = g.GetSessionEnumerator()?;
                for k in 0..l.GetCount()? {
                    let Ok(s) = l.GetSession(k).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
                    let pid = s.GetProcessId().unwrap_or(0);
                    if *connus.entry(pid).or_insert_with(|| est_appli(pid, appli)) {
                        v.push(s.cast()?);
                    }
                }
            }
        }
        Ok(())
    };
    let _ = cherche();
    v
}

struct Recherche<'a> {
    appli: &'a str,
    titre: &'a str,
    trouve: Vec<(HWND, bool)>,
}
unsafe extern "system" fn une_fenetre(h: HWND, l: LPARAM) -> windows::core::BOOL {
    let r = &mut *(l.0 as *mut Recherche);
    let mut b = [0u16; 512];
    let n = GetWindowTextW(h, &mut b) as usize;
    if IsWindowVisible(h).as_bool() && n > 0 {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if est_appli(pid, r.appli) {
            let t = String::from_utf16_lossy(&b[..n]);
            r.trouve.push((h, !r.titre.is_empty() && t.contains(r.titre)));
        }
    }
    true.into()
}
fn fenetres(appli: &str, titre: &str) -> Vec<(HWND, bool)> {
    let mut r = Recherche { appli, titre, trouve: vec![] };
    unsafe {
        let _ = EnumWindows(Some(une_fenetre), LPARAM(&mut r as *mut _ as isize));
    }
    r.trouve
}
fn est_apple(appli: &str) -> bool {
    appli.contains("AppleMusic")
}
/// L'accessibilité de Windows, sans son habitude d'activer la fenêtre dont on touche un bouton.
unsafe fn discret() -> Result<IUIAutomation> {
    if let Ok(ui) = CoCreateInstance::<_, IUIAutomation2>(&CUIAutomation8, None, CLSCTX_ALL) {
        let _ = ui.SetAutoSetFocus(false);
        return ui.cast();
    }
    CoCreateInstance(&CUIAutomation, None, CLSCTX_ALL)
}
/// Si l'appli passe quand même devant, on remet tout de suite la fenêtre où tu étais.
unsafe fn sans_deranger<T>(h: HWND, f: impl FnOnce() -> Result<T>) -> Result<T> {
    let (avant, reduite) = (GetForegroundWindow(), IsIconic(h).as_bool());
    let r = f();
    if avant != h {
        for _ in 0..10 {
            if GetForegroundWindow() == h {
                if reduite {
                    let _ = ShowWindow(h, SW_SHOWMINNOACTIVE);
                }
                if !avant.is_invalid() {
                    let _ = SetForegroundWindow(avant);
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    r
}
/// Apple Music refuse l'avancement demandé par Windows. On déplace donc son propre curseur,
/// comme le ferait un lecteur d'écran. Une mise à jour d'Apple peut casser ça.
fn avance_apple(appli: &str, k: f64) -> Result<bool> {
    unsafe {
        let ui = discret()?;
        for (h, _) in fenetres(appli, "") {
            let Ok(r) = ui.ElementFromHandle(h) else { continue };
            for id in ["LCDScrubber", "Scrubber"] {
                let c = ui.CreatePropertyCondition(UIA_AutomationIdPropertyId, &windows::Win32::System::Variant::VARIANT::from(BSTR::from(id)))?;
                let Ok(e) = r.FindFirst(TreeScope_Descendants, &c) else { continue };
                let Ok(p) = e.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId) else { continue };
                let (a, b) = (p.CurrentMinimum()?, p.CurrentMaximum()?);
                if b > a && sans_deranger(h, || p.SetValue(a + (b - a) * k.clamp(0., 1.))).is_ok() {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// Bouton à bascule d'Apple Music (aléatoire, répétition). Renvoie son état, après l'avoir pressé si demandé.
fn bouton_apple(appli: &str, id: &str, presse: bool) -> Option<u8> {
    unsafe {
        let ui = discret().ok()?;
        for (h, _) in fenetres(appli, "") {
            let Ok(r) = ui.ElementFromHandle(h) else { continue };
            let c = ui.CreatePropertyCondition(UIA_AutomationIdPropertyId, &windows::Win32::System::Variant::VARIANT::from(BSTR::from(id))).ok()?;
            let Ok(e) = r.FindFirst(TreeScope_Descendants, &c) else { continue };
            let Ok(p) = e.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId) else { continue };
            if presse {
                sans_deranger(h, || p.Toggle()).ok()?;
            }
            return p.CurrentToggleState().ok().map(|s| s.0.clamp(0, 2) as u8);
        }
    }
    None
}

fn code(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
/// Cherche la page chez Apple. Un résultat n'est gardé que si le titre et l'artiste collent.
fn page_apple(m: &Media) -> Option<String> {
    let mut b = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(&mut b) } as usize;
    let loc = String::from_utf16_lossy(&b[..n.saturating_sub(1)]);
    let pays = loc.rsplit('-').next().filter(|p| p.len() == 2 && p.bytes().all(|c| c.is_ascii_alphabetic())).unwrap_or("FR").to_string();
    let url = format!("https://itunes.apple.com/search?media=music&entity=song&limit=25&country={pays}&term={}", code(&format!("{} {}", m.titre, m.artiste)));
    let txt = windows::Web::Http::HttpClient::new().ok()?.GetStringAsync(&windows::Foundation::Uri::CreateUri(&HSTRING::from(url)).ok()?).ok()?.get().ok()?.to_string();
    lien_dans(&txt, m)
}
pub fn lance(u: &str) -> bool {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(u), None, None, SW_SHOWNORMAL) }.0 as isize > 32
}
/// Remet devant l'onglet qui joue. On ne fouille que la barre d'onglets, jamais le contenu des pages.
fn choisit_onglet(h: HWND, titre: &str) -> bool {
    let debut = Instant::now();
    let titre = titre.to_lowercase();
    let essai = || -> Result<bool> {
        unsafe {
            let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_ALL)?;
            let w = ui.ControlViewWalker()?;
            let mut file = std::collections::VecDeque::from([ui.ElementFromHandle(h)?]);
            let mut vus = 0;
            while let Some(p) = file.pop_front() {
                let mut e = w.GetFirstChildElement(&p).ok();
                while let Some(x) = e {
                    vus += 1;
                    if vus > 3000 || debut.elapsed() > Duration::from_secs(3) {
                        return Ok(false);
                    }
                    let t = x.CurrentControlType().unwrap_or_default();
                    if t == UIA_TabItemControlTypeId && x.CurrentName().map(|n| n.to_string().to_lowercase().contains(&titre)).unwrap_or(false) {
                        if let Ok(s) = x.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId) {
                            if s.Select().is_ok() {
                                return Ok(true);
                            }
                        }
                        if let Ok(i) = x.GetCurrentPatternAs::<IUIAutomationLegacyIAccessiblePattern>(UIA_LegacyIAccessiblePatternId) {
                            return Ok(i.DoDefaultAction().is_ok());
                        }
                        return Ok(false);
                    }
                    let suite = w.GetNextSiblingElement(&x).ok();
                    if t != UIA_DocumentControlTypeId && t != UIA_TabItemControlTypeId {
                        file.push_back(x);
                    }
                    e = suite;
                }
            }
        }
        Ok(false)
    };
    essai().unwrap_or(false)
}
fn devant(h: HWND) {
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        let _ = SetForegroundWindow(h);
    }
}
fn ouvre(m: Media) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if est_apple(&m.appli) && LIENS.load(Relaxed) {
            if let Some(u) = page_apple(&m) {
                // Ces adresses forcent l'appli Apple Music. On ne tente que celles que ce PC connaît.
                let connue = |p: &str| {
                    let mut k = HKEY::default();
                    let ok = RegOpenKeyExW(HKEY_CLASSES_ROOT, &HSTRING::from(p), None, KEY_READ, &mut k).is_ok();
                    if ok {
                        let _ = RegCloseKey(k);
                    }
                    ok
                };
                let p = ["musics", "music", "itmss"].into_iter().find(|p| connue(p)).unwrap_or("https");
                if lance(&u.replacen("https://", &format!("{p}://"), 1)) {
                    return;
                }
            }
        }
        let f = fenetres(&m.appli, &m.titre);
        if let Some((h, _)) = f.iter().find(|x| x.1) {
            devant(*h); // l'onglet est déjà celui affiché
        } else if let Some((premiere, _)) = f.first() {
            // On passe devant tout de suite, puis on cherche l'onglet, dans toutes les fenêtres.
            devant(*premiere);
            if !est_apple(&m.appli) && m.titre.chars().count() > 2 {
                if let Some((h, _)) = f.iter().find(|x| choisit_onglet(x.0, &m.titre)) {
                    devant(*h);
                }
            }
        } else if m.appli.contains('!') {
            lance(&format!("shell:AppsFolder\\{}", m.appli));
        }
    }
}

fn joue(s: &Session) -> bool {
    s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).map(|p| p == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing).unwrap_or(false)
}
/// Garde la même appli tant qu'elle joue, sinon prend celle qui joue, sinon celle que Windows met en avant.
fn choisit(g: &Gestion, avant: &str) -> Option<Session> {
    let toutes: Vec<Session> = g.GetSessions().ok()?.into_iter().collect();
    let id = |s: &Session| s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
    toutes.iter().find(|s| id(s) == avant && joue(s))
        .or_else(|| toutes.iter().find(|s| joue(s)))
        .or_else(|| toutes.iter().find(|s| id(s) == avant))
        .cloned()
        .or_else(|| g.GetCurrentSession().ok())
}
fn image(s: &Session) -> Result<Vec<u8>> {
    let f = s.TryGetMediaPropertiesAsync()?.get()?.Thumbnail()?.OpenReadAsync()?.get()?;
    let n = f.Size()?.min(16 << 20) as u32;
    let r = DataReader::CreateDataReader(&f)?;
    let lu = r.LoadAsync(n)?.get()?;
    let mut b = vec![0u8; lu as usize];
    r.ReadBytes(&mut b)?;
    Ok(b)
}
fn lit(s: &Session) -> Result<Media> {
    let p = s.TryGetMediaPropertiesAsync()?.get()?;
    let mut m = Media { present: true, titre: p.Title()?.to_string(), artiste: p.Artist()?.to_string(), joue: joue(s), teinte: [90, 90, 98], ..Default::default() };
    m.appli = s.SourceAppUserModelId()?.to_string();
    m.album = p.AlbumTitle().map(|a| a.to_string()).unwrap_or_default();
    if est_apple(&m.appli) {
        // Apple Music range parfois « Artiste — Album » dans le nom de l'artiste.
        if let Some((a, b)) = m.artiste.clone().split_once(" — ") {
            m.artiste = a.trim().into();
            if m.album.is_empty() {
                m.album = b.trim().into();
            }
        }
    }
    if m.titre.is_empty() {
        m.titre = crate::langue::tr("Lecture en cours").into();
    }
    if let Ok(t) = s.GetTimelineProperties() {
        let sec = |x: Result<windows::Foundation::TimeSpan>| x.map(|v| v.Duration as f64 / 1e7).unwrap_or(0.);
        let debut = sec(t.StartTime());
        m.duree = (sec(t.EndTime()) - debut).max(0.);
        m.pos = sec(t.Position()) - debut;
        if m.joue {
            // Windows donne la position au moment de sa dernière mise à jour : on rattrape le temps écoulé.
            let maintenant = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.) + 11_644_473_600.;
            let maj = t.LastUpdatedTime().map(|d| d.UniversalTime as f64 / 1e7).unwrap_or(0.);
            let ecart = maintenant - maj;
            if maj > 1e9 && ecart > 0. && ecart < 86_400. {
                m.pos += ecart;
            }
        }
        m.pos = m.pos.clamp(0., m.duree.max(0.));
    }
    if let Ok(i) = s.GetPlaybackInfo() {
        let c = i.Controls().ok();
        if c.as_ref().and_then(|c| c.IsShuffleEnabled().ok()) == Some(true) {
            m.aleatoire = Some(i.IsShuffleActive().and_then(|v| v.Value()).unwrap_or(false));
        }
        if c.as_ref().and_then(|c| c.IsRepeatEnabled().ok()) == Some(true) {
            m.repete = Some(match i.AutoRepeatMode().and_then(|v| v.Value()).unwrap_or_default() {
                MediaPlaybackAutoRepeatMode::List => 1,
                MediaPlaybackAutoRepeatMode::Track => 2,
                _ => 0,
            });
        }
    }
    m.peut_chercher = s.GetPlaybackInfo().and_then(|i| i.Controls()).and_then(|c| c.IsPlaybackPositionEnabled()).unwrap_or(false) || est_apple(&m.appli);
    Ok(m)
}

pub fn boucle(rx: Receiver<Cmd>, partage: Arc<Mutex<Etat>>, previens: impl Fn(), demo: bool) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let mut gestion: Option<Gestion> = None;
    let mut app = String::new();
    let mut cle = String::new();
    let mut essais = 0u32;
    let mut echecs = 0u32;
    let mut pochette: (Option<Arc<tiny_skia::Pixmap>>, [u8; 3]) = (None, [90, 90, 98]);
    let mut session: Option<Session> = None;
    let mut connus: HashMap<u32, bool> = HashMap::new();
    let mut connus_de = String::new();
    let mut tour = 0u32;
    let mut apple: (Option<bool>, Option<u8>) = (None, None);
    let mut apple_vu: Option<Instant> = None;
    loop {
        let mut cmds = vec![];
        match rx.recv_timeout(Duration::from_millis(500)) {
            Ok(c) => cmds.push(c),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        cmds.extend(rx.try_iter());
        // Un glissé envoie beaucoup de positions : seule la dernière compte.
        let der_vol = cmds.iter().rposition(|c| matches!(c, Cmd::Volume(_)));
        let der_pos = cmds.iter().rposition(|c| matches!(c, Cmd::Position(_)));
        let agi = !cmds.is_empty();
        for (i, c) in cmds.into_iter().enumerate() {
            let s = session.as_ref();
            match c {
                Cmd::Volume(v) if Some(i) == der_vol => {
                    let l = if VOL_PC.load(Relaxed) { vec![] } else { volumes_appli(&app, &mut connus) };
                    for a in &l {
                        unsafe {
                            let _ = a.SetMasterVolume(v.clamp(0., 1.), std::ptr::null());
                            if v > 0. {
                                let _ = a.SetMute(false, std::ptr::null());
                            }
                        }
                    }
                    if let (true, Ok(e)) = (l.is_empty(), sortie(eRender)) {
                        unsafe {
                            let _ = e.SetMasterVolumeLevelScalar(v.clamp(0., 1.), std::ptr::null());
                            if v > 0. {
                                let _ = e.SetMute(false, std::ptr::null());
                            }
                        }
                    }
                }
                Cmd::Position(p) if Some(i) == der_pos => {
                    let duree = partage.lock().unwrap().media.duree;
                    if est_apple(&app) {
                        let _ = avance_apple(&app, if duree > 0. { p / duree } else { 0. });
                    } else if let Some(s) = s {
                        let debut = s.GetTimelineProperties().and_then(|t| t.StartTime()).map(|d| d.Duration).unwrap_or(0);
                        let _ = s.TryChangePlaybackPositionAsync(debut + (p * 1e7) as i64).and_then(|a| a.get());
                    }
                }
                Cmd::Ouvre => {
                    let m = partage.lock().unwrap().media.clone();
                    std::thread::spawn(move || ouvre(m));
                }
                Cmd::Muet if !VOL_PC.load(Relaxed) && !volumes_appli(&app, &mut connus).is_empty() => {
                    let l = volumes_appli(&app, &mut connus);
                    let on = unsafe { l[0].GetMute() }.map(|b| b.as_bool()).unwrap_or(false);
                    for a in &l {
                        unsafe {
                            let _ = a.SetMute(!on, std::ptr::null());
                        }
                    }
                }
                Cmd::Muet | Cmd::Micro => {
                    if let Ok(e) = sortie(if matches!(c, Cmd::Micro) { eCapture } else { eRender }) {
                        unsafe {
                            let _ = e.GetMute().and_then(|m| e.SetMute(!m.as_bool(), std::ptr::null()));
                        }
                    }
                }
                Cmd::Aleatoire => {
                    let avant = partage.lock().unwrap().media.aleatoire.unwrap_or(false);
                    let par_windows = s.is_some_and(|s| s.GetPlaybackInfo().and_then(|i| i.Controls()).and_then(|c| c.IsShuffleEnabled()).unwrap_or(false));
                    if par_windows {
                        drop(s.map(|s| s.TryChangeShuffleActiveAsync(!avant).and_then(|a| a.get())));
                    } else if est_apple(&app) {
                        apple.0 = bouton_apple(&app, "ShuffleButton", true).map(|v| v > 0);
                    }
                }
                Cmd::Repete => {
                    let avant = partage.lock().unwrap().media.repete.unwrap_or(0);
                    let par_windows = s.is_some_and(|s| s.GetPlaybackInfo().and_then(|i| i.Controls()).and_then(|c| c.IsRepeatEnabled()).unwrap_or(false));
                    if par_windows {
                        let n = match avant {
                            0 => MediaPlaybackAutoRepeatMode::List,
                            1 => MediaPlaybackAutoRepeatMode::Track,
                            _ => MediaPlaybackAutoRepeatMode::None,
                        };
                        drop(s.map(|s| s.TryChangeAutoRepeatModeAsync(n).and_then(|a| a.get())));
                    } else if est_apple(&app) {
                        apple.1 = bouton_apple(&app, "RepeatButton", true);
                    }
                }
                Cmd::LecturePause => drop(s.map(|s| s.TryTogglePlayPauseAsync().and_then(|a| a.get()))),
                Cmd::Suivant => drop(s.map(|s| s.TrySkipNextAsync().and_then(|a| a.get()))),
                Cmd::Precedent => drop(s.map(|s| s.TrySkipPreviousAsync().and_then(|a| a.get()))),
                _ => {}
            }
        }
        if agi {
            std::thread::sleep(Duration::from_millis(120)); // laisse l'appli réagir avant de relire
        }
        let mut m = if demo {
            let avant = partage.lock().unwrap();
            let mut m = crate::ui::demo();
            m.pos = (avant.media.pos + avant.vu.elapsed().as_secs_f64()) % m.duree;
            m
        } else {
            if gestion.is_none() {
                gestion = Gestion::RequestAsync().and_then(|a| a.get()).ok();
            }
            session = gestion.as_ref().and_then(|g| choisit(g, &app));
            match session.as_ref().map(|s| (s, lit(s))) {
                Some((s, Ok(m))) => {
                    echecs = 0;
                    app = s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
                    m
                }
                // Entre deux morceaux, l'appli ne répond pas toujours : on garde l'ancien un instant.
                Some(_) if echecs < 4 => {
                    echecs += 1;
                    let e = partage.lock().unwrap();
                    let mut m = e.media.clone();
                    if m.joue {
                        m.pos += e.vu.elapsed().as_secs_f64();
                    }
                    m
                }
                _ => Media::default(),
            }
        };
        // Lire ces boutons coûte un peu : seulement quand la version large est ouverte.
        if m.present && est_apple(&m.appli) && !demo {
            if GRANDE.load(Relaxed) && apple_vu.is_none_or(|t| t.elapsed() > Duration::from_secs(4)) {
                apple = (bouton_apple(&m.appli, "ShuffleButton", false).map(|v| v > 0), bouton_apple(&m.appli, "RepeatButton", false));
                apple_vu = Some(Instant::now());
            }
            m.aleatoire = m.aleatoire.or(apple.0);
            m.repete = m.repete.or(apple.1);
        }
        if !demo {
            let k = format!("{app}\u{1}{}\u{1}{}", m.titre, m.artiste);
            if k != cle {
                cle = k;
                essais = 0;
            }
            // La pochette arrive souvent un peu après le titre : on relit plusieurs fois.
            if m.present && matches!(essais, 0 | 2 | 6 | 14) {
                match session.as_ref().and_then(|s| image(s).ok()).and_then(|b| lit_pochette(&b)) {
                    Some((p, t)) => pochette = (Some(Arc::new(p)), t),
                    None if essais >= 2 => pochette = (None, [90, 90, 98]),
                    None => {}
                }
            }
            essais = essais.saturating_add(1);
            if m.present {
                m.pochette = pochette.0.clone();
                m.teinte = pochette.1;
            }
        }
        // Les numéros de processus sont recyclés par Windows : on oublie la liste de temps en temps.
        tour = tour.wrapping_add(1);
        if connus_de != app || tour % 60 == 0 {
            connus.clear();
            connus_de = app.clone();
        }
        let l = if VOL_PC.load(Relaxed) || !m.present { vec![] } else { volumes_appli(&app, &mut connus) };
        let vol_appli = !l.is_empty();
        let (vol, muet) = match l.first() {
            Some(a) => unsafe { (a.GetMasterVolume().unwrap_or(0.), a.GetMute().map(|b| b.as_bool()).unwrap_or(false)) },
            None => sortie(eRender).map(|e| unsafe { (e.GetMasterVolumeLevelScalar().unwrap_or(0.), e.GetMute().map(|b| b.as_bool()).unwrap_or(false)) }).unwrap_or((0.5, false)),
        };
        let micro_coupe = sortie(eCapture).and_then(|e| unsafe { e.GetMute() }).map(|b| b.as_bool()).unwrap_or(false);
        *partage.lock().unwrap() = Etat { media: m, vu: Instant::now(), vol, muet, micro_coupe, vol_appli };
        previens();
    }
}

