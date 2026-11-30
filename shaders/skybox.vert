#version 330 core

// A fullscreen triangle needs no vertex buffer; only an empty VAO is bound.
out vec2 clipPosition;

void main()
{
    const vec2 positions[3] = vec2[](
        vec2(-1.0, -1.0),
        vec2( 3.0, -1.0),
        vec2(-1.0,  3.0)
    );

    clipPosition = positions[gl_VertexID];
    // A depth of 1.0 places the sky behind all scene geometry.
    gl_Position = vec4(clipPosition, 1.0, 1.0);
}
