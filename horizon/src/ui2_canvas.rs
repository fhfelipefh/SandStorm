use crate::ui_layout;
use mod_api::{ClientHost, DrawContext, Identifier, Screen, ScreenSlot};

pub const CYAN: u32 = 0xFF00_E5FF;
pub const MUTED: u32 = 0xFF78_909C;
pub const WHITE: u32 = 0xFFFF_FFFF;
pub const LINE: u32 = 0xFF1E_293B;
pub const PANEL: u32 = 0xFA07_0B14;
pub const HIDDEN: f32 = -2000.0;

pub fn fill_template(template: &str, args: &[String]) -> String {
    let mut out = String::new();
    let mut next = args.iter();
    let mut rest = template;
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        let tail = &rest[at + 1..];
        if let Some(after) = tail.strip_prefix('%') {
            out.push('%');
            rest = after;
        } else if let Some(after) = tail.strip_prefix(['s', 'd']) {
            out.push_str(next.next().map_or("", String::as_str));
            rest = after;
        } else {
            out.push('%');
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

pub fn tr(host: &dyn ClientHost, key: &str) -> String {
    host.translate(key).unwrap_or_else(|| key.to_owned())
}

pub fn trf(host: &dyn ClientHost, key: &str, args: &[String]) -> String {
    fill_template(&tr(host, key), args)
}

pub fn label(host: &dyn ClientHost, kind: &str, id: &str) -> String {
    host.translate(&format!("{kind}.{}", id.replace(':', ".")))
        .unwrap_or_else(|| id.split(':').next_back().unwrap_or(id).replace('_', " "))
}

pub fn item_name(host: &dyn ClientHost, id: &str) -> String {
    let dotted = id.replace(':', ".");
    host.translate(&format!("item.{dotted}")).unwrap_or_else(|| label(host, "block", id))
}

pub fn compact(value: i64) -> String {
    match value {
        ..1000 => value.to_string(),
        1000..1_000_000 => format!("{:.1}k", value as f64 / 1000.0),
        _ => format!("{:.1}M", value as f64 / 1_000_000.0),
    }
}

pub fn panel_screen(width: f32, height: f32, inventory: Option<[f32; 2]>, slots: Vec<Option<[f32; 2]>>) -> Screen {
    let [inventory_x, inventory_y] = inventory.unwrap_or([HIDDEN, HIDDEN]);
    Screen {
        width,
        height,
        slots: slots.into_iter().map(|at| at.map(|position| ScreenSlot { position, no_item_icon: None })).collect(),
        inventory_x,
        inventory_y,
        own_labels: true,
        own_background: true,
        ..Screen::default()
    }
}

pub struct Canvas<'a> {
    pub draw: &'a mut dyn DrawContext,
    pub origin: [f32; 2],
}

impl Canvas<'_> {
    pub fn fill(&mut self, [x, y, width, height]: [f32; 4], color: u32) {
        self.draw.fill([self.origin[0] + x, self.origin[1] + y, width, height], color);
    }

    pub fn outline(&mut self, [x, y, width, height]: [f32; 4], color: u32) {
        self.fill([x, y, width, 1.0], color);
        self.fill([x, y + height - 1.0, width, 1.0], color);
        self.fill([x, y, 1.0, height], color);
        self.fill([x + width - 1.0, y, 1.0, height], color);
    }

    pub fn chassis(&mut self, width: f32, height: f32) {
        self.fill([0.0, 0.0, width, height], PANEL);
        self.outline([0.0, 0.0, width, height], CYAN);
    }

    pub fn slot(&mut self, [x, y]: [f32; 2], color: u32) {
        self.fill([x - 1.0, y - 1.0, 18.0, 18.0], color);
        self.fill([x, y, 16.0, 16.0], 0xFF08_0C14);
    }

    pub fn inventory(&mut self, [left, top]: [f32; 2]) {
        for row in 0..4 {
            let y = if row == 3 { top + 58.0 } else { top + row as f32 * 18.0 };
            for column in 0..9 {
                self.slot([left + column as f32 * 18.0, y], LINE);
            }
        }
    }

    pub fn bar(&mut self, rect: [f32; 4], value: i64, max: i64, color: u32) {
        let [x, y, width, height] = rect;
        self.fill([x - 1.0, y - 1.0, width + 2.0, height + 2.0], LINE);
        self.fill(rect, 0xFF05_080E);
        self.fill([x, y, ui_layout::filled(value, max, width), height], color);
    }

    pub fn column(&mut self, rect: [f32; 4], value: i64, max: i64, color: u32) {
        let [x, y, width, height] = rect;
        self.fill([x - 1.0, y - 1.0, width + 2.0, height + 2.0], LINE);
        self.fill(rect, 0xFF05_080E);
        let level = ui_layout::filled(value, max, height);
        self.fill([x, y + height - level, width, level], color);
    }

    pub fn text(&mut self, text: &str, [x, y]: [f32; 2], color: u32) {
        self.draw.text(text, [self.origin[0] + x, self.origin[1] + y], color, false);
    }

    pub fn scale_for(&self, text: &str, limit: f32) -> f32 {
        let width = self.draw.text_width(text);
        if width <= limit || width <= 0.0 { 1.0 } else { limit / width }
    }

    pub fn fit(&mut self, text: &str, [x, y]: [f32; 2], limit: f32, color: u32) {
        let scale = self.scale_for(text, limit);
        let offset = (9.0 - 9.0 * scale) / 2.0;
        self.draw.text_scaled(text, [self.origin[0] + x, self.origin[1] + y + offset], color, false, scale);
    }

    pub fn centered(&mut self, text: &str, [center, y]: [f32; 2], limit: f32, color: u32) {
        let width = self.draw.text_width(text) * self.scale_for(text, limit);
        self.fit(text, [center - width / 2.0, y], limit, color);
    }

    pub fn button(&mut self, rect: [f32; 4], text: &str, border: u32, back: u32, color: u32) {
        self.fill(rect, back);
        self.outline(rect, border);
        let [x, y, width, height] = rect;
        self.centered(text, [x + width / 2.0, y + (height - 8.0) / 2.0], width - 4.0, color);
    }

    pub fn item(&mut self, host: &dyn ClientHost, id: &str, [x, y]: [f32; 2]) {
        if let Some(key) = Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) {
            self.draw.item(key, [self.origin[0] + x, self.origin[1] + y], 16.0);
        }
    }
}

#[cfg(test)]
mod ui2_canvas_rules {
    use super::*;

    #[test]
    fn templates_take_arguments_in_order_and_keep_percent_signs() {
        let args = ["4".to_owned(), "9".to_owned()];
        assert_eq!(fill_template("%s of %s (%%)", &args), "4 of 9 (%)");
        assert_eq!(fill_template("done %s%%", &args[..1]), "done 4%");
        assert_eq!(fill_template("100%", &[]), "100%");
        assert_eq!(compact(250_000), "250.0k");
    }
}
