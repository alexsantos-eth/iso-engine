//! An editor for the worlds of a game: an empty island to raise, paint and build on.
//!
//! Run it with `cargo run --example maker`. Take a tool from the panel or with the keys 1 to 7 and press on the ground. Z
//! takes the last stroke back, R turns what is in hand, and the keys by the letters go through what each tool has: `[` `]`
//! what to put up, `;` `'` the ground, `-` `=` its colour and `,` `.` what grows on it. Move with WASD or the arrow keys and
//! zoom with the wheel. Escape closes it, and the island is as you left it the next time. Set `ISO_ENGINE_SHOT=shot.png` to
//! build a small place, save a picture of it and quit.

use iso_engine::assets::{AssetManifest, elevation_step, validate_manifest};
use iso_engine::blocks::{BlockArt, BlockLook, BlockPick, BlockPlace, BlockSet, BlockWorld};
use iso_engine::device::Storage;
use iso_engine::lighting::ShadowVolumes;
use iso_engine::macroquad::prelude as mq;
use iso_engine::maker::{
    Blueprints, CellDressing, Maker, MakerChoices, MakerCommand, MakerConfig, MakerPointer,
    MakerTool, display_name,
};
use iso_engine::prelude::*;
use iso_engine::terrain::tint_channels;
use iso_engine::world::{PlacedAtOnce, SavedEntity, parse_world_save};
use serde_json::{Value, json};

/// The artwork of the `kit` example.
const ATLAS: &[u8] = include_bytes!("kit/content/atlas.png");
const MANIFEST: &str = include_str!("kit/content/assets.json");
const VOLUMES: &[u8] = include_bytes!("kit/content/volumes.bin");

const TILE: f64 = 128.0;
const SAVE: &str = "island.json";
/// How far the island goes from its middle, in cells.
const ISLAND: i32 = 10;

/// What can be put up: its name and its artwork.
const THINGS: [(&str, &str); 4] = [
    ("hut", "/assets/thing/hut.png"),
    ("lamp", "/assets/thing/lamp.png"),
    ("rock", "/assets/thing/rock.png"),
    ("tree", "/assets/plant/tree.png"),
];
const LAMP: usize = 1;
const TREE: usize = 3;

const SURFACES: [(&str, BasicMaterial); 5] = [
    ("grass", BasicMaterial::Cover),
    ("earth", BasicMaterial::Bare),
    ("sand", BasicMaterial::Shore),
    ("road", BasicMaterial::Road),
    ("water", BasicMaterial::Water),
];

/// The colours that the ground can be painted with.
const TINTS: [u32; 4] = [0xff_ff_ff, 0xff_e0_80, 0xd8_ff_90, 0xa8_d8_e8];

// ---- The world: an island with nothing on it.

#[derive(Clone)]
struct Thing {
    cell: WorldCoord,
    kind: usize,
}

impl WorldEntity for Thing {
    fn cell(&self) -> WorldCoord {
        self.cell
    }
}

struct Island;

impl WorldContent for Island {
    type Material = BasicMaterial;
    type Entity = Thing;
    type Task = PlacedAtOnce<Thing>;

    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn> {
        let columns = grid.columns(chunk).map(|cell| {
            let away = f64::from(cell.x).hypot(f64::from(cell.y)) as i32;
            match away {
                0..ISLAND => TerrainColumn::new(cell, 0, BasicMaterial::Cover),
                ISLAND => TerrainColumn::new(cell, 0, BasicMaterial::Shore),
                _ => TerrainColumn::new(cell, -1, BasicMaterial::Water),
            }
        });
        columns.collect()
    }

    fn place(&self, _: ChunkCoord, columns: Vec<TerrainColumn>) -> Self::Task {
        PlacedAtOnce::new(columns, Vec::new())
    }

    fn save_entity(&self, thing: &Thing) -> SavedEntity {
        let WorldCoord { x, y } = thing.cell;
        SavedEntity {
            instance_id: format!("{x},{y}"),
            blueprint_id: THINGS[thing.kind].0.to_owned(),
            x,
            y,
            elevation: 0,
            state: json!({}),
        }
    }

