// What rushes past, without its grain: road close to the camera moves by a twentieth of the picture and more from one frame to the next, and DLSS has
// next to nothing to go by there. The grain it makes of it is another in each frame, and gone in the ones generated between them: it flickers.
// Softens the picture DLSS made (src/render/sharpen.rs), the faster a place moves the more; what stands still in the picture stays as it is.
//
//   dxc -T cs_6_0 -E main -Fo calm.dxil calm.hlsl
cbuffer Constants : register(b0)
{
    uint2 size;
    // The corner of the texture of movements that is used, and what makes parts of the picture's height of them.
    uint2 vectors_size;
    float2 scale;
    // How wide it softens at the most, in pixels.
    float most;
    // 1: a sharpened picture is there already.
    uint sharpened;
};
Texture2D<float4> picture_in : register(t0);
Texture2D<float4> vectors_in : register(t1);
RWTexture2D<float4> picture_out : register(u0);

// From this part of the picture's height a frame on, and in full from that on.
static const float SLOW = 0.01;
static const float FAST = 0.07;

[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID)
{
    if (any(id.xy >= size))
        return;
    uint2 place = min(id.xy * vectors_size / size, vectors_size - 1u);
    float speed = length(vectors_in.Load(int3(place, 0)).xy * scale);
    float part = isfinite(speed) ? smoothstep(SLOW, FAST, speed) : 0.0;
    float4 here = picture_in.Load(int3(id.xy, 0));
    if (part <= 0.0)
    {
        if (sharpened == 0u)
            picture_out[id.xy] = here;
        return;
    }
    float width = max(most * part, 0.1);
    float3 around[9];
    float mean = 0.0;
    int i;
    for (i = 0; i < 9; i++)
    {
        int2 at = clamp(int2(id.xy) + int2(i % 3, i / 3) - 1, 0, int2(size) - 1);
        around[i] = picture_in.Load(int3(at, 0)).rgb;
        mean += max(dot(around[i], float3(0.2126, 0.7152, 0.0722)), 0.0) / 9.0;
    }
    float3 sum = 0.0;
    float all = 0.0;
    for (i = 0; i < 9; i++)
    {
        int2 off = int2(i % 3, i / 3) - 1;
        // (A single glint counts for less than those around it.)
        float light = max(dot(around[i], float3(0.2126, 0.7152, 0.0722)), 0.0);
        float weight = exp(-dot(off, off) / (2.0 * width * width)) * (mean > 0.0 ? mean / (mean + light) : 1.0);
        sum += around[i] * weight;
        all += weight;
    }
    float3 soft = sum / all;
    float3 before = sharpened != 0u ? picture_out[id.xy].rgb : here.rgb;
    picture_out[id.xy] = float4(lerp(before, soft, part), here.a);
}
