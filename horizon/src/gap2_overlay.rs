use mod_api::{
    ClientHost, CrosshairTarget, HandlerThread, IPayloadContext, IPayloadHandler, PayloadBytes, PayloadDeclaration,
    PayloadDirection, PayloadHandleError, PayloadId, PayloadProtocol, PlayerRef, Registrar, ServerHost,
    SubmitCustomGeometryEvent, WorldDepth, WorldLine, WorldQuad, WorldText,
};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

pub const CHANNEL: &str = "sandstorm:overlay";
const BRACKET: f64 = 0.35;

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Line { from: [f64; 3], to: [f64; 3], argb: u32, width: f32 },
    Zone { low: [f64; 3], high: [f64; 3], argb: u32 },
    Label { at: [f64; 3], argb: u32, text: String },
    Sphere { at: [f64; 3], radius: f64, core: u32, shell: u32 },
    Preview { corner: [i32; 3], argb: u32 },
    Cursor { argb: u32 },
}

#[derive(Default)]
struct Layer {
    shapes: Vec<Shape>,
    left: u32,
}

static LAYERS: LazyLock<Mutex<HashMap<u64, Layer>>> = LazyLock::new(Mutex::default);

fn layers() -> MutexGuard<'static, HashMap<u64, Layer>> {
    LAYERS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn reset() {
    layers().clear();
}

fn put_numbers(out: &mut Vec<u8>, values: &[f64]) {
    for value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
}

pub fn encode(key: u64, ticks: u32, shapes: &[Shape]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&key.to_le_bytes());
    out.extend_from_slice(&ticks.to_le_bytes());
    for shape in shapes {
        match shape {
            Shape::Line { from, to, argb, width } => {
                out.push(0);
                put_numbers(&mut out, from);
                put_numbers(&mut out, to);
                out.extend_from_slice(&argb.to_le_bytes());
                put_numbers(&mut out, &[f64::from(*width)]);
            }
            Shape::Zone { low, high, argb } => {
                out.push(1);
                put_numbers(&mut out, low);
                put_numbers(&mut out, high);
                out.extend_from_slice(&argb.to_le_bytes());
            }
            Shape::Label { at, argb, text } => {
                out.push(2);
                put_numbers(&mut out, at);
                out.extend_from_slice(&argb.to_le_bytes());
                out.extend_from_slice(&(text.len() as u32).to_le_bytes());
                out.extend_from_slice(text.as_bytes());
            }
            Shape::Sphere { at, radius, core, shell } => {
                out.push(3);
                put_numbers(&mut out, at);
                put_numbers(&mut out, &[*radius]);
                out.extend_from_slice(&core.to_le_bytes());
                out.extend_from_slice(&shell.to_le_bytes());
            }
            Shape::Preview { corner, argb } => {
                out.push(4);
                put_numbers(&mut out, &corner.map(f64::from));
                out.extend_from_slice(&argb.to_le_bytes());
            }
            Shape::Cursor { argb } => {
                out.push(5);
                out.extend_from_slice(&argb.to_le_bytes());
            }
        }
    }
    out
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, tail) = self.0.split_at_checked(N)?;
        self.0 = tail;
        head.try_into().ok()
    }

    fn word(&mut self) -> Option<u32> {
        self.bytes().map(u32::from_le_bytes)
    }

    fn number(&mut self) -> Option<f64> {
        self.bytes().map(f64::from_le_bytes)
    }

    fn point(&mut self) -> Option<[f64; 3]> {
        Some([self.number()?, self.number()?, self.number()?])
    }

    fn shape(&mut self) -> Option<Shape> {
        let [kind] = self.bytes::<1>()?;
        Some(match kind {
            0 => Shape::Line { from: self.point()?, to: self.point()?, argb: self.word()?, width: self.number()? as f32 },
            1 => Shape::Zone { low: self.point()?, high: self.point()?, argb: self.word()? },
            2 => {
                let at = self.point()?;
                let argb = self.word()?;
                let length = self.word()? as usize;
                let (head, tail) = self.0.split_at_checked(length)?;
                self.0 = tail;
                Shape::Label { at, argb, text: String::from_utf8(head.to_vec()).ok()? }
            }
            3 => Shape::Sphere { at: self.point()?, radius: self.number()?, core: self.word()?, shell: self.word()? },
            4 => Shape::Preview { corner: self.point()?.map(|axis| axis as i32), argb: self.word()? },
            5 => Shape::Cursor { argb: self.word()? },
            _ => return None,
        })
    }
}

