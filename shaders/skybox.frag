#version 330 core

in vec2 clipPosition;
out vec4 FragColor;

uniform sampler2D environmentMap;
uniform mat4 inverseProjection;
uniform mat4 inverseView;

const float PI = 3.14159265359;

vec2 directionToEquirectangularUV(vec3 direction)
{
    vec3 d = normalize(direction);
    return vec2(
        atan(d.z, d.x) / (2.0 * PI) + 0.5,
        acos(clamp(d.y, -1.0, 1.0)) / PI
    );
}

vec3 acesToneMap(vec3 color)
{
    const float a = 2.51;
    const float b = 0.03;
    const float c = 2.43;
    const float d = 0.59;
    const float e = 0.14;
    color = max(color, vec3(0.0));
    return clamp((color * (a * color + b)) /
                 (color * (c * color + d) + e), 0.0, 1.0);
}

void main()
{
    // Reconstruct a view-space ray then rotate it into world space. The
    // camera translation is intentionally omitted so the sky is infinitely far away.
    vec4 viewRay = inverseProjection * vec4(clipPosition, 1.0, 1.0);
    vec3 viewDirection = normalize(viewRay.xyz / viewRay.w);
    vec3 worldDirection = normalize(mat3(inverseView) * viewDirection);

    vec3 environment = texture(
        environmentMap,
        directionToEquirectangularUV(worldDirection)
    ).rgb;

    FragColor = vec4(pow(acesToneMap(environment), vec3(1.0 / 2.2)), 1.0);
}
