use iso_engine_core::assets::{SpriteBand, SpriteFrame, SpriteLayout};
use iso_engine_core::lighting::ShadowVertex;
use iso_engine_core::projection::VoxelFaces;
use macroquad::prelude::*;

use super::clump::shaded;
use super::glow::{glow_reaches, weld_glow};
use super::marks::{self, Veil, blob_flag, blob_weights, vertex};
use super::shade::{Corner, lattice_pieces};
use super::{ATLAS_TEXTURE, GlowQuad, ShadeLattice, SpriteAtlas, SpriteDraw};
use crate::lights::{GlowMaterial, depth_span};
use crate::presentation::{DepthFrame, DepthMap, Focus};

impl SpriteAtlas {
    /// Draws one frame of `texture` into the rectangle `layout` describes, multiplied by `tint`.
    pub fn draw(&self, texture: usize, frame: SpriteFrame, layout: SpriteLayout, tint: Color) {
        let (sheet, frame) = self.page_of(texture, frame);
        let source = self.source(frame);
        if texture != ATLAS_TEXTURE {
            let (width, height) = (sheet.width(), sheet.height());
            let mut vertices = Vec::with_capacity(4);
            for &(along, down) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].iter() {
                let mut corner = vertex(
                    (
                        layout.x as f32 + along * layout.width as f32,
                        layout.y as f32 + down * layout.height as f32,
                    ),
                    (
                        (source.x + along * source.w) / width,
                        (source.y + down * source.h) / height,
                    ),
                    tint,
                    (0.0, 0.0),
                    marks::SPRITE,
                );
                corner.normal.x = self.map_flag(texture);
                vertices.push(corner);
            }
            draw_mesh(&Mesh {
                vertices,
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: Some(sheet),
            });
            return;
        }
        draw_texture_ex(
            &sheet,
            layout.x as f32,
            layout.y as f32,
            tint,
            DrawTextureParams {
                source: Some(source),
                dest_size: Some(vec2(layout.width as f32, layout.height as f32)),
                ..Default::default()
            },
        );
    }

    /// Draws one frame of the shared atlas as a block of terrain: the same quad as [`Self::draw`].
    pub fn draw_terrain(&mut self, frame: SpriteFrame, layout: SpriteLayout, tint: Color) {
        let (texture, frame) = self.page_of(ATLAS_TEXTURE, frame);
        let source = self.source(frame);
        let (width, height) = (texture.width(), texture.height());
        let mesh = self.begin_mesh(Some(texture));
        for &(along, down) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].iter() {
            let mut corner = vertex(
                (
                    layout.x as f32 + along * layout.width as f32,
                    layout.y as f32 + down * layout.height as f32,
                ),
                (
                    (source.x + along * source.w) / width,
                    (source.y + down * source.h) / height,
                ),
                tint,
                (0.0, 0.0),
                marks::SPRITE,
            );
            corner.normal.x = marks::TERRAIN;
            mesh.vertices.push(corner);
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        self.submit();
    }

    /// Draws one frame of `texture` into the rectangle `layout` describes, multiplied by `tint`.
    pub fn draw_veiled(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        tint: Color,
        veil: Veil,
    ) {
        let (texture, frame) = self.page_of(texture, frame);
        let source = self.source(frame);
        let (width, height) = (texture.width(), texture.height());
        let mesh = self.begin_mesh(Some(texture));
        for &(along, down) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].iter() {
            mesh.vertices.push(veil.over(vertex(
                (
                    layout.x as f32 + along * layout.width as f32,
                    layout.y as f32 + down * layout.height as f32,
                ),
                (
                    (source.x + along * source.w) / width,
                    (source.y + down * source.h) / height,
                ),
                tint,
                (0.0, 0.0),
                marks::SPRITE,
            )));
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        self.submit();
    }

    /// Draws the part of a frame that falls inside `band`, which is a piece of the same artwork.
    pub fn draw_band(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        band: &SpriteBand,
        shade: Option<&ShadeLattice>,
        tint: Color,
        veil: Veil,
    ) {
        let (texture, frame) = self.page_of(texture, frame);
        let source = self.source(frame);
        let (width, height) = (texture.width(), texture.height());
        let mut pieces: Vec<Vec<Corner>> = Vec::new();
        let whole: Vec<Corner> = band
            .corners()
            .iter()
            .copied()
            .zip(band.uvs().iter().copied())
            .collect();
        match shade {
            None => pieces.push(whole),
            Some(shade) => pieces.extend(lattice_pieces(&whole, shade.columns, shade.rows)),
        }
        let mesh = self.begin_mesh(Some(texture));
        for piece in &pieces {
            let first = mesh.vertices.len() as u16;
            for &((x, y), (along, down)) in piece {
                let (along, down) = (along as f32, down as f32);
                let colour = match shade {
                    None => tint,
                    Some(shade) => {
                        let light = shade.light_in(along, down);
                        Color::new(light, light, light, 1.0)
                    }
                };
                mesh.vertices.push(veil.over(vertex(
                    (x as f32, y as f32),
                    (
                        (source.x + along * source.w) / width,
                        (source.y + down * source.h) / height,
                    ),
                    colour,
                    (0.0, 0.0),
                    marks::SPRITE,
                )));
            }
            for i in 1..piece.len() as u16 - 1 {
                mesh.indices
                    .extend_from_slice(&[first, first + i, first + i + 1]);
            }
        }
        self.submit();
    }

    /// Draws one frame as a lattice of quads, each corner darkened by the shadows falling on it.
    pub fn draw_quad(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        corners: &[(f64, f64); 4],
        shade: Option<&ShadeLattice>,
    ) {
        let (texture, frame) = self.page_of(texture, frame);
        let source = self.source(frame);
        let (width, height) = (texture.width(), texture.height());
        let (columns, rows) = shade.map_or((1, 1), |shade| (shade.columns, shade.rows));
        let mesh = self.begin_mesh(Some(texture));
        for row in 0..=rows {
            let down = f64::from(row) / f64::from(rows);
            for column in 0..=columns {
                let along = f64::from(column) / f64::from(columns);
                let light = shade.map_or(1.0, |shade| shade.light_at(column, row));
                mesh.vertices.push(vertex(
                    inside_quad(corners, along, down),
                    (
                        (source.x + along as f32 * source.w) / width,
                        (source.y + down as f32 * source.h) / height,
                    ),
                    Color::new(light, light, light, 1.0),
                    (0.0, 0.0),
                    marks::SPRITE,
                ));
            }
        }
        index_lattice(mesh, columns, rows);
        self.submit();
    }

    /// Draws one frame into `layout` as a lattice whose corners `shade` darkens, multiplied by `tint`.
    pub fn draw_shaded(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        (shade, tint): (&ShadeLattice, Color),
        veil: Veil,
    ) {
        let (texture, frame) = self.page_of(texture, frame);
        let source = self.source(frame);
        let (width, height) = (texture.width(), texture.height());
        let (columns, rows) = (shade.columns, shade.rows);
        let mesh = self.begin_mesh(Some(texture));
        for row in 0..=rows {
            let down = f32::from(row as u16) / rows as f32;
            for column in 0..=columns {
                let along = f32::from(column as u16) / columns as f32;
                let light = shade.light_at(column, row);
                mesh.vertices.push(veil.over(vertex(
                    (
                        layout.x as f32 + along * layout.width as f32,
                        layout.y as f32 + down * layout.height as f32,
                    ),
                    (
                        (source.x + along * source.w) / width,
                        (source.y + down * source.h) / height,
                    ),
                    Color::new(light * tint.r, light * tint.g, light * tint.b, 1.0),
                    (0.0, 0.0),
                    marks::SPRITE,
                )));
            }
        }
        index_lattice(mesh, columns, rows);
        self.submit();
    }

    /// Draws a shadow over the flat quad `corners`: a lattice of black.
    pub fn draw_face_shadow(
        &mut self,
        corners: &[(f64, f64); 4],
        shade: &ShadeLattice,
        opacity: f32,
    ) {
        let (columns, rows) = (shade.columns, shade.rows);
        let (u, v) = self.white.unwrap_or((0.0, 0.0));
        let texture = self.white.map(|_| self.pages[self.white_page].clone());
        let mesh = self.begin_mesh(texture);
        for row in 0..=rows {
            let down = f64::from(row) / f64::from(rows);
            for column in 0..=columns {
                let along = f64::from(column) / f64::from(columns);
                let alpha = (1.0 - shade.light_at(column, row)) * opacity;
                mesh.vertices.push(vertex(
                    inside_quad(corners, along, down),
                    (u, v),
                    Color::new(0.0, 0.0, 0.0, alpha),
                    (0.0, 0.0),
                    marks::SPRITE,
                ));
            }
        }
        index_lattice(mesh, columns, rows);
        self.submit();
    }

    /// Gives the atlas the material light is drawn with to hide behind the scene.
    pub fn set_glow_material(&mut self, material: Option<GlowMaterial>) {
        self.glow_material = material;
    }

    /// Whether there is a glow material to draw light with.
    pub fn has_glow_material(&self) -> bool {
        self.glow_material.is_some()
    }

    /// Aims the glow material at this frame's `depth_map`.
    pub fn aim_glow(&mut self, depth_map: &DepthMap, frame: &DepthFrame) -> bool {
        self.glow_aimed = self.glow_material.is_some();
        self.glow_frame = Some(*frame);
        if let Some(material) = &self.glow_material {
            material.aim(depth_map, frame);
        }
        self.glow_aimed
    }

    /// Goes back to drawing light plain, over everything.
    pub fn release_glow(&mut self) {
        self.glow_aimed = false;
        self.glow_frame = None;
        self.glow_span = None;
    }

    /// Draws the glow `draw` is, hidden pixel by pixel behind what the depth map says is.
    pub(super) fn draw_glow_of(&mut self, draw: &SpriteDraw, quads: &[GlowQuad], colour: Color) {
        if !self.glow_aimed || self.glow_frame.is_none() {
            self.glow_span = None;
            self.draw_glow(quads, colour);
            return;
        }
        let frame = self.glow_frame.expect("checked above");
        let flat = matches!(draw.focus, Focus::Surface { .. });
        self.glow_span = Some(depth_span(frame.stamp(draw.key, draw.focus), flat));
        self.draw_glow(quads, colour);
        self.glow_span = None;
    }

    /// Binds the glow material while a run of glow draws goes by and hands drawing back.
    pub(super) fn glow_run(&mut self, glowing: bool) {
        let wanted = glowing && self.glow_aimed;
        if wanted == self.glow_bound {
            return;
        }
        self.glow_bound = wanted;
        if let Some(material) = &self.glow_material {
            if wanted {
                material.begin();
            } else {
                material.end();
            }
        }
    }

    /// Draws light of `colour` over `quads`, each a flat quad whose corners carry their own alpha.
    pub fn draw_glow(&mut self, quads: &[GlowQuad], colour: Color) {
        let screen = (f64::from(screen_width()), f64::from(screen_height()));
        if quads.is_empty() || !glow_reaches(quads, screen) {
            return;
        }
        let (u, v) = self.white.unwrap_or((0.0, 0.0));
        let texture = self.white.map(|_| self.pages[self.white_page].clone());
        self.begin_mesh(texture);
        let span = self.glow_span;
        let mesh = &mut self.scratch;
        weld_glow(quads, &mut self.welded, &mut mesh.indices);
        for &((x, y), alpha) in &self.welded {
            let mut corner = vertex(
                (x as f32, y as f32),
                (u, v),
                Color::new(colour.r, colour.g, colour.b, colour.a * alpha),
                (0.0, 0.0),
                marks::SPRITE,
            );
            if let Some(span) = span {
                corner.normal = vec4(span.x, span.y, span.z, 0.0);
            }
            mesh.vertices.push(corner);
        }
        self.submit();
    }

    /// Draws one particle: a clay blob (or little cloud) that fills the voxel `faces` outline, as one mesh.
    pub fn draw_voxel(
        &mut self,
        faces: &VoxelFaces,
        colours: &[Color; 3],
        lit: Option<f32>,
        cloud: Option<u32>,
    ) {
        let (u, v) = self.white.unwrap_or((0.0, 0.0));
        let texture = self.white.map(|_| self.pages[self.white_page].clone());
        let shape = match cloud {
            Some(seed) => self.clumps.cloud(faces, seed),
            None => self.clumps.blob(faces),
        };
        let mesh = self.begin_mesh(texture);
        for corner in &shape.corners {
            let mut colour = if lit.is_some() && cloud.is_none() {
                colours[0]
            } else {
                shaded(corner, colours)
            };
            colour.a *= corner.solid;
            let mut at = vertex(corner.at, (u, v), colour, (0.0, 0.0), marks::SPRITE);
            if let Some(strength) = lit {
                let (left, right) = blob_weights(corner.weights[1], corner.weights[2]);
                at.normal.x = blob_flag(strength);
                at.normal.y = left;
                at.normal.z = right;
            }
            mesh.vertices.push(at);
        }
        mesh.indices.extend_from_slice(&shape.indices);
        self.submit();
    }

    /// Draws the shadow baked on a column's top face: one quad, shaded by the shadow atlas.
    pub fn draw_ground_shadow(
        &mut self,
        corners: &[(f64, f64); 4],
        map_uv: &[(f32, f32); 4],
        opacity: f32,
    ) {
        let white = self.white.unwrap_or((0.0, 0.0));
        let colour = Color::new(0.0, 0.0, 0.0, opacity);
        let texture = self.pages[self.white_page].clone();
        let mesh = self.begin_mesh(Some(texture));
        for corner in 0..4 {
            let (x, y) = corners[corner];
            mesh.vertices.push(vertex(
                (x as f32, y as f32),
                white,
                colour,
                map_uv[corner],
                marks::SHADOW,
            ));
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        self.submit();
    }

    /// Draws the top of a cell of water: the quad `corners`, each corner carrying its world position.
    pub fn draw_water(
        &mut self,
        corners: &[(f64, f64); 4],
        world: &[(f32, f32); 4],
        shore: &[f32; 4],
    ) {
        self.draw_water_as(marks::WATER, corners, world, shore);
    }

    /// Draws the foam of the shore over a cell of water: what `draw_water` paints, but only the foam.
    pub fn draw_foam(
        &mut self,
        corners: &[(f64, f64); 4],
        world: &[(f32, f32); 4],
        shore: &[f32; 4],
    ) {
        self.draw_water_as(marks::FOAM, corners, world, shore);
    }

    /// Draws the foam of a wave climbing the face of the bank.
    pub fn draw_wall_foam(&mut self, corners: &[(f64, f64); 4], along: &[(f32, f32); 4]) {
        self.draw_water_as(marks::WALL_FOAM, corners, along, &[0.0; 4]);
    }

    /// Draws the quad `corners` with the mark `kind`, which says what the shader paints on it.
    fn draw_water_as(
        &mut self,
        kind: f32,
        corners: &[(f64, f64); 4],
        world: &[(f32, f32); 4],
        shore: &[f32; 4],
    ) {
        let texture = self.pages[self.white_page].clone();
        let solid = self.white.filter(|_| self.stamp.is_some());
        let mesh = self.begin_mesh(Some(texture));
        for corner in 0..4 {
            let mut point = vertex(
                (corners[corner].0 as f32, corners[corner].1 as f32),
                solid.unwrap_or(world[corner]),
                WHITE,
                (0.0, 0.0),
                marks::SPRITE,
            );
            point.normal.x = kind;
            point.normal.y = shore[corner];
            mesh.vertices.push(point);
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        self.submit();
    }

    /// Draws a sprite's artwork as the water shows it: the polygon `points` on a water top.
    pub fn draw_reflection(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        points: &[(f64, f64)],
        uv: &[(f64, f64)],
        colour: Color,
    ) {
        let wobble = self.config.ripple / self.texture(texture).width();
        self.draw_polygon(texture, frame, points, uv, colour, marks::WOBBLE + wobble);
    }

    /// Draws `frame`'s artwork over the convex polygon `points`, each corner reading it at the matching `uv`.
    fn draw_polygon(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        points: &[(f64, f64)],
        uv: &[(f64, f64)],
        colour: Color,
        mark: f32,
    ) {
        if points.len() < 3 || points.len() != uv.len() {
            return;
        }
        let (texture, frame) = self.page_of(texture, frame);
        let source = self.source(frame);
        let (width, height) = (texture.width(), texture.height());
        let mesh = self.begin_mesh(Some(texture));
        for (point, read) in points.iter().zip(uv) {
            let mut corner = vertex(
                (point.0 as f32, point.1 as f32),
                (
                    (source.x + read.0 as f32 * source.w) / width,
                    (source.y + read.1 as f32 * source.h) / height,
                ),
                colour,
                (0.0, mark),
                marks::SPRITE,
            );
            if mark >= marks::WOBBLE {
                corner.normal.z = source.x / width * 0.5;
                corner.normal.w = -(source.x + source.w) / width;
            }
            mesh.vertices.push(corner);
        }
        for corner in 1..points.len() - 1 {
            let corner = corner as u16;
            mesh.indices.extend_from_slice(&[0, corner, corner + 1]);
        }
        self.submit();
    }

    /// Draws a sprite's artwork as a shadow on the ground: the polygon `points`.
    pub fn draw_silhouette(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        points: &[(f64, f64)],
        uv: &[(f64, f64)],
        alphas: &[f32],
    ) {
        if points.len() < 3 || points.len() != uv.len() || points.len() != alphas.len() {
            return;
        }
        let (texture, frame) = self.page_of(texture, frame);
        let source = self.source(frame);
        let (width, height) = (texture.width(), texture.height());
        let mesh = self.begin_mesh(Some(texture));
        for ((point, read), alpha) in points.iter().zip(uv).zip(alphas) {
            mesh.vertices.push(vertex(
                (point.0 as f32, point.1 as f32),
                (
                    (source.x + read.0 as f32 * source.w) / width,
                    (source.y + read.1 as f32 * source.h) / height,
                ),
                Color::new(0.0, 0.0, 0.0, *alpha),
                (0.0, 0.0),
                marks::SPRITE,
            ));
        }
        for corner in 1..points.len() - 1 {
            let corner = corner as u16;
            mesh.indices.extend_from_slice(&[0, corner, corner + 1]);
        }
        self.submit();
    }

    /// Draws the clipped fan of a ground ellipse using the atlas scratch mesh.
    pub fn draw_ground_ellipse(&mut self, triangles: &[[ShadowVertex; 3]]) {
        if triangles.is_empty() {
            return;
        }
        let mesh = self.begin_mesh(None);
        for triangle in triangles {
            for &((x, y), alpha) in triangle {
                mesh.vertices.push(Vertex::new(
                    x as f32,
                    y as f32,
                    0.0,
                    0.0,
                    0.0,
                    Color::new(0.0, 0.0, 0.0, alpha),
                ));
                mesh.indices.push((mesh.vertices.len() - 1) as u16);
            }
        }
        self.submit();
    }
}

/// The point of the quad `corners` a share `along` its top and a share `down` it.
fn inside_quad(corners: &[(f64, f64); 4], along: f64, down: f64) -> (f32, f32) {
    let top = (
        corners[0].0 + (corners[1].0 - corners[0].0) * along,
        corners[0].1 + (corners[1].1 - corners[0].1) * along,
    );
    let bottom = (
        corners[3].0 + (corners[2].0 - corners[3].0) * along,
        corners[3].1 + (corners[2].1 - corners[3].1) * along,
    );
    (
        (top.0 + (bottom.0 - top.0) * down) as f32,
        (top.1 + (bottom.1 - top.1) * down) as f32,
    )
}

/// Adds the triangles of a lattice of `columns` by `rows` quads, whose corners are in `mesh` row by row.
fn index_lattice(mesh: &mut Mesh, columns: u32, rows: u32) {
    for row in 0..rows {
        for column in 0..columns {
            let corner = (row * (columns + 1) + column) as u16;
            let next = corner + columns as u16 + 1;
            mesh.indices
                .extend_from_slice(&[corner, corner + 1, next + 1, corner, next + 1, next]);
        }
    }
}

#[cfg(test)]
#[path = "meshes.test.rs"]
mod tests;
