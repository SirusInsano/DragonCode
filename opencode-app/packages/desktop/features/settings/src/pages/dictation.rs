//! Settings › Preferences › Ditado: which engine turns the microphone into words and, for
//! Google Gemini Transcribe 1, the API key stored only on this PC.

use opencode_ui::focus::FocusExt;
use opencode_ui::palette::{Pal, kit};
use opencode_ui::style::UI;
use opencode_ui::widgets;
use rune::{Color, El, TextEdit, Tx, col, row, text};
use rune_kit::{ButtonVariant, TextInput};

use super::{BODY, NAME};
use crate::host::SettingsHost;

const KEY_URL: &str = "https://aistudio.google.com/app/apikey";

/// The Google key field while it is being typed.
#[derive(Default)]
pub struct State {
    pub key: TextEdit,
}

impl State {
    pub fn blur(&mut self) {
        self.key.focused = false;
    }
}

fn touch(_s: &mut dyn SettingsHost, tx: &mut Tx) {
    tx.instant();
}

fn engine_radio<H: SettingsHost + 'static>(p: &Pal, key: &str, label: &str, id: &'static str, on: bool) -> El {
    row()
        .key(key.to_owned())
        .role("radio")
        .focus_selected(on)
        .focus_default(p)
        .h(24.0)
        .px(10.0)
        .center()
        .radius(4.0)
        .fill(if on { p.bg_base } else { Color::TRANSPARENT })
        .hover(if on { p.bg_base } else { p.hover })
        .child(text(label.to_owned()).font(UI).color(if on { p.text } else { p.muted }))
        .on_press(move |s: &mut H, tx: &mut Tx| s.set_dictation_engine(id, tx))
}

fn engine_row<H: SettingsHost + 'static>(s: &H, p: &Pal) -> El {
    let current = s.dictation_engine();
    let group = row()
        .key("settings-dictation-engine")
        .role("radiogroup")
        .focus_group()
        .gap(2.0)
        .padding(2.0)
        .radius(6.0)
        .fill(p.layer2)
        .child(engine_radio::<H>(p, "settings-dictation-engine-hex", "Local (Hex)", "hex", current != "google"))
        .child(engine_radio::<H>(p, "settings-dictation-engine-google", "Google Transcribe 1", "google", current == "google"));
    let about = crate::rows::about(
        p,
        "Local roda no seu PC com o Hex e baixa o modelo na primeira vez. Google usa o Gemini Transcribe 1 na nuvem e precisa de uma API key.",
    )
    .key("about");
    let heading = text("Motor de ditado").key("title").font(NAME).color(p.text).wrap();
    row()
        .key("setting-dictation-engine")
        .w_full()
        .gap(16.0)
        .py(20.0)
        .center_y()
        .child(col().grow(1.0).shrink().min_w(0.0).gap(4.0).child(heading).child(about))
        .child(row().key("control").justify_end().child(group))
}

fn key_row<H: SettingsHost + 'static>(s: &H, p: &Pal) -> El {
    let saved = s.dictation_has_key();
    let edit = &s.settings_pages().dictation.key;
    let field = TextInput::new(edit)
        .placeholder("Cole aqui a API key (AIza...)".to_owned())
        .label("API key do Google".to_owned())
        .width(if crate::rows_wrap() { None } else { Some(220.0) })
        .height(28.0)
        .plain()
        .text_style(UI)
        .selection_style(p.field_selection)
        .on_edit(|s: &mut H| -> &mut TextEdit { &mut s.settings_pages_mut().dictation.key })
        .on_change(|s: &mut H, tx: &mut Tx| touch(s, tx))
        .build(&kit(p));
    let save = widgets::button("Salvar", ButtonVariant::Submit)
        .on_press(|s: &mut H, tx: &mut Tx| {
            let key = s.settings_pages().dictation.key.text.trim().to_owned();
            s.save_dictation_key(&key, tx);
        })
        .build(&kit(p))
        .key("settings-dictation-key-save");
    let get = widgets::button("Pegar key", ButtonVariant::Neutral)
        .on_press(|s: &mut H, tx: &mut Tx| s.open_external(KEY_URL, tx))
        .build(&kit(p))
        .key("settings-dictation-key-get");
    let controls = row().key("control").w_full().gap(8.0).center_y().child(field).child(save).child(get);
    col()
        .key("setting-dictation-key")
        .w_full()
        .gap(8.0)
        .py(20.0)
        .child(text("API key do Google").key("title").font(NAME).color(p.text))
        .child(
            text("Fica salva so neste PC, fora do look exportavel. Gere a sua no Google AI Studio.")
                .key("about")
                .font(BODY)
                .color(p.muted)
                .wrap(),
        )
        .child(controls)
        .child(
            text(if saved { "Key salva" } else { "Sem key" })
                .key("settings-dictation-key-status")
                .font(UI)
                .color(if saved { p.muted } else { p.danger }),
        )
}

/// The Ditado section shown on Settings › Preferences.
pub fn section<H: SettingsHost + 'static>(s: &H, p: &Pal) -> El {
    let mut rows = vec![engine_row::<H>(s, p)];
    if s.dictation_engine() == "google" {
        rows.push(key_row::<H>(s, p));
    }
    let list = crate::list(p, "settings-dictation-list", rows);
    col()
        .key("settings-dictation-section")
        .w_full()
        .gap(16.0)
        .child(text("Ditado").font(NAME).color(p.text))
        .child(list)
}
