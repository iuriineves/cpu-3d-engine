use std::{num::NonZeroU32, rc::Rc};

mod camera;
mod framebuffer;
mod math;
mod mesh;
mod renderer;
mod test_models;
mod transform;

use softbuffer::{Context, Surface};
use winit::{
    application::ApplicationHandler,
    event::{self, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle},
    window::Window,
};

use crate::{
    camera::Camera,
    framebuffer::FrameBuffer,
    math::{mat4::Mat4, vector2::Vec2, vector3::Vec3},
    mesh::Mesh,
    renderer::Renderer,
    test_models::suzanne::{self, suzanne},
    transform::Transform,
};

struct App {
    context: Option<Context<OwnedDisplayHandle>>,
    surface: Option<Surface<OwnedDisplayHandle, Rc<Window>>>,
    framebuffer: FrameBuffer,
    window: Option<Rc<Window>>,
}

impl App {
    fn new() -> Self {
        Self {
            context: None,
            surface: None,
            framebuffer: FrameBuffer::new(1280, 720),
            window: None,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let width = 1280;
        let height = 720;
        self.window = Some(Rc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("3D Rendering Engine")
                        .with_inner_size(winit::dpi::LogicalSize::new(width, height)),
                )
                .unwrap(),
        ));
        self.context = Some(softbuffer::Context::new(event_loop.owned_display_handle()).unwrap());
        self.surface = Some(
            softbuffer::Surface::new(
                self.context.as_ref().unwrap(),
                Rc::clone(self.window.as_ref().unwrap()),
            )
            .unwrap(),
        );
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: event::WindowEvent,
    ) {
        let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else {
            return;
        };
        if window.id() != window_id {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if size.width == 0 || size.height == 0 {
                    return;
                }
                self.framebuffer.resize(size.width, size.height);
                window.request_redraw();
            }

            WindowEvent::RedrawRequested => {
                let size = window.inner_size();
                let (Some(width), Some(height)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                else {
                    return;
                };
                self.framebuffer.resize(width.get(), height.get());
                surface.resize(width, height).unwrap();

                self.framebuffer.clear(0x00000000);
                let cube = suzanne();
                let camera = Camera::new(
                    Vec3::ZERO,
                    Vec3::new(0.0, 0.0, -1.0),
                    Vec3::new(0.0, 1.0, 0.0),
                );
                let transform = Transform::new(
                    Vec3::new(0.0, 0.0, -1.5),
                    Vec3::new(-0.3, 0.5, 0.0),
                    Vec3::UNIT,
                );

                let projection =
                    Mat4::perspective(std::f32::consts::FRAC_PI_2, 1280.0 / 720.0, 0.1, 1000.0);
                let mut renderer = Renderer::new(&mut self.framebuffer);

                renderer.render_mesh(&cube, &camera, &transform, &projection, 0x000000FF, true);

                let mut buffer = surface.buffer_mut().unwrap();

                buffer.clone_from_slice(self.framebuffer.pixels());

                buffer.present().unwrap();
                window.request_redraw();
            }
            _ => {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new();
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut app).unwrap();
}
