
#version 330 core

#define MAX_DIRECTIONAL_LIGHTS 4
#define MAX_POINT_LIGHTS 16
#define MAX_SPOT_LIGHTS 4

const float PI = 3.14159265359;

struct DirectionalLight {
    vec3 direction;
    vec3 color;
    float intensity;
};

struct PointLight {
    vec3 position;
    vec3 color;
    float intensity;

    float constant;
    float linear;
    float quadratic;
};

struct SpotLight {
    vec3 position;
    vec3 direction;
    vec3 color;
    float intensity;

    float cutOff;
    float outerCutOff;

    float constant;
    float linear;
    float quadratic;
};

// Fragment inputs
in vec3 FragPos;
in vec3 Normal;
in vec2 TexCoords;
in mat3 TBN;

out vec4 FragColor;

// Camera
uniform vec3 viewPos;

// Material properties
uniform vec4 baseColorFactor;
uniform float metallicFactor;
uniform float roughnessFactor;

uniform vec3 emissiveFactor;

uniform float normalScale;
uniform float occlusionStrength;
uniform float alphaCutoff;

// Texture maps
uniform sampler2D baseColorTexture;
uniform sampler2D metallicRoughnessTexture;
uniform sampler2D normalTexture;
uniform sampler2D occlusionTexture;
uniform sampler2D emissiveTexture;
// Equirectangular (longitude/latitude) map used for indirect specular light.
uniform sampler2D environmentMap;
uniform bool hasEnvironmentMap;
uniform float environmentMaxMip;

// Texture availability
uniform bool hasBaseColorTexture;
uniform bool hasMetallicRoughnessTexture;
uniform bool hasNormalTexture;
uniform bool hasOcclusionTexture;
uniform bool hasEmissiveTexture;

// Alpha mode: 0 = Opaque, 1 = Mask, 2 = Blend
uniform int alphaMode;

// Lights
uniform DirectionalLight directionalLights[MAX_DIRECTIONAL_LIGHTS];
uniform PointLight pointLights[MAX_POINT_LIGHTS];
uniform SpotLight spotLights[MAX_SPOT_LIGHTS];

uniform int directionalLightCount;
uniform int pointLightCount;
uniform int spotLightCount;


// Fresnel-Schlick approximation
vec3 fresnelSchlick(float cosTheta, vec3 F0)
{
    return F0 + (1.0 - F0) *
        pow(clamp(1.0 - cosTheta, 0.0, 1.0), 5.0);
}


// The roughness-aware form avoids mirror-strength grazing reflections on
// rough surfaces while preserving the expected Fresnel response.
vec3 fresnelSchlickRoughness(float cosTheta, vec3 F0, float roughness)
{
    return F0 + (max(vec3(1.0 - roughness), F0) - F0) *
        pow(clamp(1.0 - cosTheta, 0.0, 1.0), 5.0);
}


vec2 directionToEquirectangularUV(vec3 direction)
{
    vec3 d = normalize(direction);
    float u = atan(d.z, d.x) / (2.0 * PI) + 0.5;
    float v = acos(clamp(d.y, -1.0, 1.0)) / PI;
    return vec2(u, v);
}


// Keeps metallic materials visible before an HDR environment is configured.
// The gradient intentionally contains a dimmer ground and brighter sky, so
// reflection direction remains readable instead of becoming flat grey.
vec3 proceduralEnvironment(vec3 direction)
{
    float skyAmount = smoothstep(-0.2, 0.45, normalize(direction).y);
    return mix(vec3(0.035, 0.03, 0.025), vec3(0.22, 0.28, 0.38), skyAmount);
}


vec3 sampleEnvironment(vec3 direction, float roughness)
{
    if (hasEnvironmentMap) {
        // Mip levels are a practical roughness filter for an equirectangular
        // map. For production-quality IBL, replace these with a GGX-prefiltered
        // environment map, retaining the same interface.
        float lod = roughness * environmentMaxMip;
        return textureLod(environmentMap, directionToEquirectangularUV(direction), lod).rgb;
    }

    return proceduralEnvironment(direction);
}


// Diffuse IBL needs the low-frequency part of the environment rather than a
// mirror-direction lookup. The final mip is its inexpensive irradiance
// approximation; a later cubemap convolution can replace this transparently.
vec3 sampleDiffuseEnvironment(vec3 normal)
{
    if (hasEnvironmentMap) {
        return textureLod(
            environmentMap,
            directionToEquirectangularUV(normal),
            environmentMaxMip
        ).rgb;
    }

    // Preserve the previous low ambient level when no HDR map is configured.
    return vec3(0.03);
}


