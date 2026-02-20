use std::f32::consts::PI;

use imageproc::drawing::{draw_filled_circle_mut, draw_polygon_mut};
use imageproc::point::Point;
use itertools::Itertools;
use pixels::{Pixels, PixelsBuilder, SurfaceTexture, wgpu};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalPosition;
use winit::error::EventLoopError;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{self, Window, WindowId};
use image::{ImageBuffer, Rgba, RgbaImage};


#[derive(Default)]
struct App<'a> {
    window: Option<&'a Window>,
    pixels: Option<Pixels<'a>>,
    canvas: Option<RgbaImage>,
    drawing: bool,
    canvas_size: (u32, u32),
    brush: Option<Point<u32>>,
    palette: Vec<Rgba<u8>>,
    color: Option<Rgba<u8>>,
}
impl App<'_> {
    fn draw(&mut self){
        if self.drawing {
            if let Some(ref mut canvas) = self.canvas {
                if let (Some(brush), Some(color)) = (self.brush, self.color) {
                    
                    draw_brush(canvas, brush.x as i32, brush.y as i32, self.canvas_size, color);
                }
            }
            if let Some(window) = self.window {
                window.request_redraw();
            }
        }
    }
}

impl ApplicationHandler for App<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let canvas_size = self.canvas_size;
        let window = event_loop.create_window(Window::default_attributes()).unwrap();
        let window: &'static Window = Box::leak(Box::new(window));
        let size = window.inner_size();

        let surface = SurfaceTexture::new(size.width, size.height, window);

        let mut builder = PixelsBuilder::new(size.width, size.height, surface);
        builder = builder.request_adapter_options(wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        });
        let mut pixels = builder.build().expect("create pixels");
        pixels.set_present_mode(wgpu::PresentMode::Fifo);


        // let pixels = Pixels::new(canvas_size.0, canvas_size.1, surface).expect("Failed to create Pixels");
        self.window = Some(window);
        self.pixels = Some(pixels);

        let canvas = RgbaImage::from_pixel(canvas_size.0, canvas_size.1, Rgba([255, 255, 255, 255]));

        self.canvas = Some(canvas);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(p) = &mut self.pixels {
                    p.resize_surface(new_size.width, new_size.height).ok();
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if button == MouseButton::Left {
                    self.drawing = state == ElementState::Pressed;
                }
                self.draw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(window) = self.window {
                    let size = window.inner_size();
                    let x = (position.x as u32).saturating_sub((size.width - self.canvas_size.0) / 2);
                    let y = (position.y as u32).saturating_sub((size.height - self.canvas_size.1) / 2);
                    self.brush = Some(Point::new(x, y));
                }
                self.draw();
            }
            WindowEvent::RedrawRequested => {
                if let (Some(pixels), Some(canvas)) = (self.pixels.as_mut(), self.canvas.as_ref()) {
                    let frame = pixels.frame_mut();
                    frame.copy_from_slice(canvas.as_raw());
                    if pixels.render().is_err() {
                        event_loop.exit();
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let digit = event.text.and_then(|t| t.parse::<usize>().ok());
                if let Some(mut i) = digit {
                    i = if i==0 {10} else {i-1};
                    self.color = self.palette.get(i).copied().or(self.color);
                }
            }
            _ => (),
        }
    }
}

fn main() -> Result<(),EventLoopError> {
    // pallete: https://lospec.com/palette-list/beetbit
    // let palette = vec![
    //     0x23060fFFu32, // the last color put as first
    //     0xfff5b5FFu32,
    //     0x38be77FFu32,
    //     0x228f55FFu32,
    //     0x126133FFu32,
    //     0x74740aFFu32,
    //     0xb2ad14FFu32,
    //     0xffbe3fFFu32,
    //     0xd16110FFu32,
    //     0x872506FFu32,
    //     0x58061eFFu32,
    //     0x910631FFu32,
    //     0xf1164bFFu32,
    //     0xa98fa3FFu32,
    //     0x6e4d70FFu32,
    //     0x471847FFu32,
    // ];
    // pallete: https://lospec.com/palette-list/rust-gold-8
    let palette = vec![
        0xf6cd26ffu32,
        0xac6b26ffu32,
        0x563226ffu32,
        0x331c17ffu32,
        0xbb7f57ffu32,
        0x725956ffu32,
        0x393939ffu32,
        0x202020ffu32,
    ];
    let palette: Vec<Rgba<u8>> = palette.into_iter().map(|x| Rgba::from(u32::to_be_bytes(x))).collect();
    let c = palette[0].clone();
    let mut app = App {
        window: None,
        pixels: None,
        canvas: None,
        drawing: false,
        canvas_size: (800, 600),
        brush: None,
        palette: palette,
        color: Some(c),
    };

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut app)
}
fn hexagon(r: f32) -> [Point<i32>; 6]{
    (0..6).map(|i| {
        let angle = i as f32 * PI / 3.;
        Point::new(
            (r * f32::sin(angle)).round() as i32,
            (r * f32::cos(angle)).round() as i32,
        ) 
    }).collect_array().unwrap()
}

fn draw_brush(
    img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    x: i32,
    y: i32,
    size: (u32, u32),
    color: Rgba<u8>,
) {
    // let color = Rgba([0, 0, 0, 255]);
    // let r = 15;
    // draw_filled_circle_mut(img, (x,y), r, color);
    let r = 15.;
    let hex = hexagon(r).map(|p| p + Point::new(x, y));
    draw_polygon_mut(img, &hex, color);
}
