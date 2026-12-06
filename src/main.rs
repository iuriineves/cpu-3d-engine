use core::f32;
use std::{f32::consts::FRAC_PI_4, num::NonZeroU32, rc::Rc};

mod camera;
mod color;
mod directional_light;
mod framebuffer;
mod math;
mod mesh;
mod plane;
mod render_object;
mod renderer;
mod scene;
mod test_models;
mod transform;
mod triangle;

use softbuffer::{Context, Surface};
use winit::{
    application::ApplicationHandler,
    event::{self, DeviceEvent, ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle},
    keyboard::{KeyCode, PhysicalKey},
    window::{self, Window},
};

use crate::{
    camera::Camera,
    color::Color,
    directional_light::DirectionalLight,
    framebuffer::FrameBuffer,
    math::{mat4::Mat4, vector2::Vec2, vector3::Vec3},
    mesh::Mesh,
    render_object::RenderObject,
    renderer::Renderer,
    scene::Scene,
    test_models::{
        cow,
        suzanne::{self, suzanne},
    },
    transform::Transform,
};

struct App {
    context: Option<Context<OwnedDisplayHandle>>,
    surface: Option<Surface<OwnedDisplayHandle, Rc<Window>>>,
    framebuffer: FrameBuffer,
    scene: Scene,
    rotation: Vec2,
    distance: f32,
    window: Option<Rc<Window>>,
}

impl App {
    fn new() -> Self {
        let mut scene = Scene::new(
            Camera::new(
                Vec3::ZERO,
                Vec3::new(0.0, 0.0, -5.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            Mat4::perspective(f32::consts::FRAC_PI_2, 1280.0 / 720.0, 0.1, 1000.0),
        );
        let cow = RenderObject::new(
            suzanne(),
            Transform::new(
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.5, 0.0),
                Vec3::UNIT,
            ),
            Color::new(255, 255, 255, 255),
        );
        scene.add_object(cow);
        let light = DirectionalLight::new(Vec3::new(-1.0, -1.0, 0.0), 1.0, Color::RED);
        scene.add_light(light);
        Self {
            context: None,
            surface: None,
            framebuffer: FrameBuffer::new(1280, 720),
            scene,
            distance: 5.0,
            rotation: Vec2::ZERO,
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
        self.window.as_ref().unwrap().set_cursor_visible(false);

        self.window
            .as_ref()
            .unwrap()
            .set_cursor_grab(winit::window::CursorGrabMode::Locked)
            .or_else(|_| {
                self.window
                    .as_ref()
                    .unwrap()
                    .set_cursor_grab(winit::window::CursorGrabMode::Confined)
            })
            .unwrap();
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
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if size.width == 0 || size.height == 0 {
                    return;
                }
                self.framebuffer.resize(size.width, size.height);
                self.scene.projection = Mat4::perspective(
                    f32::consts::FRAC_PI_2,
                    size.width as f32 / size.height as f32,
                    0.1,
                    1000.0,
                );
                window.request_redraw();
            }

            WindowEvent::MouseWheel {
                device_id,
                delta,
                phase,
            } => {
                if let event::MouseScrollDelta::LineDelta(_, y) = delta {
                    self.distance = (self.distance - y / 5.0).clamp(1.0, 10.0)
                }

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

                self.scene.camera.orbit(
                    Vec3::ZERO,
                    self.distance,
                    self.rotation.x,
                    self.rotation.y,
                );

                let renderer = Renderer::new(&mut self.framebuffer);
                self.scene.render(renderer);

                let mut buffer = surface.buffer_mut().unwrap();

                buffer.clone_from_slice(self.framebuffer.pixels());

                buffer.present().unwrap();
                window.request_redraw();
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        device_id: event::DeviceId,
        event: event::DeviceEvent,
    ) {
        if let DeviceEvent::MouseMotion { delta } = event {
            self.rotation.x -= (delta.0 / 500.0) as f32;
            self.rotation.y =
                (self.rotation.y + (delta.1 / 500.0) as f32).clamp(-FRAC_PI_4, FRAC_PI_4);

            self.window.as_ref().unwrap().request_redraw();
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new();
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut app).unwrap();
}