    fn restore_entity(&self, saved: &SavedEntity) -> Option<Thing> {
        let (x, y) = (saved.x, saved.y);
        let kind = THINGS
            .iter()
            .position(|(id, _)| *id == saved.blueprint_id)?;
        Some(Thing {
            cell: WorldCoord { x, y },
            kind,
        })
    }
}

impl Scenery for Island {
    fn source<'a>(&'a self, thing: &'a Thing) -> &'a str {
        THINGS[thing.kind].1
    }

    fn shine(&self, thing: &Thing) -> Option<Shine> {
        (thing.kind == LAMP).then_some(Shine::FIRE.at_height(1.0).with_light(1.6))
    }
}

/// All that an editor needs to know of a world.
impl Blueprints for Island {
    fn blueprint_id(&self, index: usize) -> Option<&str> {
        THINGS.get(index).map(|(id, _)| *id)
    }
}

// ---- Its ground, which takes the colours and the tops that are chosen by hand.

struct Ground {
    blocks: BlockSet<BasicMaterial>,
    /// The tops of the grass, besides the plain one.
    tops: Vec<BlockArt>,
}

impl BlockLook for Ground {
    type Material = BasicMaterial;

    fn pick<W: BlockWorld<Material = BasicMaterial>>(
        &self,
        place: &BlockPlace<'_, W>,
    ) -> Option<BlockPick<BasicMaterial>> {
        let chosen = place.dressing().top.flatten();
        let has_tops = place.on_top && place.material == BasicMaterial::Cover;
        match chosen.and_then(|top| self.tops.get(top)) {
            Some(art) if has_tops => Some((*art).into()),
            _ => self.blocks.pick(place),
        }
    }

    fn tint_dressed(&self, material: BasicMaterial, _: WorldCoord, by: CellDressing) -> mq::Color {
        let tint = by.tint.and_then(|tint| TINTS.get(tint));
        let (red, green, blue) = tint_channels(*tint.unwrap_or(&TINTS[0]));
        if material == BasicMaterial::Water {
            mq::WHITE
        } else {
            mq::Color::new(red, green, blue, 1.0)
        }
    }

    fn reach(&self) -> (f64, f64) {
        self.blocks.reach()
    }
}

fn artwork() -> Artwork<Ground> {
    let manifest: AssetManifest = serde_json::from_str(MANIFEST).expect("the manifest is JSON");
    validate_manifest(&manifest).expect("the manifest and the atlas agree");
    let image = mq::Image::from_file_with_format(ATLAS, None).expect("the image is a PNG");
    let artwork = Artwork::new(&image, &manifest, |atlas| {
        let art = |name: &str| {
            let block = BlockArt::find(atlas, &format!("/assets/ground/{name}.png"));
            block.expect("the block is in the atlas")
        };
        let blocks = SURFACES.iter().fold(BlockSet::new(), |set, (name, of)| {
            let is_water = *of == BasicMaterial::Water;
            set.with_plain(*of, art(if is_water { "sand" } else { name }))
        });
        Ground {
            blocks,
            tops: vec![art("earth"), art("sand")],
        }
    });
    artwork.with_volumes(ShadowVolumes::read(VOLUMES).expect("the volumes are readable"))
}

// ---- The interface, in plain rectangles. A real game draws its own.

const BUTTON: (f32, f32) = (150.0, 34.0);

/// The tools with their names, one under the other.
fn buttons() -> impl Iterator<Item = (mq::Rect, MakerTool)> {
    MakerTool::ALL.into_iter().enumerate().map(|(index, tool)| {
        let top = 16.0 + index as f32 * (BUTTON.1 + 6.0);
        (mq::Rect::new(16.0, top, BUTTON.0, BUTTON.1), tool)
    })
}

