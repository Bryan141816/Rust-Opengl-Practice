
#version 330 core

layout (location = 0) in vec3 aPosition;
layout (location = 1) in vec3 aNormal;
layout (location = 2) in vec2 aTexCoords;
layout (location = 3) in vec4 aTangent;

uniform mat4 model;
uniform mat4 view;
uniform mat4 projection;

out vec3 FragPos;
out vec3 Normal;
out vec2 TexCoords;
out mat3 TBN;

void main()
{
    vec4 worldPos = model * vec4(aPosition, 1.0);

    FragPos = worldPos.xyz;

    mat3 normalMatrix = mat3(transpose(inverse(model)));

    vec3 N = normalize(normalMatrix * aNormal);

    vec3 T = mat3(model) * aTangent.xyz;

    // Fall back to an arbitrary tangent when the mesh has no tangent data.
    // Normalizing a zero vector produces NaN, which would make the whole
    // lighting result invalid.
    if (dot(T, T) < 1e-8) {
        vec3 up = abs(N.y) < 0.999
            ? vec3(0.0, 1.0, 0.0)
            : vec3(1.0, 0.0, 0.0);

        T = cross(up, N);
    }

    // Make tangent orthogonal to normal.
    T = normalize(T - dot(T, N) * N);

    // Tangent handedness is stored in aTangent.w.
    float handedness = aTangent.w == 0.0 ? 1.0 : aTangent.w;
    vec3 B = normalize(cross(N, T)) * handedness;

    TBN = mat3(T, B, N);

    Normal = N;
    TexCoords = aTexCoords;

    gl_Position = projection * view * worldPos;
}
