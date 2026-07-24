use firmware::app::App;
use pixels::{Pixels, SurfaceTexture};
use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

use crate::{
    board::SimBoard,
    config::{HEIGHT, SCALE, WIDTH},
};

pub struct Simulator {
    board: SimBoard,
    app: App,
    window: Option<Arc<Window>>,
    pixels: Option<Pixels<'static>>,
}

impl Simulator {
    pub fn new() -> Self {
        Self {
            board: SimBoard::new(),
            app: App::new(),
            window: None,
            pixels: None,
        }
    }
}

impl ApplicationHandler for Simulator {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let size = LogicalSize::new(WIDTH as f64, HEIGHT as f64);
        let scaled_width: u32 = WIDTH * SCALE;
        let scaled_height: u32 = HEIGHT * SCALE;
        let scaled_size = LogicalSize::new(scaled_width as f64, scaled_height as f64);

        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("Chess Bot")
                        .with_inner_size(scaled_size)
                        .with_min_inner_size(size)
                        .with_resizable(false),
                )
                .unwrap(),
        );

        let surface_texture = SurfaceTexture::new(scaled_width, scaled_height, window.clone());
        let pixels = Pixels::new(WIDTH, HEIGHT, surface_texture).unwrap();

        self.window = Some(window);
        self.pixels = Some(pixels);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                let frame = self.pixels.as_mut().unwrap().frame_mut();
                frame.copy_from_slice(self.board.display_rgba());

                if let Err(err) = self.pixels.as_mut().unwrap().render() {
                    eprintln!("pixels render failed: {err}");
                    event_loop.exit();
                }
            }
            _ => (),
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        self.app.tick(&mut self.board);

        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}
