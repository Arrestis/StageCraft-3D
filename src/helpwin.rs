// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The built-in User & Operator Manual (F1 or File › Manual): the same text as the PDF
//! manual and docs/MANUAL.md, built into the program so it works offline. Chapters on the
//! left, search at the top.

use crate::app::*;
use crate::panels::ACCENT;
use egui::{Color32, RichText};

const MANUAL: &str = include_str!("../docs/manual/manual.txt");

struct Chapter {
    title: &'static str,
    lines: Vec<&'static str>,
}

fn chapters() -> Vec<Chapter> {
    let mut out: Vec<Chapter> = Vec::new();
    for line in MANUAL.lines() {
        if let Some(t) = line.strip_prefix("# ") {
            out.push(Chapter { title: t.trim(), lines: Vec::new() });
        } else if let Some(c) = out.last_mut() {
            c.lines.push(line);
        }
    }
    out
}

impl App {
    pub fn help_window(&mut self, ctx: &egui::Context) {
        if !self.show_rt.help_open {
            return;
        }
        let chs = chapters();
        let mut open = true;
        // 1 = open the Text to Object window, 2 = with Build Keywords.
        let mut open_text = 0;
        let version = env!("CARGO_PKG_VERSION");
        egui::Window::new("📖 Stagecraft 3D – User & Operator Manual").open(&mut open).default_width(900.0).default_height(620.0).resizable(true).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("🔍");
                ui.add(egui::TextEdit::singleline(&mut self.show_rt.help_search).hint_text("Search the manual").desired_width(260.0));
                ui.label(RichText::new(format!("Version {version} · the PDF manual comes with every download")).size(11.0).color(Color32::from_gray(150)));
            });
            ui.separator();
            let q = self.show_rt.help_search.to_lowercase();
            egui::Panel::left("help_toc").resizable(true).default_size(230.0).show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("toc").show(ui, |ui| {
                    for (i, c) in chs.iter().enumerate() {
                        let hits = if q.is_empty() { 0 } else { c.lines.iter().filter(|l| l.to_lowercase().contains(&q)).count() };
                        let label = if hits > 0 { format!("{}  ({hits})", c.title) } else { c.title.to_string() };
                        let mut t = RichText::new(label);
                        if !q.is_empty() && hits == 0 && !c.title.to_lowercase().contains(&q) {
                            t = t.color(Color32::from_gray(120));
                        }
                        if ui.selectable_label(self.show_rt.help_chapter == i, t).clicked() {
                            self.show_rt.help_chapter = i;
                        }
                    }
                });
            });
            egui::CentralPanel::default().show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("help_body").auto_shrink([false, false]).show(ui, |ui| {
                    let Some(c) = chs.get(self.show_rt.help_chapter.min(chs.len().saturating_sub(1))) else { return };
                    ui.label(RichText::new(c.title).size(22.0).strong().color(ACCENT));
                    ui.add_space(4.0);
                    let mut para = String::new();
                    let flush = |ui: &mut egui::Ui, para: &mut String| {
                        if !para.trim().is_empty() {
                            let hit = !q.is_empty() && para.to_lowercase().contains(&q);
                            let mut t = RichText::new(para.trim().to_string()).size(14.0);
                            if hit {
                                t = t.background_color(Color32::from_rgba_unmultiplied(230, 170, 70, 60));
                            }
                            ui.label(t);
                            ui.add_space(4.0);
                        }
                        para.clear();
                    };
                    let guide = c.title.to_lowercase().contains("text to object") || c.title.to_lowercase().contains("build keywords");
                    if guide {
                        ui.horizontal(|ui| {
                            if ui.button(RichText::new("✨ Open Text to Object").strong()).clicked() {
                                open_text = 1;
                            }
                            if ui.button("📖 Build Keywords to click").clicked() {
                                open_text = 2;
                            }
                        });
                        ui.add_space(4.0);
                    }
                    let mut table: Vec<Vec<String>> = Vec::new();
                    let show_table = |ui: &mut egui::Ui, table: &mut Vec<Vec<String>>| {
                        if table.is_empty() {
                            return;
                        }
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            for (k, row) in table.iter().enumerate() {
                                ui.horizontal_top(|ui| {
                                    let first = row.first().cloned().unwrap_or_default();
                                    let hit = !q.is_empty() && row.iter().any(|x| x.to_lowercase().contains(&q));
                                    let mark = |t: RichText| if hit { t.background_color(Color32::from_rgba_unmultiplied(230, 170, 70, 60)) } else { t };
                                    ui.scope(|ui| {
                                        ui.set_width(170.0);
                                        let t = RichText::new(first).size(13.5).strong();
                                        ui.add(egui::Label::new(mark(if k == 0 { t.color(ACCENT) } else { t })).wrap());
                                    });
                                    let rest = row.iter().skip(1).cloned().collect::<Vec<_>>().join("  ·  ");
                                    let t = RichText::new(rest).size(13.5);
                                    ui.add(egui::Label::new(mark(if k == 0 { t.color(ACCENT) } else { t })).wrap());
                                });
                            }
                        });
                        ui.add_space(4.0);
                        table.clear();
                    };
                    for raw in &c.lines {
                        let line = raw.trim().replace("@version", version);
                        if let Some(cells) = line.strip_prefix('|') {
                            flush(ui, &mut para);
                            table.push(cells.trim_end_matches('|').split('|').map(|x| x.trim().to_string()).collect());
                            continue;
                        }
                        show_table(ui, &mut table);
                        if line.is_empty() {
                            flush(ui, &mut para);
                        } else if let Some(h) = line.strip_prefix("## ") {
                            flush(ui, &mut para);
                            ui.add_space(6.0);
                            ui.label(RichText::new(h).size(17.0).strong());
                        } else if let Some(b) = line.strip_prefix("- ") {
                            flush(ui, &mut para);
                            let hit = !q.is_empty() && b.to_lowercase().contains(&q);
                            let mut t = RichText::new(format!("•  {b}")).size(14.0);
                            if hit {
                                t = t.background_color(Color32::from_rgba_unmultiplied(230, 170, 70, 60));
                            }
                            ui.label(t);
                        } else if let Some(tip) = line.strip_prefix("> ") {
                            flush(ui, &mut para);
                            egui::Frame::group(ui.style()).fill(Color32::from_rgba_unmultiplied(232, 170, 70, 30)).show(ui, |ui| {
                                ui.label(RichText::new(tip).italics().size(13.5));
                            });
                        } else if line.starts_with("![") {
                            flush(ui, &mut para);
                            let cap = line.trim_start_matches("![").split("](").next().unwrap_or("");
                            ui.label(RichText::new(format!("🖼 Picture in the PDF manual: {cap}")).size(12.0).color(Color32::from_gray(140)));
                        } else {
                            if !para.is_empty() {
                                para.push(' ');
                            }
                            para.push_str(&line);
                        }
                    }
                    flush(ui, &mut para);
                    show_table(ui, &mut table);
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        let i = self.show_rt.help_chapter;
                        if i > 0 && ui.button(format!("◀ {}", chs[i - 1].title)).clicked() {
                            self.show_rt.help_chapter -= 1;
                        }
                        if i + 1 < chs.len() && ui.button(format!("{} ▶", chs[i + 1].title)).clicked() {
                            self.show_rt.help_chapter += 1;
                        }
                    });
                });
            });
        });
        if open_text > 0 {
            self.text.open = true;
            self.text.keywords = open_text == 2 || self.text.keywords;
            open = false;
        }
        if !open {
            self.show_rt.help_open = false;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_built_in_manual_covers_the_new_features() {
        let ch = super::chapters();
        assert!(ch.len() >= 10);
        let all = super::MANUAL.to_lowercase();
        for must in ["add sound cue", "detach show player", "live stage", "show control & connections", "53535", "skip when disarmed", "start_random", "bump-version"] {
            assert!(all.contains(must), "manual is missing: {must}");
        }
        for must in ["text to object", "create a box 1m x 2m with a door in the front and a house style triangular roof", "object library", "recipe", "ctrl+z", "push and pull"] {
            assert!(all.contains(must), "manual is missing: {must}");
        }
    }

    #[test]
    fn the_manual_lists_every_build_keyword() {
        use stagecraft_objectgen::keywords;
        for c in keywords::categories() {
            assert!(super::MANUAL.contains(&format!("## {}", c.title)), "manual is missing the {} table", c.title);
            for k in &c.words {
                let row = format!("| {} | {} | {} |", k.all_words(), k.what, k.example);
                assert!(super::MANUAL.contains(&row), "manual is missing or out of date: {row}\n(cargo run -p stagecraft-objectgen --example keywords)");
            }
        }
        for e in keywords::EXAMPLES {
            assert!(super::MANUAL.contains(e), "manual is missing: {e}");
        }
    }
}