// The renderer writes to a non-sRGB default framebuffer. HDR environment maps
// can contain very bright light sources, so convert the final linear-light
// result to display space here instead of clipping it to white.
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


// Analytic approximation of the split-sum BRDF integration term. It provides
// the view-angle and roughness response normally stored in a BRDF LUT, without
// requiring another texture. This is what makes the reflection fade and spread
// progressively as material roughness rises.
vec2 environmentBRDF(float NdotV, float roughness)
{
    const vec4 c0 = vec4(-1.0, -0.0275, -0.572, 0.022);
    const vec4 c1 = vec4(1.0, 0.0425, 1.04, -0.04);
    vec4 r = roughness * c0 + c1;
    float a004 = min(r.x * r.x, exp2(-9.28 * NdotV)) * r.x + r.y;
    return vec2(-1.04, 1.04) * a004 + r.zw;
}


// GGX Normal Distribution Function
float distributionGGX(
    vec3 N,
    vec3 H,
    float roughness
) {
    float a = roughness * roughness;
    float a2 = a * a;

    float NdotH = max(dot(N, H), 0.0);
    float NdotH2 = NdotH * NdotH;

    float denominator =
        NdotH2 * (a2 - 1.0) + 1.0;

    return a2 /
        max(PI * denominator * denominator, 0.000001);
}


// Schlick-GGX Geometry
float geometrySchlickGGX(
    float NdotV,
    float roughness
) {
    float r = roughness + 1.0;
    float k = (r * r) / 8.0;

    return NdotV /
        max(NdotV * (1.0 - k) + k, 0.000001);
}


// Smith Geometry
float geometrySmith(
    vec3 N,
    vec3 V,
    vec3 L,
    float roughness
) {
    float NdotV = max(dot(N, V), 0.0);
    float NdotL = max(dot(N, L), 0.0);

    float ggx1 = geometrySchlickGGX(NdotV, roughness);
    float ggx2 = geometrySchlickGGX(NdotL, roughness);

    return ggx1 * ggx2;
}


// Cook-Torrance BRDF
vec3 calculatePBR(
    vec3 N,
    vec3 V,
    vec3 L,
    vec3 radiance,
    vec3 albedo,
    float metallic,
    float roughness
) {
    vec3 H = normalize(V + L);

    float NdotV = max(dot(N, V), 0.0);
    float NdotL = max(dot(N, L), 0.0);

    if (NdotL <= 0.0) {
        return vec3(0.0);
    }

    // Dielectric reflectance at normal incidence.
    vec3 F0 = vec3(0.04);

    // Metals use their base color as F0.
    F0 = mix(F0, albedo, metallic);

    // Cook-Torrance components
    float NDF = distributionGGX(N, H, roughness);
    float G = geometrySmith(N, V, L, roughness);
    vec3 F = fresnelSchlick(max(dot(H, V), 0.0), F0);

    vec3 numerator = NDF * G * F;

    float denominator =
        4.0 * NdotV * NdotL + 0.0001;

    vec3 specular = numerator / denominator;

    // Energy conservation
    vec3 kS = F;
    vec3 kD = (vec3(1.0) - kS) * (1.0 - metallic);

    vec3 diffuse = kD * albedo / PI;

    return (diffuse + specular) * radiance * NdotL;
}


// Directional light
vec3 calculateDirectionalLight(
    DirectionalLight light,
    vec3 N,
    vec3 V,
    vec3 albedo,
    float metallic,
    float roughness
) {
    vec3 L = normalize(-light.direction);

    vec3 radiance = light.color * light.intensity;

    return calculatePBR(
        N, V, L, radiance,
        albedo, metallic, roughness
    );
}


// Point light
vec3 calculatePointLight(
    PointLight light,
    vec3 N,
    vec3 V,
    vec3 albedo,
    float metallic,
    float roughness
) {
    vec3 difference = light.position - FragPos;

    float distance = length(difference);
    vec3 L = normalize(difference);

    float attenuation = 1.0 / (
        light.constant +
        light.linear * distance +
        light.quadratic * distance * distance
    );

    vec3 radiance =
        light.color * light.intensity * attenuation;

    return calculatePBR(
        N, V, L, radiance,
        albedo, metallic, roughness
    );
}


