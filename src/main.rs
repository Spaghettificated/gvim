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
    brush: Option<Point<u32>>
}
impl App<'_> {
    fn draw(&mut self){
        if self.drawing {
            if let Some(ref mut canvas) = self.canvas {
                if let Some(brush) = self.brush {
                    
                    draw_brush(canvas, brush.x as i32, brush.y as i32, self.canvas_size);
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
            _ => (),
        }
    }
}

fn main() -> Result<(),EventLoopError> {
    let mut app = App {
        window: None,
        pixels: None,
        canvas: None,
        drawing: false,
        canvas_size: (800, 600),
        brush: None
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
) {
    let color = Rgba([0, 0, 0, 255]);
    // let r = 15;
    // draw_filled_circle_mut(img, (x,y), r, color);
    let r = 15.;
    let hex = hexagon(r).map(|p| p + Point::new(x, y));
    draw_polygon_mut(img, &hex, color);
}
