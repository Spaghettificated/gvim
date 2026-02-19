use pixels::{Pixels, SurfaceTexture};
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, Event, MouseButton, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::WindowBuilder;


fn main() {
    let canvas_size: (u32, u32) = (800, 600);
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Gvim")
        .with_inner_size(PhysicalSize::new(canvas_size.0, canvas_size.1))
        .build(&event_loop)
        .expect("Failed to create window");

    let size = window.inner_size();
    let surface = SurfaceTexture::new(size.width, size.height, &window);
    let mut pixels = Pixels::new(canvas_size.0, canvas_size.1, surface).expect("Failed to create Pixels");

    // Owned canvas buffer (RGBA) initialized white
    let mut canvas = vec![255u8; (canvas_size.0 * canvas_size.1 * 4) as usize];
    let mut drawing = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                pixels.resize_surface(new_size.width, new_size.height).ok();
            }
            Event::WindowEvent {
                event: WindowEvent::MouseInput { state, button, .. },
                ..
            } => {
                if button == MouseButton::Left {
                    drawing = state == ElementState::Pressed;
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CursorMoved { position, .. },
                ..
            } => {
                let size = window.inner_size();
                if drawing {
                    let x = (position.x as u32).saturating_sub((size.width - canvas_size.0) /2) ;
                    let y = (position.y as u32).saturating_sub((size.height - canvas_size.1)/2) ;

                    draw_brush(&mut canvas, x as i32, y as i32, canvas_size);
                    window.request_redraw();
                }
            }
            Event::RedrawRequested(_) => {
                // copy our canvas into the pixel frame and render
                let frame = pixels.get_frame_mut();
                frame.copy_from_slice(&canvas);
                if pixels.render().is_err() {
                    *control_flow = ControlFlow::Exit;
                    return;
                }
            }
            _ => {}
        }
    });
}

fn draw_brush(frame: &mut [u8], x: i32, y: i32, size: (u32, u32)) {
    let brush = 4i32;
    for yy in (y - brush)..=(y + brush) {
        for xx in (x - brush)..=(x + brush) {
            if xx >= 0 && yy >= 0 && xx < size.0 as i32 && yy < size.1 as i32 {
                let idx = ((yy as u32 * size.0 + xx as u32) * 4) as usize;
                frame[idx] = 0;
                frame[idx + 1] = 0;
                frame[idx + 2] = 0;
                frame[idx + 3] = 255;
            }
        }
    }
}
