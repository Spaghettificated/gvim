use image::{Rgba, RgbaImage};
use imageproc::point::Point;

use crate::brush::Brush;

pub struct App{
    canvas: RgbaImage,
    drawing: bool,
    canvas_size: (u32, u32),
    cursor: Option<Point<f32>>,
    palette: Vec<Rgba<u8>>,
    color: Rgba<u8>,
    brush: Box<dyn Brush>,
}