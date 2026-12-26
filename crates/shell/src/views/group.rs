//! A group's container: the shortcuts it holds, and the picker that adds to it.
use super::bar::fit;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{GroupItem, GroupSet};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::rc::Rc;

const PAD: f32 = 18.0;
const COLS: usize = 4;
const TILE_W: f32 = 86.0;
const TILE_H: f32 = 88.0;
/// One app in the picker.
const PICK_ROW: f32 = 44.0;

/// The name a group goes by, even before it is given one.
pub fn name(st: &State, set: GroupSet, id: u16) -> String {
    st.cfg.find_group(set, id).map_or_else(|| tr("Group").to_string(), |g| if g.name.is_empty() { tr("Group").to_string() } else { g.name.clone() })
}

/// Whether a target is an address rather than an app or a path.
fn is_url(t: &str) -> bool {
    t.contains("://") || t.starts_with("ms-")
}

/// What a click on a shortcut does: a known app is opened or switched to, anything else opened directly.
pub fn launch(st: &State, target: &str) -> Act {
    if st.app(target).is_some() {
        Act::App(target.into())
    } else {
        Act::Url(target.into())
    }
}

pub fn icon(target: &str) -> IconRef {
    if is_url(target) {
        IconRef::Glyph(g::GLOBE)
    } else if target.contains(":\\") || target.starts_with("\\\\") {
        IconRef::File(target.into())
    } else {
        IconRef::App(target.into())
    }
}

/// The name shown under a shortcut: one of its own, or the app's or file's.
pub fn label(st: &State, item: &GroupItem) -> String {
    if !item.label.is_empty() {
        return item.label.clone();
    }
    if is_url(&item.target) {
        return item.target.clone();
    }
    st.app_name(&item.target)
}

pub fn size(st: &State, ctx: Ctx, id: u16) -> (f32, f32) {
    let n = st.cfg.bar.group(id).map_or(0, |g| g.items.len());
    let rows = n.div_ceil(COLS).max(1) as f32;
    let w = COLS as f32 * TILE_W + PAD * 2.0;
    let h = if n == 0 { PAD + 26.0 + 8.0 + 120.0 + PAD } else { PAD + 26.0 + 8.0 + rows * TILE_H + PAD };
    (w, h.min(ctx.h - 90.0))
}

pub fn draw(ui: &mut Ui, id: u16) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(26.0);
    ui.icon_button(head.cut_right(28.0).center(26.0, 26.0), g::EDIT, tr("Edit group"), Act::Open(What::Settings(Page::Groups)));
    ui.text(&name(st, GroupSet::Bar, id), head, 15.0, 600, c.text);
    a.cut_top(8.0);
    let Some(g) = st.cfg.bar.group(id) else { return };
    if g.items.is_empty() {
        let b = a.cut_bottom(36.0);
        ui.button(b, Some(g::ADD), tr("Add shortcuts"), Kind::Normal, Act::Open(What::GroupPick(GroupSet::Bar, id)));
        a.cut_bottom(10.0);
        ui.empty(a, g::FOLDER, tr("No shortcuts yet"), tr("Apps, files and addresses, together"));
        return;
    }
    let rows = g.items.len().div_ceil(COLS) as f32;
    ui.out.body = Some((a, rows * TILE_H));
}

pub fn body(ui: &mut Ui, id: u16) {
    let Some(g) = ui.st.cfg.bar.group(id) else { return };
    let mut a = ui.p.area();
    for row in g.items.chunks(COLS) {
        for (item, r) in row.iter().zip(a.cut_top(TILE_H).columns(COLS, 0.0)) {
            tile(ui, r, item);
        }
    }
}

fn tile(ui: &mut Ui, r: Rect, item: &GroupItem) {
    let q = r.inset(4.0, 3.0);
    let name = label(ui.st, item);
    let s = ui.spot(q, &name, 16.0, launch(ui.st, &item.target));
    s.tip = Some(name.clone());
    ui.picture(&icon(&item.target), rect(q.cx() - 20.0, q.y + 10.0, 40.0, 40.0));
    let shown = fit(ui.p.shared(), &name, 12.0, 400, q.w - 10.0);
    ui.center(&shown, rect(q.x + 5.0, q.bottom() - 26.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

// The picker: choosing apps, files and addresses to add to a group.

fn folded(s: &str) -> String {
    s.chars().flat_map(|c| smooth_core::search::fold(c).to_lowercase()).collect()
}

/// The apps the picker shows, narrowed by what has been typed.
fn pick_apps(st: &State) -> Vec<&smooth_platform::apps::App> {
    let q = folded(st.draft(Field::GroupSearch).trim());
    st.apps.iter().filter(|a| q.is_empty() || folded(&a.name).contains(&q)).collect()
}

pub fn pick_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let list = (pick_apps(st).len() as f32 * PICK_ROW).max(PICK_ROW);
    (460.0f32.min(ctx.w - 24.0), (PAD + 26.0 + 10.0 + 38.0 + 10.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 90.0))
}

pub fn pick(ui: &mut Ui, set: GroupSet, id: u16) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(26.0);
    ui.icon_button(head.cut_right(28.0).center(26.0, 26.0), g::CLOSE, tr("Close"), Act::Close);
    ui.text(&format!("{} {}", tr("Add to"), name(st, set, id)), head, 15.0, 600, c.text);
    a.cut_top(10.0);
    ui.field(a.cut_top(38.0), Field::GroupSearch, tr("Search apps"), Some(g::SEARCH), 13.5);
    a.cut_top(10.0);
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let add_w = ui.p.measure(tr("Add"), 13.0, 600) + 32.0;
    let add = foot.cut_right(add_w);
    ui.button(add, None, tr("Add"), Kind::Primary, Act::Submit(Field::GroupTarget));
    foot.cut_right(8.0);
    ui.field(foot, Field::GroupTarget, tr("Or paste a path or address"), None, 13.0);
    let list = pick_apps(st).len() as f32 * PICK_ROW;
    ui.out.body = Some((a, list.max(PICK_ROW)));
}

pub fn pick_body(ui: &mut Ui, set: GroupSet, id: u16) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let added = st.cfg.find_group(set, id).map_or(&[][..], |g| &g.items);
    for app in pick_apps(st) {
        let r = a.cut_top(PICK_ROW).inset(0.0, 2.0);
        let have = added.iter().any(|i| i.target == app.id);
        let mut q = r.inset(8.0, 0.0);
        let mark = q.cut_right(24.0);
        if have {
            ui.p.icon(g::CHECK, mark, 14.0, c.good);
        }
        ui.picture(&IconRef::App(app.id.clone()), q.cut_left(28.0).center(26.0, 26.0));
        q.cut_left(10.0);
        ui.text(&app.name, q, 13.0, 400, c.text);
        let target = app.id.clone();
        let act = Act::Set(Rc::new(move |cfg| {
            if let Some(g) = cfg.find_group_mut(set, id) {
                if !g.items.iter().any(|i| i.target == target) {
                    g.items.push(GroupItem { target: target.clone(), label: String::new() });
                }
            }
        }));
        let s = ui.spot(r, &app.name, 12.0, act);
        s.detail = tr("Add to group").into();
    }
}
