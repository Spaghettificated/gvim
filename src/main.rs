
use imageproc::drawing::draw_polygon_mut;
use imageproc::point::Point;
use pixels::{Pixels, PixelsBuilder, SurfaceTexture, wgpu};
use winit::application::ApplicationHandler;
use winit::error::EventLoopError;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};
use image::{ImageBuffer, Rgba, RgbaImage};

use crate::brush::{Brush, CircleBrush, HexBrush, RandomizerHexBrush};
use crate::hex::hexagon;
use crate::palletes::palette_from_raw;

pub mod hex;
pub mod palletes;
pub mod brush;
pub mod app;

// #[derive(Default)]
struct App<'a> {
    window: Option<&'a Window>,
    pixels: Option<Pixels<'a>>,
    canvas: Option<RgbaImage>,
    drawing: bool,
    canvas_size: (u32, u32),
    cursor: Option<Point<f32>>,
    palette: Vec<Rgba<u8>>,
    color: Option<Rgba<u8>>,
    brush: Option<Box<dyn Brush>>,
}
impl App<'_> {
    fn draw(&mut self){
        if self.drawing {
            if let Some(ref mut canvas) = self.canvas {
                if let (Some(cursor), Some(color)) = (self.cursor, self.color) {
                    if let Some(brush) = &mut self.brush {
                        brush.draw(canvas, cursor, color);
                    }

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
                    let x = position.x as f32 - ((size.width as f32 - self.canvas_size.0 as f32) / 2.);
                    let y = position.y as f32 - ((size.height as f32 - self.canvas_size.1 as f32) / 2.);
                    self.cursor = Some(Point::new(x, y));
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
    let palette: Vec<Rgba<u8>> = palette_from_raw(&palletes::RUST_GOLD);
    let c = palette[0].clone();
    let mut app = App {
        window: None,
        pixels: None,
        canvas: None,
        drawing: false,
        canvas_size: (800, 600),
        cursor: None,
        palette: palette.clone(),
        color: Some(c),
        // brush: Some(Box::new(HexBrush{size: 15.}))
        brush: Some(Box::new(RandomizerHexBrush{size: 15., colors: palette.clone()}))
    };

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut app)
}


