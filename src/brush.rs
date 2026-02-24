use image::{ImageBuffer, Rgba};
use imageproc::{drawing::{draw_filled_circle_mut, draw_polygon_mut}, point::Point};
use rand::{self, RngExt};

use crate::hex::{self, hexagon};


pub trait Brush {
    fn draw(
        &self,
        img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
        cursor: Point<f32>,
        color: Rgba<u8>,
    );
}

pub struct HexBrush{
    pub size: f32,
}
impl Brush for HexBrush {
    fn draw(
        &self,
        img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
        cursor: Point<f32>,
        color: Rgba<u8>,
    ) {
        let (x,y) = hex::nearest_center(cursor.x, cursor.y, self.size);
        let hex = hexagon(self.size).map(|p| p + Point::new(x.round() as i32, y.round() as i32));
        draw_polygon_mut(img, &hex, color);
    }
}

pub struct CircleBrush{
    pub r: f32,
}
impl Brush for CircleBrush {
    fn draw(
        &self,
        img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
        cursor: Point<f32>,
        color: Rgba<u8>,
    ) {
        let (x,y) = (cursor.x.round() as i32, cursor.y.round() as i32);
        draw_filled_circle_mut(img, (x,y), self.r.round() as i32, color);
    }
}

pub struct RandomizerHexBrush{
    pub size: f32,
    pub colors: Vec<Rgba<u8>>,
}
impl Brush for RandomizerHexBrush {
    fn draw(
        &self,
        img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
        cursor: Point<f32>,
        _color: Rgba<u8>,
    ) {
        let color = self.colors[rand::rng().random_range(0..self.colors.len())];
        let (x,y) = hex::nearest_center(cursor.x, cursor.y, self.size);
        let hex = hexagon(self.size).map(|p| p + Point::new(x.round() as i32, y.round() as i32));
        draw_polygon_mut(img, &hex, color);
    }
}