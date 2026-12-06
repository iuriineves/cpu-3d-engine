use crate::{
    camera::Camera, directional_light::DirectionalLight, math::mat4::Mat4, mesh::Mesh,
    render_object::RenderObject, renderer::Renderer,
};

pub struct Scene {
    pub camera: Camera,
    pub projection: Mat4,
    pub objects: Vec<RenderObject>,
    pub lights: Vec<DirectionalLight>,
}

impl Scene {
    pub fn new(camera: Camera, projection: Mat4) -> Self {
        Self {
            camera,
            projection,
            objects: Vec::new(),
            lights: Vec::new(),
        }
    }

    pub fn add_object(&mut self, object: RenderObject) {
        self.objects.push(object);
    }

    pub fn add_light(&mut self, light: DirectionalLight) {
        self.lights.push(light);
    }

    pub fn render(&self, mut renderer: Renderer) {
        for obj in &self.objects {
            renderer.render_mesh(
                &obj.mesh,
                &self.camera,
                &self.lights,
                &obj.transform,
                &self.projection,
                obj.color,
                true,
            );
        }
    }
}
