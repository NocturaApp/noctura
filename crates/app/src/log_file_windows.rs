//! Pe Windows, versiunea finală n-are consolă, deci tot ce scrie aplicația cu
//! `eprintln!` se pierdea. Îl trimitem în `%APPDATA%\Noctura\noctura.log`, ca o
//! problemă văzută doar pe Windows (de exemplu un click pierdut) să se poată citi
//! după aceea. Jurnalul de data trecută rămâne în `noctura-prev.log`.

use std::fs::{self, File};
use std::os::windows::io::IntoRawHandle;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Console::{STD_ERROR_HANDLE, SetStdHandle};

pub fn send_errors_to_file() {
    let Some(dir) = dirs::data_dir() else {
        return;
    };
    let dir = dir.join("Noctura");
    let _ = fs::create_dir_all(&dir);
    let _ = fs::rename(dir.join("noctura.log"), dir.join("noctura-prev.log"));
    let Ok(file) = File::create(dir.join("noctura.log")) else {
        return;
    };
    // `eprintln!` cere la fiecare scriere ieșirea de erori a procesului, deci de
    // acum scrie în fișier. Fișierul rămâne deschis cât trăiește aplicația.
    let handle = HANDLE(file.into_raw_handle());
    // SAFETY: `handle` e un fișier deschis, pe care nu-l mai închide nimeni.
    let _ = unsafe { SetStdHandle(STD_ERROR_HANDLE, handle) };
}