pub fn decode(bytes: &[u8]) -> Option<(u64, u32, Vec<Shape>)> {
    let mut reader = Reader(bytes);
    let key = reader.bytes().map(u64::from_le_bytes)?;
    let ticks = reader.word()?;
    let mut shapes = Vec::new();
    while !reader.0.is_empty() {
        shapes.push(reader.shape()?);
    }
    Some((key, ticks, shapes))
}

struct Receiver;

impl IPayloadHandler for Receiver {
    fn handle(&self, payload: PayloadBytes, _: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let Some((key, left, shapes)) = decode(&payload.0) {
            layers().insert(key, Layer { shapes, left });
        }
        Ok(())
    }
}

pub fn register(r: &mut dyn Registrar) {
    let declaration = PayloadDeclaration::new(
        PayloadId(CHANNEL.to_string()),
        "1".to_string(),
        PayloadProtocol::Play,
        PayloadDirection::ToClient,
        true,
        HandlerThread::Main,
    );
    r.add_payload(declaration, None, Some(Arc::new(Receiver)));
}

pub fn send(host: &mut dyn ServerHost, players: &[PlayerRef], key: u64, ticks: u32, shapes: &[Shape]) {
    if players.is_empty() {
        return;
    }
    let payload = PayloadBytes(encode(key, ticks, shapes));
    host.send_payload_to_players(players, &PayloadId(CHANNEL.to_string()), payload);
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let mut held = layers();
    if host.local_player().is_none() {
        held.clear();
        return;
    }
    held.retain(|_, layer| {
        layer.left = layer.left.saturating_sub(1);
        layer.left > 0
    });
}

#[derive(Default)]
struct Batch {
    lines: Vec<WorldLine>,
    quads: Vec<WorldQuad>,
    texts: Vec<WorldText>,
}

impl Batch {
    fn line(&mut self, from: [f64; 3], to: [f64; 3], argb: u32, width: f32) {
        self.lines.push(WorldLine::new(from, to, argb, width, WorldDepth::Tested));
    }

    fn zone(&mut self, low: [f64; 3], high: [f64; 3], argb: u32, scan: f64) {
        let corner = |x: bool, y: bool, z: bool| {
            [if x { high[0] } else { low[0] }, if y { high[1] } else { low[1] }, if z { high[2] } else { low[2] }]
        };
        for bits in 0..8u8 {
            let [x, y, z] = [bits & 1 != 0, bits & 2 != 0, bits & 4 != 0];
            let here = corner(x, y, z);
            for (axis, far) in [corner(!x, y, z), corner(x, !y, z), corner(x, y, !z)].into_iter().enumerate() {
                if [x, y, z][axis] {
                    continue;
                }
                self.line(here, far, argb, 1.5);
            }
            for axis in 0..3 {
                let mut arm = here;
                arm[axis] += if [x, y, z][axis] { -BRACKET } else { BRACKET };
                self.line(here, arm, argb | 0xFF00_0000, 3.0);
            }
        }
        let height = low[1] + (high[1] - low[1]) * scan;
        let ring = [[low[0], low[2]], [high[0], low[2]], [high[0], high[2]], [low[0], high[2]]];
        for index in 0..4 {
            let [ax, az] = ring[index];
            let [bx, bz] = ring[(index + 1) % 4];
            self.line([ax, height, az], [bx, height, bz], argb, 2.5);
        }
    }

    fn sphere(&mut self, at: [f64; 3], radius: f64, argb: u32) {
        const STACKS: u32 = 6;
        const SLICES: u32 = 10;
        let point = |stack: u32, slice: u32| {
            let phi = std::f64::consts::PI * f64::from(stack) / f64::from(STACKS);
            let theta = std::f64::consts::TAU * f64::from(slice) / f64::from(SLICES);
            [
                at[0] + radius * phi.sin() * theta.cos(),
                at[1] + radius * phi.cos(),
                at[2] + radius * phi.sin() * theta.sin(),
            ]
        };
        for stack in 0..STACKS {
            for slice in 0..SLICES {
                let corners = [point(stack, slice), point(stack + 1, slice), point(stack + 1, slice + 1), point(stack, slice + 1)];
                self.quads.push(WorldQuad::new(corners, argb, WorldDepth::Tested));
            }
        }
    }