fn draw_button(area: mq::Rect, text: &str, lit: bool) {
    let fill = if lit {
        mq::Color::new(0.85, 0.6, 0.1, 0.95)
    } else {
        mq::Color::new(0.05, 0.08, 0.12, 0.75)
    };
    mq::draw_rectangle(area.x, area.y, area.w, area.h, fill);
    mq::draw_text(text, area.x + 12.0, area.y + 23.0, 24.0, mq::WHITE);
}

struct Workshop {
    maker: Maker<Island>,
    closed: bool,
    shot: Option<String>,
    frames: u32,
}

impl Workshop {
    fn new(shot: Option<String>) -> Self {
        let choices = MakerChoices {
            surfaces: SURFACES.iter().map(|(_, surface)| *surface).collect(),
            tints: TINTS.len(),
            tops: 2,
        };
        Self {
            maker: Maker::new(MakerConfig::DEFAULT, choices),
            closed: false,
            shot,
            frames: 0,
        }
    }

    /// What the tool in hand works with.
    fn in_hand(&self) -> String {
        let brush = &self.maker.editor.brush;
        match brush.tool {
            MakerTool::Surface => {
                let surface = SURFACES.iter().find(|(_, of)| *of == brush.surface);
                surface.map_or(String::new(), |(name, _)| (*name).to_owned())
            }
            MakerTool::Tint => format!("colour {}", brush.tint + 1),
            MakerTool::Top => match brush.top {
                Some(top) => format!("top {}", top + 1),
                None => "plain".to_owned(),
            },
            MakerTool::Place => display_name(THINGS[brush.blueprint].0),
            _ => String::new(),
        }
    }

    /// Builds a small place with the same strokes a player would make.
    fn build(&mut self, land: &mut iso_engine::game::Land<Island>) {
        let editor = &mut self.maker.editor;
        let mut stroke = |tool, cells: &[(i32, i32)], with: (BasicMaterial, usize)| {
            editor.take(tool);
            (editor.brush.surface, editor.brush.blueprint) = with;
            (editor.brush.tint, editor.brush.top) = (with.1, Some(with.1));
            for &(x, y) in cells {
                let cell = Some(WorldCoord { x, y });
                let down = true;
                let on_interface = false;
                editor.follow(
                    land,
                    MakerPointer {
                        cell,
                        down,
                        on_interface,
                    },
                );
            }
            editor.follow(land, MakerPointer::default());
        };
        let cover = BasicMaterial::Cover;
        let hill: Vec<_> = (1..6).flat_map(|x| (1..6).map(move |y| (x, y))).collect();
        let top: Vec<_> = (2..6).flat_map(|x| (3..6).map(move |y| (x, y))).collect();
        let road: Vec<_> = (-8..8).map(|x| (x, -2)).collect();
        let pond: Vec<_> = (-6..-3).flat_map(|x| (1..4).map(move |y| (x, y))).collect();
        let bed: Vec<_> = (-3..1)
            .flat_map(|x| (-6..-3).map(move |y| (x, y)))
            .collect();
        stroke(MakerTool::Raise, &hill, (cover, 0));
        stroke(MakerTool::Raise, &top, (cover, 0));
        stroke(MakerTool::Surface, &road, (BasicMaterial::Road, 0));
        stroke(MakerTool::Surface, &pond, (BasicMaterial::Water, 0));
        stroke(MakerTool::Tint, &bed, (cover, 1));
        stroke(MakerTool::Top, &[(3, -4), (4, -4), (4, -5)], (cover, 0));
        stroke(MakerTool::Place, &[(4, 4), (2, 1), (-2, 0)], (cover, 0));
        stroke(
            MakerTool::Place,
            &[(-5, -3), (0, -3), (5, -3)],
            (cover, LAMP),
        );
        let trees = [
            (3, 5),
            (5, 3),
            (-7, 3),
            (-2, 4),
            (-4, 6),
            (0, 7),
            (7, 1),
            (-7, -4),
        ];
        stroke(MakerTool::Place, &trees, (cover, TREE));
        editor.brush.tool = MakerTool::Place;
    }
}

