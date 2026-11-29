// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use glam::Vec2;
use iced;

use damascus::geometry::rectangle::Rectangle;

use crate::app::Context;

use super::Widget;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum PanZoomMessage {
    Zoom(f32),
    BeginPan,
    EndPan,
    MoveCursor(Vec2),
    Resize(Rectangle),
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct PanZoom {
    zoom: f32,
    reciprocal_zoom: f32,
    pub pan: Vec2,
    #[serde(skip)]
    pub panning: bool,
    #[serde(skip)]
    pub previous_cursor_position: Vec2,
    #[serde(skip)]
    pub cursor_position: Vec2,
    #[serde(skip)]
    // TODO wouldn't skip this if resizing windows programmatically worked on wayland
    bounds: Rectangle,
}

impl Default for PanZoom {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            reciprocal_zoom: 1.0,
            pan: Vec2::ZERO,
            panning: false,
            previous_cursor_position: Vec2::ZERO,
            cursor_position: Vec2::ZERO,
            bounds: Rectangle::default(),
        }
    }
}

impl PanZoom {
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    pub fn reciprocal_zoom(&self) -> f32 {
        self.reciprocal_zoom
    }

    pub fn bounds(&self) -> &Rectangle {
        &self.bounds
    }

    pub fn local_cursor_velocity(&self) -> Vec2 {
        self.local_cursor_position() - self.previous_local_cursor_position()
    }

    pub fn global_cursor_velocity(&self) -> Vec2 {
        self.cursor_position - self.previous_cursor_position
    }

    pub fn local_cursor_position(&self) -> Vec2 {
        self.canvas_to_local(self.canvas_cursor_position())
    }

    pub fn previous_local_cursor_position(&self) -> Vec2 {
        self.canvas_to_local(self.previous_canvas_cursor_position())
    }

    pub fn canvas_cursor_position(&self) -> Vec2 {
        self.global_to_canvas(self.global_cursor_position())
    }

    pub fn previous_canvas_cursor_position(&self) -> Vec2 {
        self.global_to_canvas(self.previous_global_cursor_position())
    }

    pub fn global_cursor_position(&self) -> Vec2 {
        self.cursor_position
    }

    pub fn previous_global_cursor_position(&self) -> Vec2 {
        self.previous_cursor_position
    }

    pub fn global_to_canvas(&self, position: Vec2) -> Vec2 {
        position - self.bounds.center + self.bounds.half_size()
    }

    pub fn canvas_to_global(&self, position: Vec2) -> Vec2 {
        position + self.bounds.center - self.bounds.half_size()
    }

    pub fn local_to_canvas(&self, position: Vec2) -> Vec2 {
        Vec2::new(
            (position.x + self.pan.x) * self.reciprocal_zoom + 0.5 * self.bounds.size.x,
            0.5 * self.bounds.size.y - (position.y + self.pan.y) * self.reciprocal_zoom,
        )
    }

    pub fn canvas_to_local(&self, position: Vec2) -> Vec2 {
        Vec2::new(
            self.zoom * (position.x - 0.5 * self.bounds.size.x) - self.pan.x,
            self.zoom * (0.5 * self.bounds.size.y - position.y) - self.pan.y,
        )
    }

    pub fn global_to_local(&self, position: Vec2) -> Vec2 {
        self.canvas_to_local(self.global_to_canvas(position))
    }

    pub fn local_to_global(&self, position: Vec2) -> Vec2 {
        self.local_to_canvas(self.canvas_to_global(position))
    }

    pub fn local_bounds(&self) -> Rectangle {
        self.global_to_local_rectangle(&self.bounds)
    }

    pub fn global_to_local_rectangle(&self, bounds: &Rectangle) -> Rectangle {
        Rectangle {
            center: self.global_to_local(bounds.center),
            size: bounds.size * self.zoom,
        }
    }

    pub fn local_to_canvas_rectangle(&self, bounds: &Rectangle) -> Rectangle {
        Rectangle {
            center: self.local_to_canvas(bounds.center),
            size: bounds.size * self.reciprocal_zoom,
        }
    }

    pub fn cursor_in_bounds(&self) -> bool {
        self.bounds.contains(self.cursor_position)
    }
}

impl Widget<PanZoomMessage> for PanZoom {
    fn update(
        &mut self,
        _context: &mut Context,
        message: PanZoomMessage,
    ) -> iced::Task<PanZoomMessage> {
        match message {
            PanZoomMessage::Zoom(zoom) => {
                let cursor_position_before: Vec2 = self.local_cursor_position();

                self.zoom /= zoom.exp();
                self.reciprocal_zoom = 1. / self.zoom;

                let cursor_position: Vec2 = self.local_cursor_position();

                self.pan += cursor_position - cursor_position_before;
            }
            PanZoomMessage::BeginPan => {
                if self.bounds.contains(self.cursor_position) {
                    self.panning = true;
                }
            }
            PanZoomMessage::EndPan => self.panning = false,
            PanZoomMessage::MoveCursor(cursor_position) => {
                if self.panning {
                    let drag_delta: Vec2 = Vec2::new(
                        cursor_position.x - self.cursor_position.x,
                        self.cursor_position.y - cursor_position.y,
                    ) * self.zoom;
                    self.pan += drag_delta;
                }
                self.previous_cursor_position = self.cursor_position;
                self.cursor_position = cursor_position;
            }
            PanZoomMessage::Resize(bounds) => self.bounds = bounds,
        }
        iced::Task::none()
    }
}
