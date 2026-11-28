//! Semnul de la capătul unei grile: când ajunge aproape de marginea de jos a
//! ferestrei, cere pagina următoare (`more`). E un `canvas` gol de un pixel; GPUI
//! îl așază la fiecare desenare, inclusiv la derulare, și atunci îi aflăm locul.

use gpui::{App, Bounds, Canvas, Context, Pixels, Styled, Window, canvas, px};

use crate::noctura::Noctura;

/// Cu cât înainte de capăt începe cererea, ca titlurile să vină până ajunge omul acolo.
const AHEAD: f32 = 900.;

pub fn load_more(
    more: fn(&mut Noctura, &mut Context<Noctura>),
    cx: &mut Context<Noctura>,
) -> Canvas<()> {
    let noctura = cx.entity().downgrade();
    let check = move |bounds: Bounds<Pixels>, window: &mut Window, app: &mut App| {
        if bounds.top() > window.viewport_size().height + px(AHEAD) {
            return;
        }
        let noctura = noctura.clone();
        // În timpul desenării nu putem schimba `Noctura`; o facem imediat după.
        app.defer(move |app| {
            let _ = noctura.update(app, |noctura, cx| more(noctura, cx));
        });
    };
    canvas(check, |_, _, _, _| {}).w_full().h(px(1.))
}
