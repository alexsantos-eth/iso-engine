use iso_engine_core::grid::WorldCoord;
use iso_engine_core::projection::GridPoint;
use iso_engine_core::testbed::{Report, ReportEntity, ReportPlayer, SceneRun, ScriptFrame};
use macroquad::prelude::{next_frame, warn};

use super::picture::Picture;
use super::{Artwork, Engine, Scenery};
use crate::testbed::{LandEdit, SceneFile, Scripted};

/// The cell a scene writes as `[x, y]`.
const fn cell_of([x, y]: [i32; 2]) -> WorldCoord {
    WorldCoord { x, y }
}

impl<W: Scenery> Engine<W> {
    /// Plays the scene of `file` with no one at the keyboard, and keeps its shots and its report.
    pub async fn run_scene<G: Scripted<World = W>>(
        mut self,
        artwork: Artwork<G::Look>,
        mut game: G,
        file: &SceneFile<G::Scene>,
    ) -> (Self, G, Report) {
        let scene = &file.scene;
        self.config.shadows.budget_ms = f64::INFINITY;
        let mut run = SceneRun::new(scene);
        if let Some(zoom) = scene.zoom {
            self.camera.zoom = zoom;
        }
        run.check(game.open_scene(&mut self, scene));
        if let Some(phase) = &scene.phase {
            run.check(game.pin_phase(&mut self, phase));
        }
        if let Some(cell) = scene.player {
            self.land.make_around(cell_of(cell));
        }
        self.edit_all(&scene.edits, &mut run);
        self.teleport(&mut game, scene.player, &mut run);

        let mut picture = Picture::new(&self.config, artwork, game.sky());
        let seconds = (self.time.step_ms / 1000.0) as f32;
        let mut settled = false;
        loop {
            let frame: ScriptFrame<G::Scene> = run.frame(settled);
            if let Some(phase) = &frame.phase {
                run.check(game.pin_phase(&mut self, phase));
            }
            self.teleport(&mut game, frame.teleport, &mut run);
            self.edit_all(&frame.edits, &mut run);
            if frame.done {
                run.check(game.play(&mut self, frame.input, &frame.actions));
                break;
            }
            let play = |engine: &mut Self, game: &mut G| {
                run.check(game.play(engine, frame.input, &frame.actions));
            };
            self.frame_with(&mut picture, &mut game, seconds, play);
            for shot in &frame.shots {
                match file.keep_shot(shot) {
                    Ok(()) => run.kept(shot),
                    Err(reason) => run.note(reason),
                }
            }
            self.land.settle();
            settled = self.is_land_made() && picture.settled(&self);
            next_frame().await;
        }
        let report = self.report(&game, &run);
        if let Err(reason) = file.keep_report(&report) {
            warn!("the report is lost: {}", reason);
        }
        (self, game, report)
    }

    /// Whether the world is made around who it follows.
    fn is_land_made(&self) -> bool {
        let here = iso_engine_core::actors::column_of(self.listener());
        self.land.is_made_around(here)
    }

    /// Puts the player of `game` on `cell`, if there is one, with the world made around it and the camera on them.
    fn teleport<G: Scripted<World = W>>(
        &mut self,
        game: &mut G,
        cell: Option<[i32; 2]>,
        run: &mut SceneRun<G::Scene>,
    ) {
        if let Some(cell) = cell.map(cell_of) {
            self.land.make_around(cell);
            run.check(game.put_player(self, cell));
            self.focus = None;
        }
    }

    /// Makes `edits` to the world, and takes note in `run` of those that could not be.
    fn edit_all<K>(&mut self, edits: &[K::Edit], run: &mut SceneRun<K>)
    where
        K: iso_engine_core::testbed::SceneKind<Edit: LandEdit<W>>,
    {
        for edit in edits {
            run.check(edit.apply(&mut self.land));
        }
    }

    /// What `run` came to, with who and what is on screen.
    fn report<G: Scripted<World = W>>(&self, game: &G, run: &SceneRun<G::Scene>) -> Report {
        let actors = game.actors(1.0);
        let player = actors.iter().find(|actor| actor.followed).map(|actor| {
            let (x, y) = (actor.at.x, actor.at.y);
            ReportPlayer::new(GridPoint { x, y }, actor.feet())
        });
        let shown = self.shown();
        let chunks = shown
            .iter()
            .filter_map(|&chunk| self.land.chunks().entities(chunk));
        let standing = chunks.flatten().map(|entity| {
            let saved = self.land.content().save_entity(entity);
            ReportEntity {
                cell: [saved.x, saved.y],
                elevation: self.land.standing_of(entity).elevation as i32,
                blueprint: saved.blueprint_id,
            }
        });
        let report = Report {
            player,
            ..run.report()
        };
        let mut report = report.with_entities(standing);
        game.complete_report(self, &mut report);
        report
    }
}

#[cfg(test)]
#[path = "scripted.test.rs"]
mod tests;
