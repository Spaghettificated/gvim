use pixels::{Pixels, PixelsBuilder, SurfaceTexture, wgpu};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};
use image::{ImageBuffer, Rgba, RgbaImage};


#[derive(Default)]
struct App<'a> {
    window: Option<&'a Window>,
    pixels: Option<Pixels<'a>>,
    canvas: Option<RgbaImage>,
    drawing: bool,
    canvas_size: (u32, u32),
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
            }
            WindowEvent::CursorMoved { position, .. } => {
                if self.drawing {
                    if let Some(window) = self.window {
                        let size = window.inner_size();
                        let x = (position.x as u32).saturating_sub((size.width - self.canvas_size.0) / 2);
                        let y = (position.y as u32).saturating_sub((size.height - self.canvas_size.1) / 2);
                        if let Some(ref mut canvas) = self.canvas {
                            draw_brush(canvas, x as i32, y as i32, self.canvas_size);
                        }
                        window.request_redraw();
                    }
                }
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

fn main() {
    let mut app = App {
        window: None,
        pixels: None,
        canvas: None,
        drawing: false,
        canvas_size: (800, 600),
    };

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut app);
}

fn draw_brush(
    img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    x: i32,
    y: i32,
    size: (u32, u32),
) {
    let brush = 4i32;
    for yy in (y - brush)..=(y + brush) {
        for xx in (x - brush)..=(x + brush) {
            if xx >= 0 && yy >= 0 && xx < size.0 as i32 && yy < size.1 as i32 {
                img.put_pixel(xx as u32, yy as u32, Rgba([0, 0, 0, 255]));
            }
        }
    }
}
