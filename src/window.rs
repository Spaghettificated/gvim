use image::{Rgb, Rgba, RgbaImage};
use imageproc::{drawing::Canvas, map::map_pixels_mut_parallel};
use itertools::Itertools;
use pixels::{Pixels, PixelsBuilder, SurfaceTexture, wgpu};
use winit::{dpi::PhysicalSize, event_loop::ActiveEventLoop, window::Window};

pub struct AppWindow<'win>{
    window: &'win Window,
    pixels: Pixels<'win>,
}
impl AppWindow<'_>{
    pub fn new(event_loop: &ActiveEventLoop) -> Self{
        let window = event_loop.create_window(Window::default_attributes()).unwrap();
        let window: &'static Window = Box::leak(Box::new(window));
        let size = window.inner_size();

        let surface = SurfaceTexture::new(size.width, size.height, window);

        let mut pixels = PixelsBuilder::new(size.width, size.height, surface)
            .request_adapter_options(wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
            })
            .build().expect("create pixels");
        pixels.set_present_mode(wgpu::PresentMode::Fifo);

        AppWindow { window, pixels }
    }
}

pub struct Screen<'win>{
    pixels: Pixels<'win>,
    size: (u32, u32),
}

impl Canvas for Screen<'_>{
    type Pixel = Rgba<u8>;

    fn dimensions(&self) -> (u32, u32) {
        self.size
    }

    fn get_pixel(&self, x: u32, y: u32) -> Self::Pixel {
        let pos = 4* (x + self.size.0 * y) as usize;
        let pixel = [0, 1, 2, 3].map(|i|{
            self.pixels.frame()[i + pos]
        });
        pixel.into()
    }

    fn draw_pixel(&mut self, x: u32, y: u32, color: Self::Pixel) {
        let frame = self.pixels.frame_mut();
        let pos = 4* (x + self.size.0 * y) as usize;
        for i in 0..4{
            frame[i+pos] = color.0[i] 
        }
    }
}

pub struct Display<'win>{
    pixels: Pixels<'win>,
    pub buffer: RgbaImage,
    pub flush_color: Rgba<u8>
}
impl Display<'_>{
    pub fn new<'a>(event_loop: &ActiveEventLoop, window: &'a Window, flush_color: Rgba<u8>) -> Display<'a>{
        let size = window.inner_size();
        let surface = SurfaceTexture::new(size.width, size.height, window);
        let mut pixels = PixelsBuilder::new(size.width, size.height, surface)
            .request_adapter_options(wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
            })
            .build().expect("create pixels");
        pixels.set_present_mode(wgpu::PresentMode::Fifo);

        Display {
            pixels, 
            buffer: RgbaImage::from_pixel(size.width, size.height, flush_color),
            flush_color,
        }
    }
    pub fn size(&self) -> (u32, u32){
        (self.buffer.width(), self.buffer.height())
    }
    pub fn resize(&mut self, new_size: PhysicalSize<u32>){
        self.pixels.resize_surface(new_size.width, new_size.height).ok();
        self.pixels.resize_buffer(new_size.width, new_size.height).ok();
        self.buffer = RgbaImage::from_pixel(new_size.width, new_size.height, self.flush_color)
    }
    pub fn flush(&mut self){
        map_pixels_mut_parallel(&mut self.buffer, |_| self.flush_color);
    }
    pub fn redraw(&mut self) -> Result<(), pixels::Error>{
        self.pixels.frame_mut().copy_from_slice(self.buffer.as_raw());
        self.pixels.render()
    }
}