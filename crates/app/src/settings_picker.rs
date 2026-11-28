//! Fereastra sistemului pentru ales un fișier sau un folder, folosită de
//! „Alege fișier JSON” (surse) și de „Alege…” (folderul pentru filme).
//! Răspunsul vine mai târziu, după ce omul închide fereastra; de aceea așteptăm
//! într-o sarcină separată și abia apoi scriem calea în `Noctura`.

use gpui::{Context, PathPromptOptions};

use crate::noctura::Noctura;

/// `folder` alege între un folder și un fișier. `then` primește calea aleasă,
/// ca text; dacă omul renunță, nu se întâmplă nimic.
pub fn pick_path(
    folder: bool,
    then: fn(&mut Noctura, String, &mut Context<Noctura>),
    cx: &mut Context<Noctura>,
) {
    let options = PathPromptOptions {
        files: !folder,
        directories: folder,
        multiple: false,
        prompt: None,
    };
    let answer = cx.prompt_for_paths(options);
    cx.spawn(async move |this, cx| {
        let Ok(Ok(Some(paths))) = answer.await else {
            return;
        };
        let Some(path) = paths.first() else {
            return;
        };
        let text = path.display().to_string();
        // Dacă fereastra aplicației s-a închis între timp, nu mai avem unde scrie calea.
        let _ = this.update(cx, |noctura, cx| {
            then(noctura, text, cx);
            cx.notify();
        });
    })
    .detach();
}
