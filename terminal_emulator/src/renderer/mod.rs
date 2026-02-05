pub mod shaders;

use glow::HasContext;
use std::rc::Rc;

pub struct Renderer {
    gl: Rc<glow::Context>,
    program: <glow::Context as HasContext>::Program,
    vao: <glow::Context as HasContext>::VertexArray,
    _vbo: <glow::Context as HasContext>::Buffer,
    _cell_width: f32,
    _cell_height: f32,
}

impl Renderer {
    pub fn new(
        gl: Rc<glow::Context>,
        cell_width: f32,
        cell_height: f32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        unsafe {
            // Create shaders
            let vertex_shader =
                Self::compile_shader(&gl, glow::VERTEX_SHADER, shaders::VERTEX_SHADER)?;
            let fragment_shader =
                Self::compile_shader(&gl, glow::FRAGMENT_SHADER, shaders::FRAGMENT_SHADER)?;

            // Create program
            let program = gl.create_program()?;
            gl.attach_shader(program, vertex_shader);
            gl.attach_shader(program, fragment_shader);
            gl.link_program(program);

            if !gl.get_program_link_status(program) {
                let error = gl.get_program_info_log(program);
                return Err(format!("Shader link error: {}", error).into());
            }

            gl.delete_shader(vertex_shader);
            gl.delete_shader(fragment_shader);

            // Create VAO and VBO
            let vao = gl.create_vertex_array()?;
            let vbo = gl.create_buffer()?;

            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));

            // Define vertex layout: position (vec2) + tex_coords (vec2)
            let stride = std::mem::size_of::<f32>() as i32 * 4;

            // Position attribute
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, stride, 0);

            // Tex coords attribute
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(1, 2, glow::FLOAT, false, stride, stride / 2);

            gl.bind_vertex_array(None);

            Ok(Self {
                gl,
                program,
                vao,
                _vbo: vbo,
                _cell_width: cell_width,
                _cell_height: cell_height,
            })
        }
    }

    pub fn resize(&self, width: u32, height: u32) {
        unsafe {
            self.gl.viewport(0, 0, width as i32, height as i32);
        }
    }

    pub fn clear(&self, r: f32, g: f32, b: f32, a: f32) {
        unsafe {
            self.gl.clear_color(r, g, b, a);
            self.gl.clear(glow::COLOR_BUFFER_BIT);
        }
    }

    pub fn render(&self) {
        unsafe {
            self.gl.use_program(Some(self.program));
            self.gl.bind_vertex_array(Some(self.vao));
            // Rendering will be implemented with actual terminal content
        }
    }

    unsafe fn compile_shader(
        gl: &glow::Context,
        shader_type: u32,
        source: &str,
    ) -> Result<<glow::Context as HasContext>::Shader, Box<dyn std::error::Error>> {
        let shader = gl.create_shader(shader_type)?;
        gl.shader_source(shader, source);
        gl.compile_shader(shader);

        if !gl.get_shader_compile_status(shader) {
            let error = gl.get_shader_info_log(shader);
            return Err(format!("Shader compile error: {}", error).into());
        }

        Ok(shader)
    }
}