impl Game for Workshop {
    type World = Island;
    type Look = Ground;

    fn input(&mut self, engine: &mut Engine<Island>, seconds: f32) {
        let held = |a, b| mq::is_key_down(a) || mq::is_key_down(b);
        let way = ScreenDirections {
            up: held(mq::KeyCode::W, mq::KeyCode::Up),
            down: held(mq::KeyCode::S, mq::KeyCode::Down),
            left: held(mq::KeyCode::A, mq::KeyCode::Left),
            right: held(mq::KeyCode::D, mq::KeyCode::Right),
        }
        .on_ground();
        engine.camera.x += way.x * f64::from(seconds) * 9.0;
        engine.camera.y += way.y * f64::from(seconds) * 9.0;
        let (_, wheel) = mq::mouse_wheel();
        engine.zoom_by(1.1_f64.powf(f64::from(wheel.clamp(-1.0, 1.0))));
        self.closed = mq::is_key_pressed(mq::KeyCode::Escape);

        let pointer = mq::Vec2::from(mq::mouse_position());
        let under = buttons().find(|(area, _)| area.contains(pointer));
        if let Some((_, tool)) = under
            && mq::is_mouse_button_pressed(mq::MouseButton::Left)
        {
            let editor = &mut self.maker.editor;
            editor.obey(MakerCommand::Take(tool), &mut engine.land);
        }
        self.maker.play(engine, under.is_some());
    }

    fn step(&mut self, _: &mut Engine<Island>) {}

    fn actors(&self, _: f64) -> Vec<Actor<'_>> {
        Vec::new()
    }

    fn interface(&mut self, engine: &mut Engine<Island>) {
        self.maker.draw(engine);
        let editor = &self.maker.editor;
        for (area, tool) in buttons() {
            let is_in_hand = editor.armed && editor.brush.tool == tool;
            draw_button(area, &format!("{tool:?}"), is_in_hand);
        }
        let line = match (editor.armed, self.in_hand()) {
            (false, _) => "Take a tool".to_owned(),
            (true, with) => format!("{with}    Strokes to take back: {}", editor.undo_count()),
        };
        mq::draw_text(&line, 186.0, 40.0, 28.0, mq::WHITE);

        self.frames += 1;
        if self.frames == 90
            && let Some(path) = self.shot.take()
        {
            mq::get_screen_data().export_png(&path);
            self.closed = true;
        }
    }

    fn is_over(&self) -> bool {
        self.closed
    }
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: maker".to_owned(),
        window_width: 1280,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let config = EngineConfig {
        tile: ProjectionConfig {
            tile_width: TILE,
            tile_height: TILE / 2.0,
            elevation_step: Some(elevation_step(TILE)),
            origin_x: 0.0,
            origin_y: 0.0,
        },
        depth_of_field: false,
        ..EngineConfig::DEFAULT
    };
    let mut engine = Engine::new(config, Island).expect("the steps are valid");
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let mut workshop = Workshop::new(shot);
    if workshop.shot.is_some() {
        engine.land.make_around(WorldCoord { x: 0, y: 0 });
        workshop.build(&mut engine.land);
        engine.run(artwork(), workshop).await;
        return;
    }

    let storage = Storage::new("saves/maker-example");
    let saved: Option<Value> = storage.read_json(SAVE);
    if let Some(saved) = saved.and_then(|saved| parse_world_save(&saved).ok()) {
        engine.land.load(&saved);
        // The colours and the tops go with what the game saves of its own.
        let dressing = serde_json::from_value(saved.systems["dressing"].clone());
        *engine.land.dressing_mut() = dressing.unwrap_or_default();
    }
    let (mut engine, _) = engine.run(artwork(), workshop).await;
    let systems = json!({ "dressing": engine.land.dressing() });
    let save = engine.land.save(Value::Null, systems);
    if let Err(error) = storage.write_json(SAVE, &save) {
        mq::error!("{}", error);
    }
}
