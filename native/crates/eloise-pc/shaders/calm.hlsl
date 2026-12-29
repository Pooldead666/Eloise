// What rushes past, smoothed along its way: DLSS has next to nothing to go by for road close to the camera, which moves by a tenth of the picture and
// more from one frame to the next. A third of the grain it makes of it is another in each frame, and more of it is gone in the pictures generated
// between them: it flickers. A camera with a shutter would show it as streaks. The picture DLSS made (src/render/sharpen.rs) is smoothed by a part of the
// way a place went on the screen, without what the camera's own turning did: the picture stays clear when one only looks around. (Edges are
// no exception: kept sharp, that of the car's shadow and the road that comes out of it, new to DLSS in each frame, go on flickering.)
//
//   dxc -T cs_6_0 -E main -Fo calm.dxil calm.hlsl
cbuffer Constants : register(b0)
{
    uint2 size;
    // The corner of the texture of movements that is used, and what makes pixels of the picture of them.
    uint2 vectors_size;
    float2 scale;
    // How much of its way a place is smoothed by.
    float share;
    // 1: a sharpened picture is there already.
    uint sharpened;
    // From a place on the screen (-1 to 1) to where what is far away there was in the frame before.
    float4 turn[3];
};
Texture2D<float4> picture_in : register(t0);
Texture2D<float4> vectors_in : register(t1);
RWTexture2D<float4> picture_out : register(u0);
SamplerState smooth_edges : register(s0);

// In pixels: so much of the way does not count, nothing is smoothed by more, and one look for each so many.
static const float LEAST = 1.0;
static const float MOST = 64.0;
static const float EACH = 2.5;
static const int LOOKS = 17;

// Which way it went, in pixels, but for the camera's turning; and how far it went on the screen in all.
float3 went(float2 at)
{
    float2 part = at / float2(size);
    uint2 place = min(uint2(part * float2(vectors_size)), vectors_size - 1u);
    float2 all = vectors_in.Load(int3(place, 0)).xy * scale;
    float3 here = float3(part.x * 2.0 - 1.0, 1.0 - part.y * 2.0, 1.0);
    float3 was = float3(dot(turn[0].xyz, here), dot(turn[1].xyz, here), dot(turn[2].xyz, here));
    float2 turned = (float2(was.x, -was.y) / was.z * 0.5 + 0.5 - part) * float2(size);
    return float3(all - turned, length(all));
}

float light_of(float3 colour)
{
    return max(dot(colour, float3(0.2126, 0.7152, 0.0722)), 0.0);
}

[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID)
{
    if (any(id.xy >= size))
        return;
    float2 at = float2(id.xy) + 0.5;
    // (What keeps its place on the screen while the camera turns, such as the player's car, does not rush past.)
    float3 gone = share > 0.0 ? went(at) : 0.0;
    float2 way = gone.xy;
    float far = length(way);
    float wide = isfinite(far) ? min(min(far, gone.z) * share, MOST) - LEAST : 0.0;
    float4 here = picture_in.Load(int3(id.xy, 0));
    if (!(wide > 0.0))
    {
        if (sharpened == 0u)
            picture_out[id.xy] = here;
        return;
    }
    int looks = clamp(2 * int(ceil(wide / EACH * 0.5)) + 1, 3, LOOKS);
    float2 each = way / far * wide / float(looks - 1);
    float same = 0.1 * far + 1.0;
    float3 found[LOOKS];
    float counts[LOOKS];
    float mean = 0.0;
    float counted = 0.0;
    int i;
    for (i = 0; i < looks; i++)
    {
        float2 there = at + each * float(i - looks / 2);
        found[i] = here.rgb;
        counts[i] = 1.0;
        if (i != looks / 2)
        {
            // (The player's car, or one that overtakes, goes another way.)
            float2 other = went(there).xy - way;
            bool in_it = there.x >= 0.0 && there.y >= 0.0 && there.x < float(size.x) && there.y < float(size.y);
            found[i] = picture_in.SampleLevel(smooth_edges, there / float2(size), 0).rgb;
            counts[i] = in_it ? saturate(2.0 - length(other) / same) : 0.0;
        }
        mean += light_of(found[i]) * counts[i];
        counted += counts[i];
    }
    mean /= counted;
    float3 sum = 0.0;
    float weights = 0.0;
    for (i = 0; i < looks; i++)
    {
        // (A single glint counts for less than what is around it.)
        float weight = counts[i] * (mean > 0.0 ? mean / (mean + light_of(found[i])) : 1.0);
        sum += found[i] * weight;
        weights += weight;
    }
    float3 before = sharpened != 0u ? picture_out[id.xy].rgb : here.rgb;
    picture_out[id.xy] = float4(lerp(before, sum / weights, saturate(wide * 0.5)), here.a);
}
