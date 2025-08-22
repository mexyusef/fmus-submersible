//! Visualization components for underwater vessel simulation.
//!
//! This module provides tools for visualizing simulation data including
//! sonar displays, tactical maps, and vessel models.

#[cfg(feature = "egui")]
pub mod sonar_display;

#[cfg(feature = "egui")]
pub mod tactical_map;

#[cfg(feature = "egui")]
pub mod vessel_model;

#[cfg(feature = "plotters")]
pub mod charts;

use serde::{Serialize, Deserialize};
use crate::physics::Position3D;

/// Color representation for visualization
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    /// Create a new color
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }
    
    /// Create an RGB color with full alpha
    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self::new(r, g, b, 1.0)
    }
    
    /// Create a grayscale color
    pub fn gray(value: f32) -> Self {
        Self::rgb(value, value, value)
    }
    
    /// Common colors
    pub const BLACK: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    pub const WHITE: Color = Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
    pub const RED: Color = Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
    pub const GREEN: Color = Color { r: 0.0, g: 1.0, b: 0.0, a: 1.0 };
    pub const BLUE: Color = Color { r: 0.0, g: 0.0, b: 1.0, a: 1.0 };
    pub const YELLOW: Color = Color { r: 1.0, g: 1.0, b: 0.0, a: 1.0 };
    pub const CYAN: Color = Color { r: 0.0, g: 1.0, b: 1.0, a: 1.0 };
    pub const MAGENTA: Color = Color { r: 1.0, g: 0.0, b: 1.0, a: 1.0 };
    pub const ORANGE: Color = Color { r: 1.0, g: 0.5, b: 0.0, a: 1.0 };
    pub const PURPLE: Color = Color { r: 0.5, g: 0.0, b: 1.0, a: 1.0 };
}

/// 2D point for visualization
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    pub x: f32,
    pub y: f32,
}

impl Point2D {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

impl From<Position3D> for Point2D {
    fn from(pos: Position3D) -> Self {
        Self::new(pos.x as f32, pos.y as f32)
    }
}

/// Rectangle for visualization
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }
    
    pub fn contains(&self, point: Point2D) -> bool {
        point.x >= self.x && 
        point.x <= self.x + self.width &&
        point.y >= self.y && 
        point.y <= self.y + self.height
    }
    
    pub fn center(&self) -> Point2D {
        Point2D::new(
            self.x + self.width / 2.0,
            self.y + self.height / 2.0
        )
    }
}

/// Visualization settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualizationSettings {
    /// Background color
    pub background_color: Color,
    
    /// Grid color
    pub grid_color: Color,
    
    /// Text color
    pub text_color: Color,
    
    /// Show grid
    pub show_grid: bool,
    
    /// Show coordinates
    pub show_coordinates: bool,
    
    /// Show scale
    pub show_scale: bool,
    
    /// Animation speed
    pub animation_speed: f32,
    
    /// Update frequency in Hz
    pub update_frequency: f32,
}

impl Default for VisualizationSettings {
    fn default() -> Self {
        Self {
            background_color: Color::BLACK,
            grid_color: Color::gray(0.3),
            text_color: Color::WHITE,
            show_grid: true,
            show_coordinates: true,
            show_scale: true,
            animation_speed: 1.0,
            update_frequency: 30.0,
        }
    }
}

/// Drawable object trait
pub trait Drawable {
    fn draw(&self, renderer: &mut dyn Renderer);
}

/// Renderer trait for different backends
pub trait Renderer {
    fn clear(&mut self, color: Color);
    fn draw_line(&mut self, start: Point2D, end: Point2D, color: Color, thickness: f32);
    fn draw_circle(&mut self, center: Point2D, radius: f32, color: Color, filled: bool);
    fn draw_rectangle(&mut self, rect: Rect, color: Color, filled: bool);
    fn draw_text(&mut self, text: &str, position: Point2D, color: Color, size: f32);
    fn draw_polygon(&mut self, points: &[Point2D], color: Color, filled: bool);
}

/// Viewport for managing view transformations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Viewport {
    /// View center in world coordinates
    pub center: Point2D,
    
    /// Zoom level (1.0 = normal, >1.0 = zoomed in, <1.0 = zoomed out)
    pub zoom: f32,
    
    /// Viewport size in pixels
    pub size: Point2D,
    
    /// Rotation in radians
    pub rotation: f32,
}

impl Viewport {
    pub fn new(center: Point2D, zoom: f32, size: Point2D) -> Self {
        Self {
            center,
            zoom,
            size,
            rotation: 0.0,
        }
    }
    
    /// Convert world coordinates to screen coordinates
    pub fn world_to_screen(&self, world_pos: Point2D) -> Point2D {
        let relative_x = (world_pos.x - self.center.x) * self.zoom;
        let relative_y = (world_pos.y - self.center.y) * self.zoom;
        
        // Apply rotation if needed
        let (cos_r, sin_r) = if self.rotation != 0.0 {
            (self.rotation.cos(), self.rotation.sin())
        } else {
            (1.0, 0.0)
        };
        
        let rotated_x = relative_x * cos_r - relative_y * sin_r;
        let rotated_y = relative_x * sin_r + relative_y * cos_r;
        
        Point2D::new(
            self.size.x / 2.0 + rotated_x,
            self.size.y / 2.0 - rotated_y, // Flip Y for screen coordinates
        )
    }
    