// Spot light
vec3 calculateSpotLight(
    SpotLight light,
    vec3 N,
    vec3 V,
    vec3 albedo,
    float metallic,
    float roughness
) {
    vec3 difference = light.position - FragPos;

    float distance = length(difference);
    vec3 L = normalize(difference);

    vec3 lightToFragment = normalize(FragPos - light.position);

    float theta = dot(
        lightToFragment,
        normalize(light.direction)
    );

    float epsilon = max(light.cutOff - light.outerCutOff, 0.0001);

    float spotIntensity = clamp(
        (theta - light.outerCutOff) / epsilon,
        0.0,
        1.0
    );

    float attenuation = 1.0 / (
        light.constant +
        light.linear * distance +
        light.quadratic * distance * distance
    );

    vec3 radiance =
        light.color *
        light.intensity *
        attenuation *
        spotIntensity;

    return calculatePBR(
        N, V, L, radiance,
        albedo, metallic, roughness
    );
}


void main()
{
    // Base color
    vec4 baseColor = baseColorFactor;

    if (hasBaseColorTexture) {
        baseColor *= texture(baseColorTexture, TexCoords);
    }

    // Alpha mask
    if (alphaMode == 1 && baseColor.a < alphaCutoff) {
        discard;
    }

    // Metallic and roughness
    float metallic = metallicFactor;
    float roughness = roughnessFactor;

    if (hasMetallicRoughnessTexture) {
        vec4 mr = texture(metallicRoughnessTexture, TexCoords);

        // glTF: G = roughness, B = metallic
        roughness *= mr.g;
        metallic *= mr.b;
    }

    metallic = clamp(metallic, 0.0, 1.0);
    roughness = clamp(roughness, 0.04, 1.0);

    // glTF double-sided materials are rendered from both sides. The back side
    // needs an outward-facing normal, otherwise N dot L is negative and it
    // receives almost no light.
    float faceDirection = gl_FrontFacing ? 1.0 : -1.0;

    // Normal mapping
    vec3 N = normalize(Normal) * faceDirection;

    if (hasNormalTexture) {
        vec3 tangentNormal =
            texture(normalTexture, TexCoords).rgb;

        tangentNormal = tangentNormal * 2.0 - 1.0;
        tangentNormal.xy *= normalScale;

        N = normalize(TBN * tangentNormal) * faceDirection;
    }

    // Camera direction
    vec3 V = normalize(viewPos - FragPos);

    // Direct lighting
    vec3 result = vec3(0.0);

    for (int i = 0; i < directionalLightCount; i++) {
        result += calculateDirectionalLight(
            directionalLights[i],
            N, V,
            baseColor.rgb,
            metallic,
            roughness
        );
    }

    for (int i = 0; i < pointLightCount; i++) {
        result += calculatePointLight(
            pointLights[i],
            N, V,
            baseColor.rgb,
            metallic,
            roughness
        );
    }

    for (int i = 0; i < spotLightCount; i++) {
        result += calculateSpotLight(
            spotLights[i],
            N, V,
            baseColor.rgb,
            metallic,
            roughness
        );
    }

    // Ambient occlusion affects only the indirect-light contribution.
    float ao = 1.0;

    if (hasOcclusionTexture) {
        float sampledAO = texture(occlusionTexture, TexCoords).r;
        ao = mix(1.0, sampledAO, occlusionStrength);
    }

    vec3 F0 = mix(vec3(0.04), baseColor.rgb, metallic);
    vec3 F = fresnelSchlickRoughness(max(dot(N, V), 0.0), F0, roughness);
    vec3 kD = (vec3(1.0) - F) * (1.0 - metallic);

    vec3 reflection = reflect(-V, N);
    vec3 environment = sampleEnvironment(reflection, roughness);
    vec2 brdf = environmentBRDF(max(dot(N, V), 0.0), roughness);
    vec3 indirectSpecular = environment * (F0 * brdf.x + brdf.y);

    // Dielectrics receive their colour primarily through diffuse IBL. Before
    // this, only a constant 0.03 term lit them, which made textured glTF
    // materials substantially darker than Blender's world-lit preview.
    vec3 diffuseEnvironment = sampleDiffuseEnvironment(N);
    vec3 indirectDiffuse = diffuseEnvironment * baseColor.rgb * kD;
    vec3 ambient = (indirectDiffuse + indirectSpecular) * ao;

    // Emissive
    vec3 emissive = emissiveFactor;

    if (hasEmissiveTexture) {
        emissive *= texture(emissiveTexture, TexCoords).rgb;
    }

    result += ambient + emissive;

    vec3 displayColor = pow(acesToneMap(result), vec3(1.0 / 2.2));
    FragColor = vec4(displayColor, baseColor.a);
}
