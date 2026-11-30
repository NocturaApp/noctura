//! Lacătul unui cadru pe Windows. mpv scrie cadrul pe dispozitivul D3D11 al nostru,
//! iar GPUI îl citește pe al lui; fără lacăt, fereastra arăta cadre pe jumătate
//! scrise (un triunghi din cadru, cadre negre, subtitrări dublate). Lacătul e un
//! „keyed mutex” al texturii, cu cheia 0: îl ține mpv cât scrie și GPUI cât desenează.

use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::IDXGIKeyedMutex;
use windows::core::Interface;

/// Cât așteptăm ca GPUI să termine cu cadrul; altfel sărim peste unul.
const TIMEOUT_MS: u32 = 100;

pub struct FrameLock(IDXGIKeyedMutex);

impl FrameLock {
    pub fn new(texture: &ID3D11Texture2D) -> Option<FrameLock> {
        texture.cast().ok().map(FrameLock)
    }

    /// Adevărat dacă l-am luat; atunci trebuie dat înapoi cu `release`.
    pub fn acquire(&self) -> bool {
        // Prin tabela de funcții: varianta din `windows` ia `WAIT_TIMEOUT` drept
        // reușită, iar atunci am scrie peste un cadru pe care GPUI încă îl citește.
        let acquire = Interface::vtable(&self.0).AcquireSync;
        // SAFETY: `self.0` e un keyed mutex valid, al texturii noastre.
        let result = unsafe { acquire(Interface::as_raw(&self.0), 0, TIMEOUT_MS) };
        result.0 == 0
    }

    pub fn release(&self) {
        // SAFETY: îl ținem, din `acquire`.
        let _ = unsafe { self.0.ReleaseSync(0) };
    }
}
