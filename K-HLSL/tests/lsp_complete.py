# -*- coding: utf-8 -*-
"""補完の候補のテスト。| がキャレット。実行: python tests/lsp_complete.py"""
import json, os, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
exe = os.path.join(here, '..', 'src', 'KHlsl.Server', 'bin', 'Release', 'net472', 'KHlslServer.exe')
p = subprocess.Popen([exe], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
nid = 0


def send(m):
    b = json.dumps(m).encode('utf-8')
    p.stdin.write(b'Content-Length: %d\r\n\r\n' % len(b) + b)
    p.stdin.flush()


def req(method, params):
    global nid
    nid += 1
    send({'jsonrpc': '2.0', 'id': nid, 'method': method, 'params': params})
    while True:
        h = b''
        while not h.endswith(b'\r\n\r\n'):
            h += p.stdout.read(1)
        n = int(h.decode().split('ength:')[1].split()[0])
        m = json.loads(p.stdout.read(n).decode('utf-8'))
        if m.get('id') == nid:
            return m.get('result')


HEAD = '''struct Mat { float4 color; float3 emissive; int tex; float w[4]; float3 Fn(float a); };
struct V { float4 pos : SV_Position; float2 uv : TEXCOORD; };
typedef float3 Color;
#define packed_t float4
#if X
#define alt_t float2
#else
#define alt_t uint
#endif
cbuffer C : register(b0) { float4x4 world; float4x4 bones[8]; uint bid; int idx; }
ConstantBuffer<Mat> cb : register(b1);
ConstantBuffer<Mat> cbs[4] : register(b2);
StructuredBuffer<Mat> mats : register(t0);
Texture2D<float4> tex : register(t1);
Texture2D<float2> texs[] : register(t2);
Texture2D<float4> Texture : register(t9);
ByteAddressBuffer bab : register(t3);
SamplerState smp : register(s0);
float3 Light(V v);
float4 main(V vin) : SV_Target
{
    const Mat m = StructuredBuffer<Mat>(ResourceDescriptorHeap[bid])[idx];
    float3 n; float2 arr[3]; packed_t pk; alt_t al; RayDesc ray; Color col;
'''
TAIL = '\n    float laterLocal = 1;\n    return 0;\n}\n'
T = 'Texture2D<float4>(ResourceDescriptorHeap[m.tex])'
V2, V3, V4 = {'x', 'y', 'xy'}, {'x', 'z', 'xyz'}, {'x', 'w', 'xyzw'}
MAT = {'color', 'emissive', 'tex'}
NONE, ALL = 'none', 'all'

# (書いた文, 期待する候補)。集合なら、それを全部含み、関係のない候補(100 個を超える一覧)でないこと
cases = [
    # メンバー
    ('m.|', MAT), ('if (m.|', MAT), ('cb.|', MAT), ('cbs[1].|', MAT), ('cbs[1].color.|', V4), ('mats[idx].|', MAT),
    ('mats[idx].emissive.|', V3), ('mats.Load(3).|', MAT), ('vin.|', {'pos', 'uv'}), ('ray.|', {'Origin', 'TMin'}), ('ray.Origin.|', V3),
    # かっこ・呼び出し・演算をまたぐ
    ('float a = (' + T + '.|', {'Sample', 'Load'}), ('float a = ' + T + '.Sam|', {'Sample', 'SampleLevel'}),
    ('float a = ' + T + '.Sample(smp, vin.|', {'pos', 'uv'}), ('float a = ' + T + '.Sample(smp, vin.uv).|', V4),
    ('float a = (' + T + '.Sample(smp, vin.uv)\n        * m.color).|', V4),
    ('float a = StructuredBuffer<Mat>(ResourceDescriptorHeap[bid])[idx].|', MAT),
    ('float4 c = ' + T + '.\n        Sam|', {'Sample'}), ('float4 c = ' + T + '\n        .Sam|', {'Sample'}),
    ('tex.Sample(smp, vin.uv).|', V4), ('texs[3].|', {'Sample', 'Gather'}), ('texs[3].Sample(smp, vin.uv).|', V2), ('texs[3].Gather(smp, vin.uv).|', V4),
    ('tex[uint2(0, 0)].|', V4), ('tex.mips[0][uint2(0, 0)].|', None), ('Texture.|', {'Sample'}), ('bab.Load3(0).|', V3), ('bab.Load<Mat>(0).|', MAT),
    ('normalize(n).|', V3), ('normalize(n + m.emissive * 2.0f).|', V3), ('dot(n, n).|', {'x'}), ('cross(n, n).|', V3), ('lerp(n, n, 0.5).|', V3), ('max(0.0, n).|', V3),
    ('mul(float4(n, 1), world).|', V4), ('mul((float3x3)world, n).|', V3), ('mul(n, (float3x3)world).|', V3), ('world[3].|', V4), ('world[3].xyz.|', V3), ('bones[1].|', {'_11', '_m00'}), ('bones[1][2].|', V4),
    ('Light(vin).|', V3), ('m.Fn(1).|', V3), ('arr[1].|', V2), ('((float2)n).|', V2), ('float3(1, 2, 3).|', V3), ('(idx > 0 ? n : m.emissive).|', V3), ('(n).xy.|', V2),
    ('n = -m.color.|', V4), ('if (idx > 1) (n).|', V3), ('return (n).|', V3), ('col.|', V3), ('pk.|', V4), ('al.|', None), ('n.xz|', {'xz'}), ('world._11_22|', {'_11_22'}),
    ('smp.|', NONE), ('dot(n, n).xxx|', {'xxx'}),
    # 候補を出さない場所
    ('if (idx == 1|', NONE), ('n.x = 1.0f|', NONE), ('n.x = 1.|', NONE), ('n.x = 0x1F|', NONE), ('n.x = .5|', NONE), ('n.x = 1e|', NONE), ('float v1 = bid|', ALL),
    ('float al|', NONE), ('float |', NONE), ('float a, b|', NONE), ('Texture2D<float4> te|', NONE), ('Mat mm|', NONE), ('for (int i|', NONE), ('const float3 x|', NONE),
    ('あ|', NONE), ('ｆｌ|', NONE), ('m.ａ|', NONE), ('m。|', NONE), ('float3 あ|', NONE), ('n.x = ａ|', NONE),
    ('// m.|', NONE), ('// あ |', NONE), ('/* あ\n   い |', NONE),
    # 全部出す場所
    ('|', ALL), ('re|', ALL), ('const M|', ALL), ('return m|', ALL), ('n.x = m|', ALL), ('float3(m|', ALL), ('Light(m|', ALL), ('n = idx < bid|', ALL), ('n.x = a\n ? 1\n : m|', ALL), ('case 1: m|', ALL), ('/* a */ m|', ALL), ('mats[i|', ALL),
]
outer = [
    ('float4 f(float3 a, flo|', ALL), ('float4 f(float3 a, float3 b|', NONE), ('float4 f(float3 a) : SV_|', {'SV_Target'}), ('struct A : V|', ALL), ('struct Na|', NONE),
    ('struct A { float3 p : TEX|', {'TEXCOORD'}), ('[numth|', {'numthreads'}), ('float4 mai|', NONE), ('#def|', {'define'}), ('cbuffer B : reg|', {'register'}),
]
fail = 0
uri = 'file:///' + os.path.join(here, 'complete_case.hlsl').replace(os.sep, '/')
req('initialize', {'capabilities': {}})
send({'jsonrpc': '2.0', 'method': 'textDocument/didOpen', 'params': {'textDocument': {'uri': uri, 'languageId': 'khlsl', 'version': 1, 'text': ''}}})
runs = [(HEAD + '    ', c, w, TAIL) for c, w in cases] + [(HEAD[:HEAD.index('float4 main')], c, w, '\n') for c, w in outer]
for head, code, want, tail in runs:
    pre, post = code.split('|')[0] if code.count('|') == 1 else code.rsplit('|', 1)[0], ''
    text = head + pre
    send({'jsonrpc': '2.0', 'method': 'textDocument/didChange', 'params': {'textDocument': {'uri': uri, 'version': 2}, 'contentChanges': [{'text': text + post + tail}]}})
    pos = {'line': text.count('\n'), 'character': len(text) - text.rfind('\n') - 1}
    r = req('textDocument/completion', {'textDocument': {'uri': uri}, 'position': pos}) or {'items': []}
    got = {x['label'] for x in r['items']}
    if want is None:
        continue   # 型を決められない所。落ちないことだけを見る
    ok = not got if want == NONE else {'float3', 'return', 'mats', 'lerp'} <= got and 'laterLocal' not in got if want == ALL else want <= got and len(got) <= 100
    if not ok:
        fail += 1
        print('FAIL', repr(code), 'want', want, 'got', len(got), sorted(got)[:12])
p.kill()
print('complete: %d cases, fail %d' % (len(runs), fail))
sys.exit(1 if fail else 0)
