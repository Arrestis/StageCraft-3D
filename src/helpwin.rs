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
                    for raw in &c.lines {
                        let line = raw.trim().replace("@version", version);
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
    }
}