    fn ring(&mut self, at: [f64; 3], radius: f64, tilt: f64, spin: f64, argb: u32) {
        let point = |step: u32| {
            let angle = spin + std::f64::consts::TAU * f64::from(step) / 20.0;
            let (x, z) = (radius * angle.cos(), radius * angle.sin());
            [at[0] + x * tilt.cos(), at[1] + x * tilt.sin(), at[2] + z]
        };
        for step in 0..20 {
            self.line(point(step), point(step + 1), argb, 2.5);
        }
    }

    fn add(&mut self, shape: &Shape, time: f64, target: Option<[i32; 3]>) {
        let scan = ((time * 0.08).sin() + 1.0) * 0.5;
        match shape {
            Shape::Line { from, to, argb, width } => self.line(*from, *to, *argb, *width),
            Shape::Zone { low, high, argb } => self.zone(*low, *high, *argb, scan),
            Shape::Label { at, argb, text } => {
                let mut line = WorldText::new(*at, text.clone(), *argb, WorldDepth::Tested);
                line.background = true;
                self.texts.push(line);
            }
            Shape::Sphere { at, radius, core, shell } => {
                let pulse = *radius * (1.0 + 0.14 * (time * 0.45).sin());
                self.sphere(*at, pulse * 0.55, *core);
                self.sphere(*at, pulse, *shell);
                for (scale, speed, tilt, argb) in
                    [(1.45, 0.24, 0.49, *shell), (1.75, -0.19, -0.9, *core), (2.05, 0.13, 1.31, *shell)]
                {
                    self.ring(*at, pulse * scale, tilt, time * speed, argb | 0xFF00_0000);
                }
            }
            Shape::Preview { corner, argb } => {
                if let Some(far) = target {
                    let low: [f64; 3] = std::array::from_fn(|axis| f64::from(corner[axis].min(far[axis])));
                    let high: [f64; 3] = std::array::from_fn(|axis| f64::from(corner[axis].max(far[axis]) + 1));
                    self.zone(low, high, *argb, scan);
                }
            }
            Shape::Cursor { argb } => {
                if let Some([x, y, z]) = target {
                    let at = [f64::from(x) + 0.5, f64::from(y) + 1.02, f64::from(z) + 0.5];
                    self.ring(at, 0.45, 0.0, time * 0.05, *argb);
                    self.line([at[0] - 0.8, at[1], at[2]], [at[0] + 0.8, at[1], at[2]], *argb, 2.5);
                    self.line([at[0], at[1], at[2] - 0.8], [at[0], at[1], at[2] + 0.8], *argb, 2.5);
                }
            }
        }
    }
}

pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let held = layers();
    if held.is_empty() {
        return;
    }
    let target = match host.crosshair_target() {
        Some(CrosshairTarget::Block { pos, .. }) => Some([pos.x, pos.y, pos.z]),
        _ => None,
    };
    let time = event.view.game_time as f64 + f64::from(event.view.partial_tick);
    let mut batch = Batch::default();
    for layer in held.values() {
        for shape in &layer.shapes {
            batch.add(shape, time, target);
        }
    }
    let _ = event.draw.quads(&batch.quads);
    let _ = event.draw.lines(&batch.lines);
    for text in &batch.texts {
        let _ = event.draw.text(text);
    }
}

#[cfg(test)]
mod gap2_overlay_rules {
    use super::*;

    #[test]
    fn every_shape_round_trips() {
        let shapes = vec![
            Shape::Line { from: [1.0, 2.0, 3.0], to: [4.0, 5.0, 6.0], argb: 0xFF00_FF00, width: 3.0 },
            Shape::Zone { low: [0.0; 3], high: [1.0; 3], argb: 7 },
            Shape::Label { at: [0.5; 3], argb: 9, text: "ZONE".to_owned() },
            Shape::Sphere { at: [-1.0; 3], radius: 0.82, core: 1, shell: 2 },
            Shape::Preview { corner: [-4, 70, 9], argb: 3 },
            Shape::Cursor { argb: 4 },
        ];
        assert_eq!(decode(&encode(42, 6, &shapes)), Some((42, 6, shapes)));
        assert_eq!(decode(&[1, 2]), None);
    }

    #[test]
    fn a_zone_draws_its_edges_brackets_and_scan_ring() {
        let mut batch = Batch::default();
        batch.zone([0.0; 3], [2.0; 3], 0x8000_00FF, 0.5);
        assert_eq!(batch.lines.len(), 12 + 24 + 4);
    }
}
