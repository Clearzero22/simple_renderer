pub const VERTEX_SHADER: &str = r#"
#version 330 core

layout (location = 0) in vec2 a_position;
layout (location = 1) in vec2 a_tex_coords;

uniform vec2 u_resolution;

out vec2 v_tex_coords;

void main() {
    vec2 pos = a_position / u_resolution * 2.0 - 1.0;
    gl_Position = vec4(pos.x, -pos.y, 0.0, 1.0);
    v_tex_coords = a_tex_coords;
}
"#;

pub const FRAGMENT_SHADER: &str = r#"
#version 330 core

in vec2 v_tex_coords;
out vec4 f_color;

uniform sampler2D u_texture;
uniform vec4 u_fg_color;
uniform vec4 u_bg_color;
uniform int u_inverse;

void main() {
    vec4 tex_color = texture(u_texture, v_tex_coords);
    vec4 fg = u_fg_color;
    vec4 bg = u_bg_color;

    if (u_inverse == 1) {
        vec4 temp = fg;
        fg = bg;
        bg = temp;
    }

    f_color = mix(bg, fg, tex_color.r);
}
"#;