    /// Convert screen coordinates to world coordinates
    pub fn screen_to_world(&self, screen_pos: Point2D) -> Point2D {
        let relative_x = screen_pos.x - self.size.x / 2.0;
        let relative_y = -(screen_pos.y - self.size.y / 2.0); // Flip Y back
        
        // Apply inverse rotation if needed
        let (cos_r, sin_r) = if self.rotation != 0.0 {
            ((-self.rotation).cos(), (-self.rotation).sin())
        } else {
            (1.0, 0.0)
        };
        
        let rotated_x = relative_x * cos_r - relative_y * sin_r;
        let rotated_y = relative_x * sin_r + relative_y * cos_r;
        
        Point2D::new(
            self.center.x + rotated_x / self.zoom,
            self.center.y + rotated_y / self.zoom,
        )
    }
    
    /// Pan the viewport
    pub fn pan(&mut self, delta: Point2D) {
        self.center.x += delta.x / self.zoom;
        self.center.y += delta.y / self.zoom;
    }
    
    /// Zoom the viewport
    pub fn zoom_at(&mut self, screen_pos: Point2D, zoom_factor: f32) {
        let world_pos = self.screen_to_world(screen_pos);
        self.zoom *= zoom_factor;
        self.zoom = self.zoom.clamp(0.01, 100.0);
        
        // Adjust center to keep the zoom point fixed
        let new_world_pos = self.screen_to_world(screen_pos);
        self.center.x += world_pos.x - new_world_pos.x;
        self.center.y += world_pos.y - new_world_pos.y;
    }
    
    /// Rotate the viewport
    pub fn rotate(&mut self, angle: f32) {
        self.rotation += angle;
        self.rotation = self.rotation % (2.0 * std::f32::consts::PI);
    }
}

impl Default for Viewport {
    fn default() -> Self {
        Self::new(
            Point2D::new(0.0, 0.0),
            1.0,
            Point2D::new(800.0, 600.0),
        )
    }
}

/// Animation system for smooth transitions
#[derive(Debug, Clone)]
pub struct Animation {
    /// Current time
    pub current_time: f32,
    
    /// Duration of animation
    pub duration: f32,
    
    /// Animation curve
    pub curve: AnimationCurve,
    
    /// Is animation playing
    pub playing: bool,
    
    /// Loop animation
    pub looping: bool,
}

/// Animation curves
#[derive(Debug, Clone, Copy)]
pub enum AnimationCurve {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Bounce,
}

impl Animation {
    pub fn new(duration: f32, curve: AnimationCurve) -> Self {
        Self {
            current_time: 0.0,
            duration,
            curve,
            playing: false,
            looping: false,
        }
    }
    
    pub fn play(&mut self) {
        self.playing = true;
        self.current_time = 0.0;
    }
    
    pub fn pause(&mut self) {
        self.playing = false;
    }
    
    pub fn stop(&mut self) {
        self.playing = false;
        self.current_time = 0.0;
    }
    
    pub fn update(&mut self, delta_time: f32) {
        if !self.playing {
            return;
        }
        
        self.current_time += delta_time;
        
        if self.current_time >= self.duration {
            if self.looping {
                self.current_time = 0.0;
            } else {
                self.current_time = self.duration;
                self.playing = false;
            }
        }
    }
    
    pub fn progress(&self) -> f32 {
        if self.duration <= 0.0 {
            return 1.0;
        }
        
        let t = (self.current_time / self.duration).clamp(0.0, 1.0);
        
        match self.curve {
            AnimationCurve::Linear => t,
            AnimationCurve::EaseIn => t * t,
            AnimationCurve::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            AnimationCurve::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - 2.0 * (1.0 - t) * (1.0 - t)
                }
            },
            AnimationCurve::Bounce => {
                let t = 1.0 - t;
                1.0 - (t * t * ((1.70158 + 1.0) * t - 1.70158))
            },
        }
    }
    
    pub fn is_finished(&self) -> bool {
        !self.playing && self.current_time >= self.duration
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_color_creation() {
        let color = Color::rgb(1.0, 0.5, 0.0);
        assert_eq!(color.r, 1.0);
        assert_eq!(color.g, 0.5);
        assert_eq!(color.b, 0.0);
        assert_eq!(color.a, 1.0);
    }
    
    #[test]
    fn test_viewport_transformations() {
        let mut viewport = Viewport::new(
            Point2D::new(0.0, 0.0),
            1.0,
            Point2D::new(800.0, 600.0),
        );
        
        let world_pos = Point2D::new(100.0, 100.0);
        let screen_pos = viewport.world_to_screen(world_pos);
        let back_to_world = viewport.screen_to_world(screen_pos);
        
        assert!((back_to_world.x - world_pos.x).abs() < 0.1);
        assert!((back_to_world.y - world_pos.y).abs() < 0.1);
    }
    
    #[test]
    fn test_animation() {
        let mut animation = Animation::new(1.0, AnimationCurve::Linear);
        
        assert!(!animation.playing);
        assert_eq!(animation.progress(), 0.0);
        
        animation.play();
        assert!(animation.playing);
        
        animation.update(0.5);
        assert_eq!(animation.progress(), 0.5);
        
        animation.update(0.6);
        assert!(!animation.playing);
        assert_eq!(animation.progress(), 1.0);
    }
}
